// SPDX-License-Identifier: GPL-3.0-or-later
//! **Legalización por comunidades autónomas.** Tres piezas separadas:
//!
//! - [`Comunidad::reglas`]: quién presenta, dónde, cuándo hay inspección
//!   inicial y con qué norma (código; cambia cuando cambia una norma).
//! - [`TasasPublicas`]: tasas de cada comunidad por año, ficheros de datos
//!   públicos en `datos/tasas/` con su fuente (cambian cada año). Un fichero
//!   del mismo nombre en la carpeta de configuración manda sobre el incluido.
//! - El baremo propio (horas, perfiles, margen) sigue en la carpeta del
//!   usuario y no depende de la comunidad.

use crate::{Tramo, escalon};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Comunidades con reglas propias en el programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Comunidad {
    #[default]
    Madrid,
    Aragon,
    CastillaLaMancha,
    Andalucia,
    Cataluna,
    PaisVasco,
    Galicia,
    Valenciana,
}

/// Inspección inicial por una entidad (EICI u OCA) antes del registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inspeccion {
    /// Siempre.
    Siempre,
    /// Con proyecto (y, en Madrid, memorias inspeccionables).
    ConProyecto,
    /// Por encima de 70 kW (RITE).
    Mas70kW,
    /// RITE en Galicia: más de 5.000 kW en calor o 1.000 kW en frío (Orden
    /// de 24/02/2010, art. 6.1).
    GranPotencia,
    /// La comunidad no la exige en lo consultado.
    No,
    /// Sin confirmar en las fuentes leídas.
    AConfirmar,
}

/// Cómo se tramita en una comunidad.
#[derive(Debug, Clone, PartialEq)]
pub struct Reglas {
    pub nombre: &'static str,
    /// Quién presenta y en qué plataforma.
    pub presenta_pci: &'static str,
    pub presenta_rite: &'static str,
    /// Hay EICI (entidad privada que registra): sus tarifas van en el baremo.
    pub eici: bool,
    pub inspeccion_pci: Inspeccion,
    pub inspeccion_rite: Inspeccion,
    /// Visado colegial obligatorio de proyecto y memoria PCI.
    pub visado_obligatorio_pci: bool,
    /// Norma autonómica del procedimiento, con página.
    pub norma_pci: &'static str,
    pub norma_rite: &'static str,
    /// Lo que falta por confirmar en esta comunidad.
    pub pendiente: &'static str,
    /// La comunidad no cobra tasa por registrar la instalación (con la norma
    /// que lo dice).
    pub sin_tasa: Option<&'static str>,
}

impl Comunidad {
    pub const TODAS: [Comunidad; 8] = [
        Comunidad::Madrid,
        Comunidad::Aragon,
        Comunidad::CastillaLaMancha,
        Comunidad::Andalucia,
        Comunidad::Cataluna,
        Comunidad::PaisVasco,
        Comunidad::Galicia,
        Comunidad::Valenciana,
    ];

