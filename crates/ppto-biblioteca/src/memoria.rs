// SPDX-License-Identifier: GPL-3.0-or-later
//! **Memoria de obras anteriores**: para una partida (resumen, texto y
//! unidad), las partidas guardadas en la biblioteca más parecidas, con su
//! precio de hoy y por qué se proponen.
//!
//! Búsqueda híbrida, sin enviar nada fuera del ordenador:
//!
//! - **Por rasgos** ([`ppto_core::emparejar::puntuar`]): datos técnicos
//!   (modelos, medidas, diámetros, potencias) y palabras, sin tildes ni
//!   plurales, con abreviaturas.
//! - **Por código o referencia exactos**: si el texto trae el código de la
//!   partida o la referencia de un artículo de su descompuesto.
//! - **Filtro de unidad**: otra unidad no se propone.
//! - **Características técnicas** ([`ppto_core::caracteristicas`]): si
//!   difieren (otro DN, otra potencia…) la propuesta baja a dudosa y lo dice.
//! - **Lo aprendido**: la partida que el técnico eligió antes para ese mismo
//!   texto sale primero (★).
//! - **Por significado** ([`Significado`], si está el modelo): «llave de
//!   bola» encuentra «válvula de esfera» aunque no compartan palabras.

use crate::{Biblioteca, Origen, VersionPartida, anio, hoy, plano};
use ppto_core::Naturaleza;
use ppto_core::caracteristicas::caracteristicas;
use ppto_core::emparejar::{self, DUDOSO, Nivel, SEGURO, puntuar, rasgos};
use ppto_semantica::{Cache, Modelo, coseno, huella};
use rust_decimal::Decimal;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Nombre con el que se recuerdan las parejas de la memoria (equivalencias).
pub const BASE_MEMORIA: &str = "biblioteca";

/// Partida de la biblioteca propuesta para otra partida.
#[derive(Debug, Clone, PartialEq)]
pub struct Sugerencia {
    pub codigo: String,
    pub unidad: String,
    pub resumen: String,
    /// Obra y fecha de la última versión guardada.
    pub obra: String,
    pub fecha: String,
    pub origen: Origen,
    /// 0–100.
    pub puntos: u32,
    /// Es la que el técnico eligió antes para este texto.
    pub recordada: bool,
    /// Casa por código o referencia exactos.
    pub por_codigo: bool,
    /// Características que coinciden y que difieren.
    pub coinciden: Vec<String>,
    pub difieren: Vec<String>,
    /// Precio al guardarla y recalculado hoy con las tarifas vigentes.
    pub precio_guardado: Decimal,
    pub precio_hoy: Decimal,
    /// Mínimo y máximo de las versiones guardadas (mismo código).
    pub minimo: Decimal,
    pub maximo: Decimal,
    pub versiones: usize,
    /// Parecido por significado (coseno en %), si se buscó con el modelo.
    pub significado: Option<u32>,
}

impl Sugerencia {
    pub fn nivel(&self) -> Nivel {
        if self.recordada {
            Nivel::Seguro
        } else {
            Nivel::de(self.puntos)
        }
    }

    /// Por qué se propone, en una línea.
    pub fn motivo(&self) -> String {
        let mut v = Vec::new();
        if self.recordada {
            v.push("elegida antes para este texto".to_owned());
        }
        if self.por_codigo {
            v.push("mismo código o referencia".to_owned());
        }
        if let Some(s) = self.significado.filter(|s| *s >= 50) {
            v.push(format!("parecida por significado ({s} %)"));
        }
        if !self.coinciden.is_empty() {
            v.push(format!("coincide: {}", self.coinciden.join(", ")));
        }
        if !self.difieren.is_empty() {
            v.push(format!("difiere: {}", self.difieren.join(", ")));
        }
        v.push(format!("de «{}» ({}, {})", self.obra, self.fecha, self.origen.texto()));
        if self.versiones > 1 && self.minimo != self.maximo {
            v.push(format!(
                "{} versiones entre {} y {} €",
                self.versiones,
                self.minimo.round_dp(2),
                self.maximo.round_dp(2)
            ));
        }
        v.join(" · ")
    }
}

/// Texto de una partida para calcular su vector (resumen y comienzo del
/// texto largo).
fn texto_partida(resumen: &str, texto: &str) -> String {
    let t: String = texto.chars().take(600).collect();
    if t.trim().is_empty() {
        resumen.to_owned()
    } else {
        format!("{resumen}. {t}")
    }
}

/// Fichero de vectores de la biblioteca (junto a ella).
pub fn ruta_vectores(ruta_biblioteca: &Path) -> PathBuf {
    ruta_biblioteca.with_extension("vectores")
}

