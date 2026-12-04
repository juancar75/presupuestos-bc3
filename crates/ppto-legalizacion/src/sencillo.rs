// SPDX-License-Identifier: GPL-3.0-or-later
//! **Modo sencillo** de la legalización, para quien no es ingeniero: el tipo
//! de edificio en palabras de la calle, una frase con la decisión y el precio,
//! y un semáforo que dice cuándo hay que consultar a ingeniería.

use crate::{Baremo, Comunidad, Disciplina, Documento, EstadoPaso, Expediente, Uso, UsoPci, calcular, pasos};
use ppto_core::formato::eur;
use rust_decimal::Decimal;

/// Tipo de edificio tal como lo diría un comercial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoEdificio {
    Colegio,
    Oficina,
    Tienda,
    Restaurante,
    Hotel,
    Residencia,
    Garaje,
    Viviendas,
    Almacen,
}

impl TipoEdificio {
    pub const TODOS: [TipoEdificio; 9] = [
        TipoEdificio::Colegio,
        TipoEdificio::Oficina,
        TipoEdificio::Tienda,
        TipoEdificio::Restaurante,
        TipoEdificio::Hotel,
        TipoEdificio::Residencia,
        TipoEdificio::Garaje,
        TipoEdificio::Viviendas,
        TipoEdificio::Almacen,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Colegio => "🏫 Colegio o academia",
            Self::Oficina => "🏢 Oficina",
            Self::Tienda => "🛒 Tienda o local comercial",
            Self::Restaurante => "🍽 Restaurante, bar, gimnasio, cine",
            Self::Hotel => "🏨 Hotel o hostal",
            Self::Residencia => "🏥 Residencia u hospital",
            Self::Garaje => "🚗 Garaje",
            Self::Viviendas => "🏠 Edificio de viviendas",
            Self::Almacen => "📦 Almacén, nave o taller",
        }
    }

    /// Uso del DB SI 4 que le corresponde.
    pub fn uso_pci(self) -> UsoPci {
        match self {
            Self::Colegio => UsoPci::Docente,
            Self::Oficina => UsoPci::Administrativo,
            Self::Tienda => UsoPci::Comercial,
            Self::Restaurante => UsoPci::PublicaConcurrencia,
            Self::Hotel | Self::Residencia => UsoPci::ResidencialPublico,
            Self::Garaje => UsoPci::Aparcamiento,
            Self::Viviendas | Self::Almacen => UsoPci::Otro,
        }
    }

    /// Lo aplica al expediente (uso del DB SI y terciario o viviendas).
    pub fn aplicar(self, e: &mut Expediente) {
        e.uso_pci = self.uso_pci();
        e.uso = if self == Self::Viviendas {
            Uso::Viviendas
        } else {
            Uso::Terciario
        };
    }

    /// Lo deduce del expediente (si cuadra con uno solo).
    pub fn de(e: &Expediente) -> Option<Self> {
        if e.uso == Uso::Viviendas {
            return Some(Self::Viviendas);
        }
        Self::TODOS.into_iter().find(|t| {
            *t != Self::Viviendas && *t != Self::Residencia && t.uso_pci() == e.uso_pci && e.uso_pci != UsoPci::Otro
        })
    }
}

/// Verde: se puede ofertar. Naranja: ofertar marcado para revisión. Rojo:
/// consultar con ingeniería.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Semaforo {
    Verde,
    Naranja,
    Rojo,
}

/// Resultado del modo sencillo.
#[derive(Debug, Clone, PartialEq)]
pub struct Sencillo {
    pub semaforo: Semaforo,
    /// La decisión en una frase.
    pub frase: String,
    /// Por qué no está en verde.
    pub motivos: Vec<String>,
    /// Importe de la partida (coste en el rol instalador; con margen en ingeniería).
    pub importe: Decimal,
}