    pub fn nombre(self) -> &'static str {
        self.reglas().nombre
    }

    /// Nombre del fichero de tasas (`<clave>-<año>.json`).
    pub fn clave(self) -> &'static str {
        match self {
            Self::Madrid => "madrid",
            Self::Aragon => "aragon",
            Self::CastillaLaMancha => "castilla-la-mancha",
            Self::Andalucia => "andalucia",
            Self::Cataluna => "cataluna",
            Self::PaisVasco => "pais-vasco",
            Self::Galicia => "galicia",
            Self::Valenciana => "valenciana",
        }
    }

    pub fn reglas(self) -> Reglas {
        match self {
            Self::Madrid => Reglas {
                nombre: "Comunidad de Madrid",
                presenta_pci: "El titular, ante una EICI (que registra); tasa con el modelo 030",
                presenta_rite: "El titular, ante una EICI, con la tasa pagada",
                eici: true,
                inspeccion_pci: Inspeccion::ConProyecto,
                inspeccion_rite: Inspeccion::ConProyecto,
                visado_obligatorio_pci: false,
                norma_pci: "Orden de 12/03/2014 (BOCM 22/05/2014): art. 4 proyecto o memoria, pág. 29-30; art. 9 inspección, pág. 31",
                norma_rite: "Orden 9343/2003; RITE art. 15 (memoria de 5 a 70 kW, proyecto por encima)",
                pendiente: "Tarifa EICI de PCI no industrial de 2026 (no publicada en formato legible)",
                sin_tasa: None,
            },
            Self::Aragon => Reglas {
                nombre: "Aragón",
                presenta_pci: "El titular o el técnico del certificado general como representante, en DIGITA (comunicación E0011)",
                presenta_rite: "La empresa instaladora, en DIGITA (la baja, el titular)",
                eici: false,
                // No industrial: sin inspección inicial (solo industriales
                // fuera de los supuestos simplificados); periódica cada 10 años
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::Mas70kW,
                visado_obligatorio_pci: true,
                norma_pci: "Orden PEJ/1456/2025 (BOA 05/11/2025): art. 9.1 pág. 12; anexo II, tabla 1, pág. 30-32",
                norma_rite: "Trámite 39 de DIGITA: memoria C0006 de 5 a 70 kW; proyecto visado y OCA inicial (C0010a) por encima",
                pendiente: "Importes de la tasa 14 (tarifas 02.1 y 02.2). Solo extintores, mantas, señalización o alumbrado: sin expediente (memoria y certificados al titular). Inspección periódica cada 10 años en docente o administrativo ≥ 2.000 m², comercial, pública concurrencia o aparcamiento ≥ 500 m², hospitalario y residencial público",
                sin_tasa: None,
            },
            Self::CastillaLaMancha => Reglas {
                nombre: "Castilla-La Mancha",
                presenta_pci: "El titular, en la sede electrónica de la JCCM: comunicación con certificados de instalación y tasa 10.1 (modelo 046)",
                presenta_rite: "El instalador autorizado con RII: sin proyecto, certificado diligenciado en eDICE-Térmicas (tasa pagada allí); con proyecto, en la sede electrónica",
                eici: false,
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::No,
                visado_obligatorio_pci: false,
                norma_pci: "Trámite JCCM 1004277 (RIPCI y CTE); tasa 10.1",
                norma_rite: "eDICE-Térmicas y trámite JCCM 1002272; RITE art. 15",
                pendiente: "Tasa RITE; criterios propios de proyecto en PCI",
                sin_tasa: None,
            },
            Self::Andalucia => Reglas {
                nombre: "Andalucía",
                presenta_pci: "Comunicación de puesta en funcionamiento ante la Junta (Decreto 59/2005 y Orden de 5/03/2013)",
                presenta_rite: "Comunicación de puesta en funcionamiento ante la Junta (Decreto 59/2005)",
                eici: false,
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::AConfirmar,
                visado_obligatorio_pci: false,
                norma_pci: "Decreto 59/2005; Orden de 5/03/2013 (fichas PCI: Res. 23/05/2024, BOJA n.º 102); tasa 7.2.10",
                norma_rite: "Decreto 59/2005; tasa 7.2.3",
                pendiente: "Si la tarifa 7.2 ya es exigible; criterios de proyecto. PCI no industrial: línea 7.2.10.1 «establecimientos regulados por el CTE» (Ley 10/2021, art. 44); las de sin/con proyecto, para industriales",
                sin_tasa: None,
            },
            Self::Cataluna => Reglas {
                nombre: "Cataluña",
                presenta_pci: "El titular: declaración responsable de puesta en servicio en Canal Empresa (Oficina de Gestió Empresarial) e inscripción en el RITSIC",
                presenta_rite: "El titular: declaración responsable de puesta en servicio en Canal Empresa e inscripción en el RITSIC (clase M memoria, clase P proyecto)",
                eici: false,
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::No,
                visado_obligatorio_pci: false,
                norma_pci: "Decreto 192/2023 (DOGC n.º 9037): art. 7-8 declaración responsable, pág. 12-13; ITA n.º 6 PCI (proyecto o documentación y certificado de instalación; sin inspección inicial), pág. 66-68",
                norma_rite: "Decreto 192/2023, ITA n.º 9 (clase M memoria, clase P proyecto; sin inspección inicial), pág. 79-82",
                pendiente: "Importe de la tasa de verificación de la declaración responsable; cuándo exige proyecto la PCI (la ITA dice «proyecto o documentación»)",
                sin_tasa: None,
            },
            Self::PaisVasco => Reglas {
                nombre: "País Vasco",
                presenta_pci: "Declaración responsable electrónica de puesta en servicio (procedimiento PI-A); no industrial: el titular guarda el certificado de instalación con memoria y planos (modelo adjunto 4)",
                presenta_rite: "Declaración responsable electrónica (procedimiento IT) en euskadi.eus o en la Delegación Territorial; hasta 70 kW memoria técnica, más de 70 kW proyecto y certificado de dirección de obra",
                eici: false,
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::No,
                visado_obligatorio_pci: false,
                norma_pci: "Decreto 81/2020 y Orden de 14/03/2023 (desarrollo del RIPCI en Euskadi); procedimiento PI-A de euskadi.eus",
                norma_rite: "Decreto 81/2020; RITE art. 15 (memoria hasta 70 kW, proyecto por encima); procedimiento IT de euskadi.eus (sin inspección inicial; la OCA solo en las periódicas)",
                pendiente: "Nada para el alta; las inspecciones periódicas las comunica la OCA",
                sin_tasa: Some(
                    "Decreto Legislativo 1/2025 (texto refundido de tasas de Euskadi), arts. 129 y 132, pág. 44-45: la tasa de industria solo grava las actividades que requieren autorización administrativa, no las declaraciones responsables",
                ),
            },
            Self::Galicia => Reglas {
                nombre: "Galicia",
                presenta_pci: "La empresa instaladora, en la sede electrónica de la Xunta (procedimiento IN620C), con su certificado y el contrato de mantenimiento; tasa 32.19.11",
                presenta_rite: "La empresa instaladora, en la sede electrónica de la Xunta ante la Xefatura Territorial (procedimiento IN622B); tasa 32.19.08. De 5 a 70 kW memoria técnica (anexo III); más de 70 kW proyecto y certificado visado",
                eici: false,
                inspeccion_pci: Inspeccion::No,
                inspeccion_rite: Inspeccion::GranPotencia,
                visado_obligatorio_pci: false,
                norma_pci: "RIPCI (RD 513/2017) y Resolución de 05/12/2018 (DOG n.º 241, 19/12/2018), procedimiento IN620C",
                norma_rite: "Orden de 24/02/2010 (DOG n.º 53, 18/03/2010): art. 3 memoria o proyecto; art. 6.1 inspección inicial solo con más de 5.000 kW en calor, 1.000 kW en frío o 400 kW solares",
                pendiente: "Nivel de riesgo de la tasa PCI 32.19.11 en uso no industrial; si se suma la 30.02.00 (primera inscripción, 10,47 €)",
                sin_tasa: None,
            },
            Self::Valenciana => Reglas {
                nombre: "Comunitat Valenciana",
                presenta_pci: "Comunicación en la sede de la Generalitat (Servicio Territorial de Industria); procedimiento de PCI no industrial por confirmar",
                presenta_rite: "Comunicación de la empresa instaladora en la sede de la Generalitat (procedimiento 450 con una sola instaladora; G22742 con varias coordinadas por un técnico; G94685 alta múltiple en viviendas de obra nueva con proyecto)",
                eici: false,
                inspeccion_pci: Inspeccion::AConfirmar,
                inspeccion_rite: Inspeccion::AConfirmar,
                visado_obligatorio_pci: false,
                norma_pci: "RIPCI (RD 513/2017); procedimiento autonómico por confirmar",
                norma_rite: "RITE art. 15 (memoria de 5 a 70 kW, proyecto por encima); procedimientos 450, G22742 y G94685 de sede.gva.es",
                pendiente: "Tasa: la Ley 20/2017, art. 20.1-4 (pág. 83), solo trae autorizaciones (1.1-1.2) e inscripción en registros especiales (4.6, 38,31 €), sin concepto para comunicaciones de instalaciones; falta confirmar si se paga. Inspección inicial de OCA en RITE y PCI; procedimiento de PCI no industrial",
                sin_tasa: None,
            },
        }
    }
}