/// Modelo de significado con los vectores de la biblioteca ya calculados.
#[derive(Debug, Clone)]
pub struct Significado {
    pub modelo: Arc<Modelo>,
    cache: Cache,
}

impl Significado {
    /// Prepara los vectores de las partidas de `b`: lee los guardados en
    /// `ruta_cache`, calcula los que falten y, si hubo nuevos, la guarda.
    pub fn preparar(modelo: Arc<Modelo>, b: &Biblioteca, ruta_cache: Option<&Path>) -> Self {
        let dim = modelo.dim();
        let mut cache = ruta_cache
            .and_then(|r| std::fs::read(r).ok())
            .map(|x| Cache::de_bytes(&x, dim))
            .unwrap_or(Cache {
                dim,
                ..Default::default()
            });
        let mut vivas = std::collections::HashSet::new();
        let mut nuevas = 0usize;
        for versiones in b.partidas.values() {
            let Some(u) = versiones.last() else { continue };
            let t = texto_partida(&u.resumen, u.texto.as_deref().unwrap_or(""));
            let h = huella(&t);
            vivas.insert(h);
            if let std::collections::hash_map::Entry::Vacant(e) = cache.v.entry(h) {
                e.insert(modelo.vector(&t));
                nuevas += 1;
            }
        }
        let antes = cache.v.len();
        cache.v.retain(|h, _| vivas.contains(h));
        if let Some(r) = ruta_cache
            && (nuevas > 0 || cache.v.len() != antes)
        {
            let _ = std::fs::write(r, cache.a_bytes());
        }
        Self { modelo, cache }
    }

    /// Vector de un texto (de la caché si ya estaba).
    fn vector(&self, t: &str) -> std::borrow::Cow<'_, [f32]> {
        match self.cache.v.get(&huella(t)) {
            Some(v) => std::borrow::Cow::Borrowed(v),
            None => std::borrow::Cow::Owned(self.modelo.vector(t)),
        }
    }

    /// Vectores calculados.
    pub fn partidas(&self) -> usize {
        self.cache.v.len()
    }
}

/// Códigos y referencias que trae un texto (palabras con cifras y letras o
/// guiones, de 4 o más caracteres), en minúsculas.
fn codigos(texto: &str) -> Vec<String> {
    plano(texto)
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | ':'))
        .map(|w| w.trim_matches(['.', '-']))
        .filter(|w| w.len() >= 4 && w.chars().any(|c| c.is_ascii_digit()))
        .map(str::to_owned)
        .collect()
}

impl Biblioteca {
    /// Precio de hoy de una partida guardada: sus líneas con las tarifas
    /// vigentes y su descuento; los porcentajes, sobre lo que llevan encima.
    pub fn precio_hoy_partida(&self, v: &VersionPartida) -> Decimal {
        let anio_actual = anio(&hoy());
        let mut suma = Decimal::ZERO;
        for l in &v.lineas {
            if l.naturaleza == Naturaleza::Porcentaje {
                suma += suma * l.rendimiento / Decimal::ONE_HUNDRED;
            } else {
                let (neto, _, _) = self.precio_hoy(l, anio_actual);
                suma += l.rendimiento * neto;
            }
        }
        suma.round_dp(2)
    }

    /// Las partidas guardadas más parecidas a una partida (resumen, texto y
    /// unidad), de más a menos, hasta `limite`.
    pub fn memoria(&self, resumen: &str, texto: &str, unidad: &str, limite: usize) -> Vec<Sugerencia> {
        self.memoria_con(resumen, texto, unidad, limite, None)
    }