/// Decide y explica en palabras llanas.
pub fn sencillo(b: &Baremo, e: &Expediente, tipo: Option<TipoEdificio>) -> Sencillo {
    let c = calcular(b, e);
    let reglas = e.comunidad.reglas();
    let mut motivos = Vec::new();
    let mut semaforo = Semaforo::Verde;
    let mut sube = |s: Semaforo, m: String, motivos: &mut Vec<String>| {
        semaforo = semaforo.max(s);
        motivos.push(m);
    };

    // Rojo: lo que no debe decidir alguien que no es ingeniero
    match tipo {
        None => sube(Semaforo::Rojo, "Elija el tipo de edificio.".into(), &mut motivos),
        Some(TipoEdificio::Almacen) => sube(
            Semaforo::Rojo,
            "Almacén, nave o taller: puede ser establecimiento industrial (otro reglamento). Consulte con ingeniería."
                .into(),
            &mut motivos,
        ),
        Some(TipoEdificio::Viviendas) if e.disciplina == Disciplina::Pci => sube(
            Semaforo::Rojo,
            "Incendios en edificio de viviendas: depende de garaje, altura y zonas comunes. Consulte con ingeniería."
                .into(),
            &mut motivos,
        ),
        _ => {}
    }
    if e.disciplina == Disciplina::Pci && e.superficie.is_zero() {
        sube(
            Semaforo::Rojo,
            "Falta la superficie construida (la del Catastro).".into(),
            &mut motivos,
        );
    }
    if e.disciplina == Disciplina::Rite && e.potencia().is_zero() {
        sube(
            Semaforo::Rojo,
            "Falta la potencia de los equipos (placa de características o presupuesto).".into(),
            &mut motivos,
        );
    }
    if e.disciplina == Disciplina::Pci && e.pci_solo_basicos {
        sube(
            Semaforo::Naranja,
            "Solo extintores, mantas, alumbrado o señalización: en varias comunidades no hay expediente de registro, solo memoria y certificado de la instaladora (Aragón: Orden PEJ/1456/2025, anexo II, tabla 1, nota 4). Confirme con ingeniería antes de ofertar una legalización.".into(),
            &mut motivos,
        );
    }
    if e.disciplina == Disciplina::Rite && e.circuitos_rsif > 0 {
        sube(
            Semaforo::Naranja,
            "Hay equipos con gas refrigerante: ingeniería revisa los circuitos y el registro frigorífico (RSIF)."
                .into(),
            &mut motivos,
        );
    }
    if e.pem.is_zero() {
        sube(
            Semaforo::Naranja,
            "Sin importe de la instalación: los honorarios quedan en el mínimo.".into(),
            &mut motivos,
        );
    }
    for p in pasos(b, e) {
        if p.estado == EstadoPaso::Revisar && !p.titulo.ends_with("Resultado") {
            sube(Semaforo::Naranja, p.detalle.clone(), &mut motivos);
        }
    }
    for a in &c.avisos {
        if !motivos.contains(a) {
            sube(Semaforo::Naranja, a.clone(), &mut motivos);
        }
    }

    let doc = match e.documento {
        Documento::Memoria => "memoria técnica",
        Documento::Proyecto => "proyecto",
    };
    let inspeccion = match (e.comunidad, e.disciplina, e.documento) {
        (Comunidad::Madrid, Disciplina::Pci, Documento::Proyecto) => " con inspección de la EICI",
        (Comunidad::Madrid, Disciplina::Pci, Documento::Memoria) if e.pci_inspeccionable => {
            " inspeccionable por la EICI"
        }
        _ => "",
    };
    let que = match tipo {
        Some(t) => t
            .nombre()
            .trim_start_matches(|ch: char| !ch.is_alphabetic())
            .to_lowercase(),
        None => "edificio".to_owned(),
    };
    let tamano = match e.disciplina {
        Disciplina::Pci if !e.superficie.is_zero() => format!(" de {} m²", crate::corto(e.superficie)),
        Disciplina::Rite if !e.potencia().is_zero() => format!(" con {} kW", crate::corto(e.potencia())),
        _ => String::new(),
    };
    let disciplina = match e.disciplina {
        Disciplina::Pci => "protección contra incendios",
        Disciplina::Rite => "climatización y calefacción",
    };
    let nueva = if e.existente {
        " existente (regularización)"
    } else {
        ""
    };
    let frase = format!(
        "Legalización{nueva} de {disciplina} en {que}{tamano} ({}): {doc}{inspeccion}. Tasas, EICI u OCA y visado: {} €. Importe de la partida: {} €.",
        reglas.nombre,
        eur(c.repercutidos),
        eur(c.total())
    );
    Sencillo {
        semaforo,
        frase,
        motivos,
        importe: c.total(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn colegio_en_madrid_sale_naranja_si_eligio_memoria_y_verde_con_proyecto() {
        let b = Baremo::ejemplo(2026);
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(60000));
        TipoEdificio::Colegio.aplicar(&mut e);
        e.superficie = dec!(5000);
        let s = sencillo(&b, &e, Some(TipoEdificio::Colegio));
        assert_eq!(s.semaforo, Semaforo::Naranja, "{s:?}");
        e.documento = Documento::Proyecto;
        let s = sencillo(&b, &e, Some(TipoEdificio::Colegio));
        assert!(s.frase.contains("proyecto con inspección de la EICI"), "{}", s.frase);
        assert!(s.frase.contains("colegio"));
        assert!(s.semaforo <= Semaforo::Naranja);
    }

    #[test]
    fn casuistica_inspeccionable_basicos_y_regularizacion() {
        let b = Baremo {
            anio: 2026,
            ..Baremo::ejemplo(2026)
        };
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(8000));
        TipoEdificio::Restaurante.aplicar(&mut e);
        e.superficie = dec!(200);
        e.pci_campana = true;
        assert!(e.inspeccion_memoria().iter().any(|m| m.contains("campana")));
        e.pci_campana = false;
        e.pci_solo_basicos = true;
        let s = sencillo(&b, &e, Some(TipoEdificio::Restaurante));
        assert_eq!(s.semaforo, Semaforo::Naranja);
        assert!(s.motivos.iter().any(|m| m.contains("expediente")));
        // Regularización en Andalucía: tasa doble
        e.pci_solo_basicos = false;
        e.existente = true;
        e.repercutir = true;
        e.comunidad = Comunidad::Andalucia;
        let c = calcular(&b, &e);
        let t = c
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro PCI"))
            .unwrap();
        assert_eq!(t.importe(), dec!(38.52));
        assert!(
            sencillo(&b, &e, Some(TipoEdificio::Restaurante))
                .frase
                .contains("regularización")
        );
    }

    #[test]
    fn almacen_o_sin_datos_es_rojo() {
        let b = Baremo::ejemplo(2026);
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(10000));
        TipoEdificio::Almacen.aplicar(&mut e);
        e.superficie = dec!(300);
        assert_eq!(sencillo(&b, &e, Some(TipoEdificio::Almacen)).semaforo, Semaforo::Rojo);
        assert_eq!(sencillo(&b, &e, None).semaforo, Semaforo::Rojo);
        assert_eq!(TipoEdificio::de(&e), None);
        TipoEdificio::Oficina.aplicar(&mut e);
        assert_eq!(TipoEdificio::de(&e), Some(TipoEdificio::Oficina));
    }

    #[test]
    fn pais_vasco_sin_tasa_ni_eici_ni_inspeccion() {
        let b = Baremo::ejemplo(2026);
        for (dis, doc) in [
            (Disciplina::Pci, Documento::Memoria),
            (Disciplina::Rite, Documento::Memoria),
            (Disciplina::Rite, Documento::Proyecto),
        ] {
            let mut e = Expediente::nuevo(dis, doc, dec!(30000));
            TipoEdificio::Oficina.aplicar(&mut e);
            e.superficie = dec!(800);
            e.potencia_calor_kw = if doc == Documento::Proyecto {
                dec!(120)
            } else {
                dec!(40)
            };
            e.repercutir = true;
            e.comunidad = Comunidad::PaisVasco;
            let c = calcular(&b, &e);
            assert!(
                !c.lineas()
                    .any(|l| l.resumen.starts_with("Tasa de registro") || l.resumen.starts_with("EICI")),
                "{dis:?}: {:?}",
                c.lineas().map(|l| &l.resumen).collect::<Vec<_>>()
            );
            assert!(
                !c.avisos.iter().any(|a| a.contains("Faltan las tasas")),
                "{:?}",
                c.avisos
            );
            let p = pasos(&b, &e);
            let t = p.iter().find(|p| p.titulo.ends_with("Tasas, EICI y visado")).unwrap();
            assert_eq!(t.estado, EstadoPaso::Hecho, "{}", t.detalle);
            let i = p.iter().find(|p| p.titulo.ends_with("Inspección inicial"));
            assert!(i.is_none_or(|i| i.estado == EstadoPaso::Hecho));
        }
    }

    #[test]
    fn galicia_tasa_por_potencia_y_superficie() {
        let b = Baremo::ejemplo(2026);
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(80000));
        TipoEdificio::Oficina.aplicar(&mut e);
        e.potencia_calor_kw = dec!(120);
        e.repercutir = true;
        e.comunidad = Comunidad::Galicia;
        let c = calcular(&b, &e);
        let t = c
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro RITE"))
            .unwrap();
        // 25 + 0,6 × 120 kW
        assert_eq!(t.importe(), dec!(97), "{}", t.resumen);
        assert!(!c.lineas().any(|l| l.resumen.starts_with("EICI")));
        let p = pasos(&b, &e);
        let i = p.iter().find(|p| p.titulo.ends_with("Inspección inicial")).unwrap();
        assert!(i.detalle.starts_with("No"), "{}", i.detalle);
        // Regularización: +35 %
        e.existente = true;
        let t = calcular(&b, &e)
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro RITE"))
            .unwrap()
            .importe();
        assert_eq!(t, dec!(130.95));
        // PCI: 25 + 0,01 × 2.000 m², con aviso del nivel de riesgo
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(60000));
        TipoEdificio::Colegio.aplicar(&mut e);
        e.superficie = dec!(2000);
        e.repercutir = true;
        e.comunidad = Comunidad::Galicia;
        let c = calcular(&b, &e);
        let t = c
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro PCI"))
            .unwrap();
        assert_eq!(t.importe(), dec!(45));
        assert!(c.avisos.iter().any(|a| a.contains("nivel de riesgo")));
    }
}