/// Importe que sube por tramos (escalón) y, pasado el último, por bloques.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Escala {
    pub tramos: Vec<Tramo>,
    pub adicional: Option<Adicional>,
    /// Tope del importe.
    pub maximo: Option<Decimal>,
}

/// Pasado el último tramo: `importe` por cada `cada` (o fracción) que
/// supere `desde`, más el último tramo si `sumar_ultimo_tramo`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Adicional {
    pub desde: Decimal,
    pub importe: Decimal,
    pub cada: Decimal,
    pub sumar_ultimo_tramo: bool,
}

impl Escala {
    pub fn importe(&self, x: Decimal) -> Option<Decimal> {
        let v = match escalon(&self.tramos, x) {
            Some(v) => v,
            None => {
                let a = self.adicional.as_ref()?;
                if a.cada.is_zero() {
                    return None;
                }
                let base = if a.sumar_ultimo_tramo {
                    self.tramos.last().map_or(Decimal::ZERO, |t| t.valor)
                } else {
                    Decimal::ZERO
                };
                let n = ((x - a.desde) / a.cada).ceil().max(Decimal::ZERO);
                base + a.importe * n
            }
        };
        Some(self.maximo.map_or(v, |m| v.min(m)))
    }
}

/// Tarifa publicada de la EICI para PCI no industrial (sin IVA): por nº de
/// instalaciones (1 a 8 o más) y, en proyectos, por tramos de superficie.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EiciPci {
    pub eici: String,
    pub memoria: Vec<Decimal>,
    pub superficies: Vec<Decimal>,
    pub proyecto: Vec<Vec<Decimal>>,
    pub presion: Decimal,
    pub segunda_visita: Decimal,
}