    /// Como [`Biblioteca::memoria`] y, con `sig`, también por significado.
    pub fn memoria_con(
        &self,
        resumen: &str,
        texto: &str,
        unidad: &str,
        limite: usize,
        sig: Option<&Significado>,
    ) -> Vec<Sugerencia> {
        let vector_pedido = sig.map(|s| s.modelo.vector(&texto_partida(resumen, texto)));
        let pedida = rasgos(resumen);
        let extra = rasgos(texto).tecnicos;
        let ficha = {
            let mut f = caracteristicas(resumen);
            let t = caracteristicas(texto);
            // Lo que no diga el resumen, del texto
            f.dn = f.dn.or(t.dn);
            f.diametro = f.diametro.or(t.diametro);
            f.medidas = f.medidas.or(t.medidas);
            f.potencia_kw = f.potencia_kw.or(t.potencia_kw);
            f.caudal_m3h = f.caudal_m3h.or(t.caudal_m3h);
            f.pn = f.pn.or(t.pn);
            f.espesor_mm = f.espesor_mm.or(t.espesor_mm);
            f.refrigerante = f.refrigerante.or(t.refrigerante);
            f.material = f.material.or(t.material);
            f
        };
        let u = emparejar::unidad(unidad);
        let buscados = codigos(&format!("{resumen} {texto}"));
        let recordada = self
            .equivalencia(&emparejar::clave(resumen, unidad), BASE_MEMORIA)
            .map(|e| e.codigo.clone());
        let mut v: Vec<Sugerencia> = Vec::new();
        for (codigo, versiones) in &self.partidas {
            let Some(ultima) = versiones.last() else {
                continue;
            };
            if !u.is_empty() && !ultima.unidad.trim().is_empty() && emparejar::unidad(&ultima.unidad) != u {
                continue;
            }
            let es_recordada = recordada.as_deref() == Some(codigo.as_str());
            // Rasgos de la guardada: resumen y, del texto, las palabras
            let mut r = rasgos(&ultima.resumen);
            if let Some(t) = &ultima.texto {
                r.secundarias = rasgos(t).palabras.difference(&r.palabras).cloned().collect();
            }
            let mut puntos = puntuar(&pedida, &extra, &r);
            // Código o referencia exactos
            let propios: Vec<String> = std::iter::once(plano(codigo))
                .chain(
                    ultima
                        .lineas
                        .iter()
                        .flat_map(|l| [Some(plano(&l.codigo)), l.referencia.as_deref().map(plano)])
                        .flatten(),
                )
                .filter(|c| c.len() >= 4)
                .collect();
            let por_codigo = buscados.iter().any(|b| propios.contains(b));
            if por_codigo {
                puntos = puntos.max(95);
            }
            // Por significado
            let significado = match (sig, &vector_pedido) {
                (Some(s), Some(p)) => {
                    let t = texto_partida(&ultima.resumen, ultima.texto.as_deref().unwrap_or(""));
                    let c = coseno(p, &s.vector(&t));
                    puntos = puntos.max(ppto_semantica::puntos(c));
                    Some(ppto_semantica::puntos_coseno(c))
                }
                _ => None,
            };
            // Características: lo que difiere la deja como mucho en dudosa
            let otra = {
                let mut f = caracteristicas(&ultima.resumen);
                let t = caracteristicas(ultima.texto.as_deref().unwrap_or(""));
                f.dn = f.dn.or(t.dn);
                f.diametro = f.diametro.or(t.diametro);
                f.medidas = f.medidas.or(t.medidas);
                f.potencia_kw = f.potencia_kw.or(t.potencia_kw);
                f.caudal_m3h = f.caudal_m3h.or(t.caudal_m3h);
                f.pn = f.pn.or(t.pn);
                f.material = f.material.or(t.material);
                f
            };
            let (coinciden, difieren) = ficha.comparar(&otra);
            if !difieren.is_empty() && !es_recordada {
                puntos = puntos.min(SEGURO - 1);
            }
            if es_recordada {
                puntos = 100;
            }
            if puntos < DUDOSO.min(30) && !es_recordada {
                continue;
            }
            let precios: Vec<Decimal> = versiones.iter().map(|x| x.precio).collect();
            v.push(Sugerencia {
                codigo: codigo.clone(),
                unidad: ultima.unidad.clone(),
                resumen: ultima.resumen.clone(),
                obra: ultima.obra.clone(),
                fecha: ultima.fecha.clone(),
                origen: ultima.origen,
                puntos,
                recordada: es_recordada,
                por_codigo,
                coinciden,
                difieren,
                precio_guardado: ultima.precio,
                precio_hoy: self.precio_hoy_partida(ultima),
                minimo: precios.iter().copied().min().unwrap_or_default(),
                maximo: precios.iter().copied().max().unwrap_or_default(),
                versiones: versiones.len(),
                significado,
            });
        }
        // Lo recordado delante; luego por puntos y lo más reciente
        v.sort_by(|a, b| {
            b.recordada
                .cmp(&a.recordada)
                .then(b.puntos.cmp(&a.puntos))
                .then(b.difieren.is_empty().cmp(&a.difieren.is_empty()))
                .then(b.fecha.cmp(&a.fecha))
                .then(a.codigo.cmp(&b.codigo))
        });
        v.truncate(limite);
        v
    }