/// Tarifa publicada de la EICI para instalaciones térmicas (sin IVA).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EiciRite {
    pub eici: String,
    pub memoria: Decimal,
    pub memoria_primario: Decimal,
    /// Proyectos por kW (escalón); por encima del último, `+ por_100kw`.
    pub proyecto_kw: Vec<crate::Tramo>,
    pub por_100kw: Decimal,
    /// Proyectos de bloques de N viviendas sin sala de máquinas.
    pub viviendas: Vec<crate::Tramo>,
    pub viviendas_base: Decimal,
    pub por_vivienda: Decimal,
    pub primario: Decimal,
    pub segunda_visita: Decimal,
}

/// Tasa por fórmula, igual con memoria o proyecto: `fijo + por_kw × potencia
/// + por_m2 × superficie` (Galicia).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lineal {
    pub fijo: Decimal,
    pub por_kw: Decimal,
    pub por_m2: Decimal,
    /// Código de la tarifa, para el resumen.
    pub codigo: String,
}

impl Lineal {
    pub fn importe(&self, kw: Decimal, m2: Decimal) -> Decimal {
        (self.fijo + self.por_kw * kw + self.por_m2 * m2).round_dp(2)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TasaPci {
    pub proyecto: Option<Escala>,
    pub memoria: Option<Decimal>,
    pub lineal: Option<Lineal>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TasaRite {
    pub proyecto: Option<Escala>,
    pub memoria_vivienda: Option<Decimal>,
    pub memoria_otro: Option<Decimal>,
    pub lineal: Option<Lineal>,
}

/// Tasas públicas de una comunidad en un año.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TasasPublicas {
    pub comunidad: Comunidad,
    pub anio: i32,
    pub fuente: String,
    #[serde(default)]
    pub modelo: String,
    #[serde(default)]
    pub pci: Option<TasaPci>,
    #[serde(default)]
    pub rite: Option<TasaRite>,
    /// Tarifa publicada de la EICI para RITE (Madrid: la de OCA Global).
    #[serde(default)]
    pub eici_rite: Option<EiciRite>,
    /// Tarifa publicada de la EICI para PCI no industrial.
    #[serde(default)]
    pub eici_pci: Option<EiciPci>,
    /// Tasa del registro de instalaciones frigoríficas.
    #[serde(default)]
    pub tasa_frigorifica: Option<Decimal>,
    /// Recargo en % de la tasa al regularizar una instalación existente.
    #[serde(default)]
    pub recargo_regularizacion: Option<Decimal>,
}

/// Ficheros incluidos en el programa.
const INCLUIDAS: [&str; 4] = [
    include_str!("../datos/tasas/madrid-2026.json"),
    include_str!("../datos/tasas/castilla-la-mancha-2026.json"),
    include_str!("../datos/tasas/andalucia-2026.json"),
    include_str!("../datos/tasas/galicia-2026.json"),
];

/// Todas las tasas incluidas.
pub fn tasas_incluidas() -> Vec<TasasPublicas> {
    INCLUIDAS.iter().filter_map(|j| serde_json::from_str(j).ok()).collect()
}

/// Tasas de `c` vigentes en `anio`: las del año más reciente que no lo pase.
/// Primero las de `carpeta` (`tasas/<clave>-<año>.json`), luego las incluidas.
pub fn tasas(c: Comunidad, anio: i32, carpeta: Option<&Path>) -> Option<TasasPublicas> {
    let mut todas = tasas_incluidas();
    if let Some(dir) = carpeta
        && let Ok(rd) = std::fs::read_dir(dir.join("tasas"))
    {
        for f in rd.flatten() {
            if let Some(t) = std::fs::read_to_string(f.path())
                .ok()
                .and_then(|s| serde_json::from_str::<TasasPublicas>(&s).ok())
            {
                // La de la carpeta sustituye a la incluida del mismo año
                todas.retain(|x| !(x.comunidad == t.comunidad && x.anio == t.anio));
                todas.push(t);
            }
        }
    }
    todas
        .into_iter()
        .filter(|t| t.comunidad == c && t.anio <= anio)
        .max_by_key(|t| t.anio)
}

/// Derechos de visado de un colegio: coeficientes por tramos acumulativos
/// sobre el PEM y mínimos (sin IVA). La dirección de obra vale lo mismo que
/// el proyecto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisadoColegio {
    pub colegio: String,
    pub anio: i32,
    pub fuente: String,
    pub tramos: Vec<Tramo>,
    pub minimo_proyecto: Decimal,
    pub minimo_proyecto_y_direccion: Decimal,
}

impl VisadoColegio {
    /// Derechos del proyecto y, si `direccion`, los de la dirección de obra:
    /// cada uno el resultado de los tramos; con los mínimos del colegio.
    pub fn derechos(&self, pem: Decimal, direccion: bool) -> (Decimal, Decimal) {
        let v = crate::por_tramos(&self.tramos, pem)
            .iter()
            .map(|(_, _, k, parte)| *parte * *k)
            .sum::<Decimal>()
            .round_dp(2);
        if direccion {
            let mitad = (self.minimo_proyecto_y_direccion / Decimal::TWO).round_dp(2);
            let x = v.max(mitad);
            (x, x)
        } else {
            (v.max(self.minimo_proyecto), Decimal::ZERO)
        }
    }
}

const VISADO_INCLUIDO: &str = include_str!("../datos/visado/cogitim-2026.json");

/// Derechos de visado del COGITIM: los de `carpeta/visado/*.json` del año
/// más reciente que no pase `anio`, si los hay; si no, los incluidos.
pub fn visado(anio: i32, carpeta: Option<&Path>) -> Option<VisadoColegio> {
    let mut todos: Vec<VisadoColegio> = serde_json::from_str(VISADO_INCLUIDO).ok().into_iter().collect();
    if let Some(dir) = carpeta
        && let Ok(rd) = std::fs::read_dir(dir.join("visado"))
    {
        for f in rd.flatten() {
            if let Some(v) = std::fs::read_to_string(f.path())
                .ok()
                .and_then(|s| serde_json::from_str::<VisadoColegio>(&s).ok())
            {
                todos.retain(|x| x.anio != v.anio);
                todos.push(v);
            }
        }
    }
    todos.into_iter().filter(|v| v.anio <= anio).max_by_key(|v| v.anio)
}

/// El baremo con las tablas públicas de la comunidad y año que manden (EICI
/// RITE y tasa frigorífica), para no depender de los valores del baremo.
pub(crate) fn con_publicas(
    b: &crate::Baremo,
    c: Comunidad,
    disciplina: crate::Disciplina,
    carpeta: Option<&std::path::Path>,
) -> crate::Baremo {
    let mut b = b.clone();
    if let Some(t) = tasas(c, b.anio, carpeta) {
        if let Some(r) = t.eici_rite {
            b.eici_rite_memoria = r.memoria;
            b.eici_rite_memoria_primario = r.memoria_primario;
            b.eici_rite_kw = r.proyecto_kw;
            b.eici_rite_por_100kw = r.por_100kw;
            b.eici_rite_viviendas = r.viviendas;
            b.eici_rite_viviendas_base = r.viviendas_base;
            b.eici_rite_por_vivienda = r.por_vivienda;
            b.eici_rite_primario = r.primario;
            b.eici_segunda_visita = r.segunda_visita;
        }
        if let Some(p) = t.eici_pci {
            b.eici_pci_memoria = p.memoria;
            b.eici_pci_superficies = p.superficies;
            b.eici_pci_proyecto = p.proyecto;
            b.eici_pci_presion = p.presion;
            if disciplina == crate::Disciplina::Pci {
                b.eici_segunda_visita = p.segunda_visita;
            }
        }
        if let Some(f) = t.tasa_frigorifica {
            b.tasa_if = f;
        }
    }
    b
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn los_ficheros_incluidos_se_leen() {
        assert_eq!(tasas_incluidas().len(), INCLUIDAS.len());
        for c in Comunidad::TODAS {
            assert!(!c.reglas().norma_pci.is_empty());
        }
    }

    #[test]
    fn tasa_pci_madrid_por_tramos_y_bloques() {
        let t = tasas(Comunidad::Madrid, 2026, None).unwrap();
        let e = t.pci.unwrap().proyecto.unwrap();
        assert_eq!(e.importe(dec!(60000)), Some(dec!(238.23)));
        assert_eq!(e.importe(dec!(120202.42)), Some(dec!(256.11)));
        // 130.000 / 6.010,12 = 21,6 → 22 bloques
        assert_eq!(e.importe(dec!(130000)), Some(dec!(282.70)));
    }

    #[test]
    fn tasa_andalucia_pci_cte_y_rite_con_bloques_y_tope() {
        let t = tasas(Comunidad::Andalucia, 2027, None).unwrap();
        assert_eq!(t.anio, 2026, "la más reciente que no pase del año");
        // PCI no industrial: tarifa única 7.2.10.1
        assert_eq!(t.pci.unwrap().proyecto.unwrap().importe(dec!(60000)), Some(dec!(19.26)));
        // RITE con proyecto: 66,43 + 12,10 por cada 10.000 € sobre 5.000, tope 424,48
        let p = t.rite.unwrap().proyecto.unwrap();
        assert_eq!(p.importe(dec!(4000)), Some(dec!(66.43)));
        assert_eq!(p.importe(dec!(90000)), Some(dec!(175.33)));
        assert_eq!(p.importe(dec!(900000)), Some(dec!(424.48)));
        assert!(tasas(Comunidad::Andalucia, 2025, None).is_none());
    }

    #[test]
    fn visado_cogitim_por_tramos_con_direccion_y_minimos() {
        let v = visado(2026, None).unwrap();
        // 80.000: 30.050×0,00255 + 30.050×0,00216 + 19.900×0,00178 = 76,63 + 64,91 + 35,42
        let (p, d) = v.derechos(dec!(80000), true);
        assert_eq!(p, dec!(176.96));
        assert_eq!(d, p, "la dirección de obra vale lo mismo");
        // PEM pequeño: mínimos 30 (solo proyecto) y 50 (proyecto y dirección)
        assert_eq!(v.derechos(dec!(5000), false), (dec!(30), dec!(0)));
        assert_eq!(v.derechos(dec!(5000), true), (dec!(25), dec!(25)));
        assert!(visado(2025, None).is_none());
    }

    #[test]
    fn la_carpeta_manda_sobre_lo_incluido() {
        let dir = std::env::temp_dir().join(format!("tasas-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("tasas")).unwrap();
        std::fs::write(
            dir.join("tasas/madrid-2026.json"),
            r#"{"comunidad":"Madrid","anio":2026,"fuente":"prueba","pci":{"memoria":"99"}}"#,
        )
        .unwrap();
        let t = tasas(Comunidad::Madrid, 2026, Some(&dir)).unwrap();
        assert_eq!(t.fuente, "prueba");
        assert_eq!(t.pci.unwrap().memoria, Some(dec!(99)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