    /// Descompuesto de la última versión de `codigo` listo para pegarlo en
    /// una partida: con los precios de hoy y, en lo que tiene tarifa, su PVP
    /// y el descuento del fabricante a la vista.
    pub fn fragmento_de(&self, codigo: &str) -> Option<ppto_core::fragmento::Fragmento> {
        use ppto_core::fragmento::{Fragmento, LineaFragmento};
        use ppto_core::{Concepto, LineaDescomposicion, PrecioTarifa};
        let v = self.ultima(codigo)?;
        let anio_actual = anio(&hoy());
        let mut f = Fragmento {
            obra: v.obra.clone(),
            conceptos: Vec::new(),
            lineas: Vec::new(),
            mediciones: Vec::new(),
            descuentos: Default::default(),
            descuentos_encadenados: Default::default(),
            de_partida: true,
        };
        for l in &v.lineas {
            let (neto, pvp, _) = if l.naturaleza == Naturaleza::Porcentaje {
                (Decimal::ZERO, None, None)
            } else {
                self.precio_hoy(l, anio_actual)
            };
            let mut c = Concepto::basico(&l.codigo, &l.unidad, &l.resumen, l.naturaleza, neto);
            if let (Some(fab), Some(pvp)) = (&l.fabricante, pvp) {
                let dto = self
                    .fabricante(fab)
                    .map(|x| x.descuento(l.grupo.as_deref()))
                    .unwrap_or_default();
                let k = ppto_core::descuentos::clave(fab, l.grupo.as_deref());
                f.descuentos.insert(k.clone(), dto);
                if let Some(cad) = self.fabricante(fab).and_then(|x| {
                    x.cadenas
                        .get(&ppto_core::descuentos::normalizar(l.grupo.as_deref().unwrap_or("")))
                }) {
                    f.descuentos_encadenados.insert(k, cad.clone());
                }
                c.tarifa = Some(PrecioTarifa {
                    fabricante: fab.clone(),
                    grupo: l.grupo.clone(),
                    pvp,
                    referencia: l.referencia.clone(),
                });
            }
            if !f.conceptos.iter().any(|x: &Concepto| x.codigo == c.codigo) {
                f.conceptos.push(c);
            }
            f.lineas.push(LineaFragmento {
                linea: LineaDescomposicion::new(&l.codigo, l.rendimiento),
                medicion: None,
            });
        }
        Some(f)
    }

    /// Aprende que, para este texto y unidad, la partida buena es `codigo`
    /// (la próxima vez sale primero).
    pub fn recordar_memoria(&mut self, resumen: &str, unidad: &str, codigo: &str) {
        let r = self.ultima(codigo).map(|v| v.resumen.clone()).unwrap_or_default();
        self.recordar_equivalencia(&emparejar::clave(resumen, unidad), BASE_MEMORIA, codigo, &r, &[]);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::LineaBib;
    use rust_decimal_macros::dec;

    fn partida(b: &mut Biblioteca, codigo: &str, ud: &str, resumen: &str, precio: Decimal, fecha: &str) {
        b.partidas.entry(codigo.into()).or_default().push(VersionPartida {
            fecha: fecha.into(),
            obra: "Obra de prueba".into(),
            unidad: ud.into(),
            resumen: resumen.into(),
            texto: None,
            origen: Origen::Revisado,
            lineas: vec![LineaBib {
                codigo: format!("MT.{codigo}"),
                naturaleza: Naturaleza::Material,
                unidad: ud.into(),
                resumen: resumen.into(),
                rendimiento: dec!(1),
                precio,
                fabricante: None,
                grupo: None,
                pvp: None,
                referencia: Some(format!("REF-{codigo}9")),
            }],
            precio,
        });
    }

    fn biblioteca() -> Biblioteca {
        let mut b = Biblioteca::default();
        partida(
            &mut b,
            "VE25",
            "ud",
            "Válvula de esfera latón 1\" PN25",
            dec!(12),
            "2026-10-01",
        );
        partida(
            &mut b,
            "VE32",
            "ud",
            "Válvula de esfera latón 1 1/4\" PN25",
            dec!(18),
            "2026-10-01",
        );
        partida(
            &mut b,
            "VE25",
            "ud",
            "Válvula de esfera latón 1\" PN25",
            dec!(14),
            "2026-11-01",
        );
        partida(
            &mut b,
            "TB25",
            "m",
            "Tubería de acero galvanizado 1\"",
            dec!(20),
            "2026-11-01",
        );
        partida(
            &mut b,
            "REJ",
            "ud",
            "Rejilla de retorno 400x300 aluminio",
            dec!(30),
            "2026-11-01",
        );
        b
    }

    #[test]
    fn propone_la_mas_parecida_y_explica_por_que() {
        let b = biblioteca();
        let v = b.memoria("Llave de esfera de latón DN25", "", "u", 5);
        assert_eq!(v[0].codigo, "VE25");
        assert!(v[0].coinciden.contains(&"DN25".to_owned()));
        assert!(v[0].difieren.is_empty());
        assert_eq!((v[0].minimo, v[0].maximo, v[0].versiones), (dec!(12), dec!(14), 2));
        assert_eq!(v[0].precio_hoy, dec!(14));
        // La de otro DN sale, pero dudosa y diciéndolo
        let otra = v.iter().find(|s| s.codigo == "VE32").unwrap();
        assert!(otra.puntos < SEGURO);
        assert_eq!(otra.difieren, ["DN32 (se pide DN25)"]);
        assert!(otra.motivo().contains("difiere: DN32"));
        // Otra unidad no se propone (la tubería va en m)
        assert!(v.iter().all(|s| s.codigo != "TB25"));
    }

    #[test]
    fn por_referencia_exacta_y_lo_aprendido_delante() {
        let mut b = biblioteca();
        let v = b.memoria("Rejilla según ref. REF-REJ9", "", "ud", 3);
        assert_eq!(v[0].codigo, "REJ");
        assert!(v[0].por_codigo);
        // Aprender: para «Grifo de corte 1"» el técnico elige VE25
        let antes = b.memoria("Grifo de corte 1\"", "", "ud", 3);
        assert!(antes.first().is_none_or(|s| !s.recordada));
        b.recordar_memoria("Grifo de corte 1\"", "ud", "VE25");
        let ahora = b.memoria("GRIFO DE CORTE 1\"", "", "Ud", 3);
        assert_eq!(ahora[0].codigo, "VE25");
        assert!(ahora[0].recordada);
        assert_eq!(ahora[0].nivel(), Nivel::Seguro);
    }

    #[test]
    fn su_descompuesto_se_pega_en_una_partida_con_el_precio_de_hoy() {
        let b = biblioteca();
        let f = b.fragmento_de("VE25").unwrap();
        assert!(f.de_partida);
        let mut p = ppto_core::ejemplos::suelo_radiante();
        let antes = p.concepto("SR.M2").unwrap().descomposicion.len();
        ppto_core::fragmento::pegar_en_partida(&mut p, &f, "SR.M2", ppto_core::fragmento::SiYaEsta::Sumar).unwrap();
        assert_eq!(p.concepto("SR.M2").unwrap().descomposicion.len(), antes + 1);
        assert_eq!(p.concepto("MT.VE25").unwrap().precio, dec!(14));
        assert!(b.fragmento_de("NO-EXISTE").is_none());
    }

    #[test]
    fn por_significado_encuentra_sin_palabras_en_comun() {
        // Modelo sintético: «llave/bola/macho» se parecen a «valvula/esfera»
        let v = |x: [f32; 3]| x.to_vec();
        let m = Arc::new(
            Modelo::de_vocabulario(&[
                ("[UNK]", v([0.0, 0.0, 0.0])),
                ("valvula", v([1.0, 0.1, 0.0])),
                ("esfera", v([0.9, 0.3, 0.0])),
                ("llave", v([0.95, 0.15, 0.0])),
                ("bola", v([0.9, 0.25, 0.0])),
                ("rejilla", v([0.0, 0.0, 1.0])),
                ("retorno", v([0.0, 0.2, 1.0])),
            ])
            .unwrap(),
        );
        let b = biblioteca();
        let dir = std::env::temp_dir().join(format!("memoria-sig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cache = ruta_vectores(&dir.join("biblioteca.json"));
        let sig = Significado::preparar(m.clone(), &b, Some(&cache));
        assert_eq!(sig.partidas(), 4, "una por partida (la última versión)");
        assert!(cache.is_file(), "guarda los vectores");
        // Sin modelo, «llave de bola» no encuentra nada parecido por palabras
        assert!(
            b.memoria("Llave de bola", "", "ud", 5)
                .iter()
                .all(|s| s.codigo != "VE25")
        );
        // Con modelo, sí: las válvulas, y no la rejilla
        let s = b.memoria_con("Llave de bola", "", "ud", 5, Some(&sig));
        assert!(s.iter().any(|x| x.codigo == "VE25"), "{s:?}");
        assert!(s.iter().all(|x| x.codigo != "REJ"));
        let ve = s.iter().find(|x| x.codigo == "VE25").unwrap();
        assert!(ve.significado.unwrap() > 90 && ve.motivo().contains("significado"));
        // Al volver a preparar lee la caché (mismo resultado)
        let otra = Significado::preparar(m, &b, Some(&cache));
        assert_eq!(otra.partidas(), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
