// SPDX-License-Identifier: GPL-3.0-or-later
//! # ppto-legalizacion
//!
//! Legalización **as-built** (sobre la instalación ya ejecutada) de una disciplina de la obra (RITE o PCI, con RSIF) como
//! **una partida descompuesta** en el capítulo `LEG`, en la que figuran todos
//! los costes:
//!
//! 1. **Mano de obra técnica** por perfil (senior, junior, técnico,
//!    documentación) a su coste horario: horas de cada tarea (fijas, por
//!    10.000 € de PEM y por vivienda) para la memoria o la tramitación y
//!    dirección de la instalación, la redacción del proyecto propio y las
//!    justificaciones RITE y RSIF, y horas de las visitas a obra.
//! 2. **Visitas de la OCA**: horas del técnico en la inspección.
//! 3. **Desplazamientos**: horas de viaje, kilometraje, aparcamiento y dietas
//!    de cada visita (dirección de obra y OCA).
//! 4. **Costes indirectos, gestión y beneficio**: % sobre lo anterior, según
//!    el tamaño del encargo (pequeño, mediano, grande).
//! 5. **Repercutidos** sin margen: tasas de la Comunidad, EICI y visados.
//!
//! La tarifa sale de nuestros costes y nuestro margen; los honorarios en % del
//! PEM se calculan solo como **referencia de mercado** para comparar.
//!
//! El baremo (horas, costes horarios, margen, referencias y tablas) es del usuario y vive
//! fuera del repositorio, en `legalizacion.json` de la carpeta de
//! configuración, con una versión por año. [`Baremo::ejemplo`] lleva valores
//! **sintéticos** para pruebas y como plantilla.

use ppto_core::decimales::redondear;
use ppto_core::formato::{eur, num};
use ppto_core::{Concepto, ErrorMotor, LineaDescomposicion, Naturaleza, Presupuesto};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub mod comunidades;
mod lectura;
pub mod sencillo;
pub use comunidades::{Comunidad, Inspeccion};
pub use lectura::{Lectura, Pista, leer_presupuesto};
pub use sencillo::{Semaforo, Sencillo, TipoEdificio, sencillo};

/// Fichero del baremo en la carpeta de configuración.
pub const FICHERO: &str = "legalizacion.json";
/// Capítulo que agrupa la legalización en el presupuesto.
pub const CAPITULO: &str = "LEG";

const CIEN: Decimal = Decimal::ONE_HUNDRED;

fn d(n: u32) -> Decimal {
    Decimal::from(n)
}

/// Ruta del baremo (`%APPDATA%\presupuestos-bc3\legalizacion.json`).
pub fn ruta() -> Option<PathBuf> {
    Some(ppto_propuestas::carpeta_config()?.join(FICHERO))
}

// ------------------------------------------------------------------ baremo

/// Tramo de una tabla: hasta `hasta` (incluido; `None` = sin límite) vale `valor`.
///
/// En las tablas acumulativas (tramitación, visado) `valor` es el porcentaje
/// o coeficiente que se aplica a la parte de la base dentro del tramo; en las
/// de escalón (tasas, EICI) es el importe fijo del tramo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tramo {
    pub hasta: Option<Decimal>,
    pub valor: Decimal,
}

fn t(hasta: Option<Decimal>, valor: Decimal) -> Tramo {
    Tramo { hasta, valor }
}

/// Parte de la base en cada tramo acumulativo: `(desde, hasta, valor, base_en_tramo)`.
pub(crate) fn por_tramos(tramos: &[Tramo], base: Decimal) -> Vec<(Decimal, Option<Decimal>, Decimal, Decimal)> {
    let mut r = Vec::new();
    let mut desde = Decimal::ZERO;
    for tr in tramos {
        if base <= desde {
            break;
        }
        let tope = tr.hasta.map_or(base, |h| h.min(base));
        let parte = (tope - desde).max(Decimal::ZERO);
        if parte > Decimal::ZERO {
            r.push((desde, tr.hasta, tr.valor, parte));
        }
        match tr.hasta {
            Some(h) => desde = h,
            None => break,
        }
    }
    r
}

/// Valor del primer tramo de escalón que contiene `x`; `None` si lo supera.
pub(crate) fn escalon(tramos: &[Tramo], x: Decimal) -> Option<Decimal> {
    tramos
        .iter()
        .find(|tr| tr.hasta.is_none_or(|h| x <= h))
        .map(|tr| tr.valor)
}

/// Reparto de las horas de una tarea entre perfiles (en %; suman 100).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reparto {
    pub senior: Decimal,
    pub junior: Decimal,
    pub tecnico: Decimal,
    pub documentacion: Decimal,
}

impl Default for Reparto {
    fn default() -> Self {
        Self {
            senior: d(25),
            junior: d(75),
            tecnico: Decimal::ZERO,
            documentacion: Decimal::ZERO,
        }
    }
}

fn reparto_tramitacion() -> Reparto {
    Reparto {
        senior: d(15),
        junior: d(35),
        tecnico: d(30),
        documentacion: d(20),
    }
}

fn reparto_memoria() -> Reparto {
    Reparto {
        senior: d(10),
        junior: d(50),
        tecnico: d(10),
        documentacion: d(30),
    }
}

fn reparto_redaccion() -> Reparto {
    Reparto {
        senior: d(40),
        junior: d(45),
        tecnico: Decimal::ZERO,
        documentacion: d(15),
    }
}

/// Horas de una tarea: fijas + por cada 10.000 € de PEM + por vivienda,
/// con un mínimo.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Horas {
    pub base: Decimal,
    pub por_10k: Decimal,
    pub por_vivienda: Decimal,
    pub minimo: Decimal,
}

impl Horas {
    fn de(&self, pem: Decimal, viviendas: Decimal) -> Decimal {
        (self.base + self.por_10k * pem / d(10_000) + self.por_vivienda * viviendas).max(self.minimo)
    }

    fn texto(&self, viviendas: Decimal) -> String {
        let mut t = format!("{} h", corto(self.base));
        if !self.por_10k.is_zero() {
            t.push_str(&format!(" + {} h por 10.000 € de PEM", corto(self.por_10k)));
        }
        if !self.por_vivienda.is_zero() && !viviendas.is_zero() {
            t.push_str(&format!(" + {} h por vivienda", corto(self.por_vivienda)));
        }
        if !self.minimo.is_zero() {
            t.push_str(&format!("; mínimo {} h", corto(self.minimo)));
        }
        t
    }
}

/// Quién factura la legalización: el instalador (dentro del presupuesto de
/// obra: la partida va a coste y el margen es el de la obra) o la ingeniería
/// (margen propio según el tamaño del encargo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rol {
    Instalador,
    Ingenieria,
}

/// Tamaño del encargo: decide el margen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tamano {
    Pequeno,
    Mediano,
    Grande,
}

impl Tamano {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Pequeno => "pequeño",
            Self::Mediano => "mediano",
            Self::Grande => "grande",
        }
    }
}

/// Jornadas del ingeniero de un tipo de documento: fijas más las que añade
/// cada 100.000 € de PEM.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Jornadas {
    pub fijas: Decimal,
    pub por_100k: Decimal,
}

impl Jornadas {
    /// Jornadas enteras (al alza) para un PEM.
    pub fn de(&self, pem: Decimal) -> Decimal {
        (self.fijas + self.por_100k * pem / d(100_000)).ceil()
    }
}

/// **Baremo sencillo**: el que edita el usuario. Los honorarios salen de las
/// jornadas del ingeniero por tipo de documento o de un % del PEM (se elige en
/// cada expediente). Desactivado, manda el baremo detallado (avanzado).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BaremoSimple {
    pub activo: bool,
    /// Coste de una jornada del ingeniero (€).
    pub coste_jornada: Decimal,
    /// Horas de la jornada (para el tamaño del encargo).
    pub horas_jornada: Decimal,
    pub memoria_rite: Jornadas,
    pub memoria_pci: Jornadas,
    pub proyecto_rite: Jornadas,
    pub proyecto_pci: Jornadas,
    /// Honorarios en % del PEM y su mínimo, en memorias y en proyectos.
    pub pct_memoria: Decimal,
    pub minimo_memoria: Decimal,
    pub pct_proyecto: Decimal,
    pub minimo_proyecto: Decimal,
}

impl BaremoSimple {
    pub fn ejemplo() -> Self {
        let j = |fijas: u32, por_100k: u32| Jornadas {
            fijas: d(fijas),
            por_100k: d(por_100k),
        };
        Self {
            activo: false,
            coste_jornada: d(400),
            horas_jornada: d(8),
            memoria_rite: j(1, 1),
            memoria_pci: j(1, 1),
            proyecto_rite: j(6, 2),
            proyecto_pci: j(5, 2),
            pct_memoria: d(4),
            minimo_memoria: d(500),
            pct_proyecto: d(6),
            minimo_proyecto: d(2500),
        }
    }

    fn jornadas(&self, e: &Expediente) -> &Jornadas {
        match (e.proyecto(), e.disciplina) {
            (false, Disciplina::Rite) => &self.memoria_rite,
            (false, Disciplina::Pci) => &self.memoria_pci,
            (true, Disciplina::Rite) => &self.proyecto_rite,
            (true, Disciplina::Pci) => &self.proyecto_pci,
        }
    }
}

/// Cómo se cobran los honorarios con el baremo sencillo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Cobro {
    #[default]
    Jornadas,
    PorcentajePem,
}

/// Costes, horas, margen y tablas de un año. Todos los importes sin IVA.
///
/// La tarifa se forma con **nuestros costes**: horas de cada tarea por su
/// coste horario, desplazamientos y el margen. Los honorarios en % del PEM
/// son solo la **referencia de mercado** con la que se compara.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Baremo {
    pub anio: i32,
    /// Procedencia de los datos (p. ej. «Tablas PRMEM 2026, honorarios AIDESEGI»).
    pub nota: String,

    // --- referencia de mercado (honorarios en % del PEM; no forman el precio)
    /// Proyectos: tramitación y dirección de la instalación, % del PEM de la
    /// disciplina por tramos acumulativos.
    pub tramitacion: Vec<Tramo>,
    /// Memorias técnicas: elaboración y tramitación, % del PEM por tramos
    /// acumulativos (vacío = los de proyectos).
    pub tramitacion_memoria: Vec<Tramo>,
    /// Mínimo por expediente en proyectos (y en memorias si el de memoria es cero).
    pub tramitacion_minimo: Decimal,
    /// Mínimo por expediente en memorias técnicas (0 = el de proyectos).
    pub tramitacion_minimo_memoria: Decimal,
    /// Mínimo por vivienda con uso Viviendas (se cobra el mayor).
    pub minimo_vivienda: Decimal,
    /// Recargo (%) cuando el proyecto es de otro técnico.
    pub recargo_ajeno: Decimal,
    /// Redacción del proyecto propio: % del PEM por tramos acumulativos.
    pub redaccion: Vec<Tramo>,
    pub redaccion_minimo: Decimal,
    /// Justificación RITE aparte: % del PEM RITE con mínimo.
    pub justif_rite_pct: Decimal,
    pub justif_rite_minimo: Decimal,
    /// Justificación RSIF: por circuito de cada modelo, por circuito repetido
    /// (0 = como uno distinto) y mínimo.
    pub rsif_circuito: Decimal,
    pub rsif_repetido: Decimal,
    pub rsif_minimo: Decimal,

    // --- horas por tarea (forman el precio)
    pub horas_memoria: Horas,
    pub horas_tramitacion: Horas,
    /// Redacción del proyecto: memoria, presupuesto, pliego de condiciones y
    /// seguridad y salud.
    pub horas_redaccion: Horas,
    /// Anexos del proyecto (certificados, fichas técnicas, manuales de
    /// usuario): iguales en RITE y PCI.
    pub horas_anexos: Horas,
    pub reparto_anexos: Reparto,
    /// Redacción del proyecto PCI (menos documento); sin datos, la de RITE.
    pub horas_redaccion_pci: Horas,
    /// Proyectos: planos as-built y cálculos justificativos, aparte.
    pub horas_planos: Horas,
    /// Horas por plano en cada revisión de los planos de arquitectura.
    pub horas_revision_plano: Decimal,
    /// Horas por plano as-built, para estimar el nº de planos si no se indica.
    pub horas_por_plano: Decimal,
    pub horas_calculos: Horas,
    /// Cálculos PCI según los sistemas: fijas, hidráulico de BIE y
    /// cobertura y baterías de detección.
    pub horas_calc_pci_base: Decimal,
    pub horas_calc_bie: Decimal,
    pub horas_calc_deteccion: Decimal,
    pub horas_justif_rite: Horas,
    /// Memorias PCI: horas propias (sin datos, las de memoria) y horas por
    /// cada instalación (extintores, BIE, detección, alarma…).
    pub horas_memoria_pci: Horas,
    pub horas_pci_instalacion: Decimal,
    /// RSIF: horas fijas, que cubren hasta `rsif_circuitos_base` circuitos;
    /// a partir de ahí, por modelo distinto y por circuito repetido.
    pub rsif_horas_base: Decimal,
    pub rsif_circuitos_base: Decimal,
    pub rsif_horas_modelo: Decimal,
    pub rsif_horas_repetido: Decimal,
    /// Horas del técnico en cada visita a obra.
    pub horas_visita_obra: Decimal,
    /// Horas del técnico en la visita de una memoria (0 = como en proyectos).
    pub horas_visita_memoria: Decimal,
    /// Horas de la jornada: el total de horas se redondea al alza a jornadas
    /// completas (0 = sin redondeo).
    pub horas_jornada: Decimal,
    /// Horas de la jornada en las memorias (0 = sin redondeo a jornadas).
    pub horas_jornada_memoria: Decimal,
    /// Margen (costes indirectos, gestión y beneficio) según tamaño del
    /// encargo: `margen` para pequeños; 0 en mediano o grande = el de pequeño.
    pub margen_mediano: Decimal,
    pub margen_grande: Decimal,
    /// Horas a partir de las que el encargo es mediano o grande.
    pub horas_mediano: Decimal,
    pub horas_grande: Decimal,

    // --- costes
    /// Coste horario de cada perfil (€/h).
    pub coste_senior: Decimal,
    pub coste_junior: Decimal,
    pub coste_tecnico: Decimal,
    pub coste_documentacion: Decimal,
    /// Rol ingeniería: costes indirectos, gestión y beneficio (%) de los
    /// encargos pequeños.
    pub margen: Decimal,
    /// Reparto de horas de la tramitación de proyectos y de memorias.
    pub reparto_tramitacion: Reparto,
    pub reparto_memoria: Reparto,
    pub reparto_redaccion: Reparto,
    pub reparto_planos: Reparto,
    pub reparto_calculos: Reparto,
    /// Visitas a obra que se proponen por defecto en memorias y en proyectos.
    pub visitas_memoria: u32,
    pub visitas_proyecto: u32,
    pub reparto_justificacion: Reparto,
    /// Horas del técnico en cada visita de la OCA.
    pub oca_horas: Decimal,
    /// Viaje habitual (sin datos de la obra): km de ida y vuelta y horas.
    pub viaje_km: Decimal,
    pub viaje_horas: Decimal,
    /// €/km, aparcamiento por viaje y dieta por viaje fuera de zona.
    pub km: Decimal,
    pub aparcamiento: Decimal,
    pub dieta: Decimal,
    /// Km de ida y vuelta a partir de los cuales se paga dieta.
    pub km_umbral: Decimal,

    // --- repercutidos
    /// Derechos de visado: coeficiente por tramos acumulativos sobre el PEM.
    pub visado: Vec<Tramo>,
    /// Visado del certificado de dirección de obra (mismo importe que el proyecto).
    pub visado_direccion_obra: bool,
    /// Tasa RITE de proyecto por valor de la inversión (escalón).
    pub tasa_rite_proyecto: Vec<Tramo>,
    pub tasa_rite_memoria_vivienda: Decimal,
    pub tasa_rite_memoria_otro: Decimal,
    pub eici_rite_memoria: Decimal,
    pub eici_rite_memoria_primario: Decimal,
    /// EICI de proyecto RITE por potencia en kW (escalón); por encima, `+ por_100kw`.
    pub eici_rite_kw: Vec<Tramo>,
    pub eici_rite_por_100kw: Decimal,
    /// EICI de proyecto para edificios de N viviendas sin sala de máquinas
    /// (escalón); por encima, `base + por_vivienda × N`.
    pub eici_rite_viviendas: Vec<Tramo>,
    pub eici_rite_viviendas_base: Decimal,
    pub eici_rite_por_vivienda: Decimal,
    pub eici_rite_primario: Decimal,
    /// EICI de segundas visitas y posteriores.
    pub eici_segunda_visita: Decimal,
    /// Tasa PCI de proyecto por inversión (escalón); por encima, `bloque × nº de bloques`.
    pub tasa_pci: Vec<Tramo>,
    pub tasa_pci_bloque: Decimal,
    pub tasa_pci_tam_bloque: Decimal,
    pub tasa_pci_memoria: Decimal,
    /// EICI PCI de memoria por nº de instalaciones (1, 2, … el último vale para más).
    pub eici_pci_memoria: Vec<Decimal>,
    /// EICI PCI de proyecto: filas por nº de instalaciones, columnas por superficie.
    pub eici_pci_proyecto: Vec<Vec<Decimal>>,
    /// Límites de superficie (m²) de las columnas: columna i si S < límite i.
    pub eici_pci_superficies: Vec<Decimal>,
    pub eici_pci_presion: Decimal,
    /// Registro de instalación frigorífica (RSIF): EICI por nivel y tasa.
    pub eici_if_memoria_a2l: Decimal,
    pub eici_if_memoria_l1: Decimal,
    pub eici_if_proyecto: Decimal,
    pub eici_if_proyecto_sala: Decimal,
    /// Coste adicional de la EICI de frigoríficas por circuito primario.
    pub eici_if_primario: Decimal,
    pub tasa_if: Decimal,
    /// Baremo sencillo (jornadas y % del PEM).
    pub simple: BaremoSimple,
}

impl Default for Baremo {
    fn default() -> Self {
        let z = Decimal::ZERO;
        Self {
            anio: 0,
            nota: String::new(),
            tramitacion: Vec::new(),
            tramitacion_minimo: z,
            tramitacion_minimo_memoria: z,
            minimo_vivienda: z,
            recargo_ajeno: z,
            redaccion: Vec::new(),
            redaccion_minimo: z,
            justif_rite_pct: z,
            justif_rite_minimo: z,
            rsif_circuito: z,
            rsif_repetido: z,
            rsif_minimo: z,
            coste_senior: z,
            coste_junior: z,
            coste_tecnico: z,
            coste_documentacion: z,
            margen: z,
            reparto_tramitacion: reparto_tramitacion(),
            horas_memoria: Horas::default(),
            horas_tramitacion: Horas::default(),
            horas_redaccion: Horas::default(),
            horas_redaccion_pci: Horas::default(),
            horas_anexos: Horas::default(),
            reparto_anexos: Reparto {
                senior: Decimal::ZERO,
                junior: d(20),
                tecnico: Decimal::ZERO,
                documentacion: d(80),
            },
            horas_planos: Horas::default(),
            horas_revision_plano: z,
            horas_por_plano: z,
            horas_calculos: Horas::default(),
            horas_calc_pci_base: z,
            horas_calc_bie: z,
            horas_calc_deteccion: z,
            rsif_horas_base: z,
            rsif_circuitos_base: z,
            horas_justif_rite: Horas::default(),
            horas_memoria_pci: Horas::default(),
            horas_pci_instalacion: z,
            rsif_horas_modelo: z,
            rsif_horas_repetido: z,
            horas_visita_obra: z,
            horas_visita_memoria: z,
            horas_jornada: z,
            horas_jornada_memoria: z,
            margen_mediano: z,
            margen_grande: z,
            horas_mediano: z,
            horas_grande: z,
            reparto_memoria: reparto_memoria(),
            visitas_memoria: 1,
            visitas_proyecto: 2,
            tramitacion_memoria: Vec::new(),
            reparto_redaccion: reparto_redaccion(),
            reparto_planos: Reparto {
                senior: d(5),
                junior: d(25),
                tecnico: Decimal::ZERO,
                documentacion: d(70),
            },
            reparto_calculos: Reparto {
                senior: d(30),
                junior: d(70),
                tecnico: Decimal::ZERO,
                documentacion: Decimal::ZERO,
            },
            reparto_justificacion: Reparto::default(),
            oca_horas: z,
            viaje_km: z,
            viaje_horas: z,
            km: z,
            aparcamiento: z,
            dieta: z,
            km_umbral: z,
            visado: Vec::new(),
            visado_direccion_obra: true,
            tasa_rite_proyecto: Vec::new(),
            tasa_rite_memoria_vivienda: z,
            tasa_rite_memoria_otro: z,
            eici_rite_memoria: z,
            eici_rite_memoria_primario: z,
            eici_rite_kw: Vec::new(),
            eici_rite_por_100kw: z,
            eici_rite_viviendas: Vec::new(),
            eici_rite_viviendas_base: z,
            eici_rite_por_vivienda: z,
            eici_rite_primario: z,
            eici_segunda_visita: z,
            tasa_pci: Vec::new(),
            tasa_pci_bloque: z,
            tasa_pci_tam_bloque: z,
            tasa_pci_memoria: z,
            eici_pci_memoria: Vec::new(),
            eici_pci_proyecto: Vec::new(),
            eici_pci_superficies: Vec::new(),
            eici_pci_presion: z,
            eici_if_memoria_a2l: z,
            eici_if_memoria_l1: z,
            eici_if_proyecto: z,
            eici_if_proyecto_sala: z,
            eici_if_primario: z,
            tasa_if: z,
            simple: BaremoSimple::default(),
        }
    }
}

impl Baremo {
    /// Baremo con valores **sintéticos y redondos** (no son tarifas reales):
    /// sirve para las pruebas y como plantilla que el usuario sustituye.
    pub fn ejemplo(anio: i32) -> Self {
        let m = |n: u32| Some(d(n));
        Self {
            anio,
            nota: "VALORES DE EJEMPLO: sustitúyalos por sus honorarios, costes y las tablas oficiales del año".into(),
            tramitacion: vec![t(m(100_000), d(1)), t(None, Decimal::new(5, 1))],
            tramitacion_minimo: d(500),
            tramitacion_minimo_memoria: d(300),
            tramitacion_memoria: vec![t(m(50_000), Decimal::new(15, 1)), t(None, Decimal::new(75, 2))],
            minimo_vivienda: d(50),
            recargo_ajeno: d(20),
            redaccion: vec![t(m(100_000), Decimal::new(15, 1)), t(None, d(1))],
            redaccion_minimo: d(600),
            justif_rite_pct: Decimal::new(2, 1),
            justif_rite_minimo: d(200),
            rsif_circuito: d(100),
            rsif_repetido: d(20),
            rsif_minimo: d(100),
            coste_senior: d(50),
            coste_junior: d(40),
            coste_tecnico: d(40),
            coste_documentacion: d(30),
            margen: d(25),
            margen_mediano: d(30),
            margen_grande: d(35),
            horas_mediano: d(20),
            horas_grande: d(80),
            horas_memoria: Horas {
                base: d(4),
                por_10k: Decimal::new(4, 1),
                por_vivienda: d(1),
                minimo: Decimal::ZERO,
            },
            horas_tramitacion: Horas {
                base: d(8),
                por_10k: d(1),
                por_vivienda: Decimal::new(5, 1),
                minimo: Decimal::ZERO,
            },
            horas_redaccion: Horas {
                base: d(12),
                por_10k: Decimal::new(15, 1),
                por_vivienda: Decimal::ZERO,
                minimo: Decimal::ZERO,
            },
            horas_justif_rite: Horas {
                base: d(2),
                por_10k: Decimal::new(1, 1),
                por_vivienda: Decimal::ZERO,
                minimo: Decimal::ZERO,
            },
            horas_planos: Horas {
                base: d(6),
                por_10k: Decimal::new(25, 2),
                por_vivienda: Decimal::ZERO,
                minimo: Decimal::ZERO,
            },
            horas_calculos: Horas {
                base: d(4),
                por_10k: Decimal::new(2, 1),
                por_vivienda: Decimal::ZERO,
                minimo: Decimal::ZERO,
            },
            horas_revision_plano: Decimal::new(15, 1),
            horas_por_plano: d(2),
            horas_calc_pci_base: d(1),
            horas_calc_bie: d(4),
            horas_calc_deteccion: d(3),
            rsif_horas_base: d(1),
            rsif_horas_modelo: d(1),
            rsif_horas_repetido: Decimal::new(25, 2),
            horas_visita_obra: d(2),
            horas_visita_memoria: Decimal::ZERO,
            horas_jornada: d(8),
            horas_jornada_memoria: d(8),
            oca_horas: d(2),
            viaje_km: d(40),
            viaje_horas: d(1),
            km: Decimal::new(25, 2),
            aparcamiento: d(10),
            dieta: d(30),
            km_umbral: d(100),
            visado: vec![t(m(100_000), Decimal::new(2, 3)), t(None, Decimal::new(1, 3))],
            tasa_rite_proyecto: vec![t(m(10_000), d(10)), t(None, d(50))],
            tasa_rite_memoria_vivienda: d(3),
            tasa_rite_memoria_otro: d(6),
            eici_rite_memoria: d(60),
            eici_rite_memoria_primario: d(120),
            eici_rite_kw: vec![t(m(100), d(150)), t(m(1000), d(800))],
            eici_rite_por_100kw: d(10),
            eici_rite_viviendas: vec![t(m(10), d(150)), t(m(50), d(400))],
            eici_rite_viviendas_base: d(300),
            eici_rite_por_vivienda: d(4),
            eici_rite_primario: d(150),
            eici_segunda_visita: d(300),
            tasa_pci: vec![t(m(10_000), d(50)), t(m(100_000), d(200))],
            tasa_pci_bloque: d(10),
            tasa_pci_tam_bloque: d(5000),
            eici_pci_memoria: vec![d(200), d(250), d(300)],
            eici_pci_proyecto: vec![vec![d(400), d(500)], vec![d(450), d(550)]],
            eici_pci_superficies: vec![d(1000)],
            eici_pci_presion: d(150),
            eici_if_memoria_a2l: d(120),
            eici_if_memoria_l1: d(130),
            eici_if_proyecto: d(250),
            eici_if_proyecto_sala: d(350),
            eici_if_primario: d(150),
            tasa_if: d(35),
            simple: BaremoSimple::ejemplo(),
            ..Self::default()
        }
    }

    /// Margen del tamaño de encargo.
    pub fn margen_de(&self, t: Tamano) -> Decimal {
        let m = match t {
            Tamano::Pequeno => self.margen,
            Tamano::Mediano => self.margen_mediano,
            Tamano::Grande => self.margen_grande,
        };
        if m.is_zero() { self.margen } else { m }
    }

    /// Tamaño según las horas de mano de obra.
    pub fn tamano_por_horas(&self, horas: Decimal) -> Tamano {
        if !self.horas_grande.is_zero() && horas >= self.horas_grande {
            Tamano::Grande
        } else if !self.horas_mediano.is_zero() && horas >= self.horas_mediano {
            Tamano::Mediano
        } else {
            Tamano::Pequeno
        }
    }

    fn coste(&self, p: Perfil) -> Decimal {
        match p {
            Perfil::Senior => self.coste_senior,
            Perfil::Junior => self.coste_junior,
            Perfil::Tecnico => self.coste_tecnico,
            Perfil::Documentacion => self.coste_documentacion,
        }
    }
}

/// Baremos de varios años en un fichero.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Baremos {
    pub versiones: Vec<Baremo>,
}

impl Baremos {
    pub fn cargar(ruta: &Path) -> std::io::Result<Self> {
        match std::fs::read_to_string(ruta) {
            Ok(t) if t.trim().is_empty() => Ok(Self::default()),
            Ok(t) => serde_json::from_str(&t).map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{} dañado: {e}", ruta.display()),
                )
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Guarda con el fichero bloqueado (lo comparten varias ventanas y equipos).
    pub fn guardar(&self, ruta: &Path) -> std::io::Result<()> {
        let texto = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        ppto_propuestas::con_bloqueo(ruta, || std::fs::write(ruta, texto))
    }

    /// Baremo del año `anio` o, si no hay, el último anterior; si todos son
    /// posteriores, el más antiguo.
    pub fn vigente(&self, anio: i32) -> Option<&Baremo> {
        self.versiones
            .iter()
            .filter(|b| b.anio <= anio)
            .max_by_key(|b| b.anio)
            .or_else(|| self.versiones.iter().min_by_key(|b| b.anio))
    }

    /// Trae los baremos de `otro` (un fichero que pasa un compañero): cada año
    /// importado sustituye al del mismo año. Devuelve los años importados.
    pub fn importar(&mut self, otro: Baremos) -> Vec<i32> {
        let mut anios = Vec::new();
        for b in otro.versiones {
            anios.push(b.anio);
            self.versiones.retain(|v| v.anio != b.anio);
            self.versiones.push(b);
        }
        self.versiones.sort_by_key(|b| b.anio);
        anios.sort_unstable();
        anios.dedup();
        anios
    }

    /// Crea (copiando el último) o devuelve el baremo de `anio`.
    pub fn del_anio(&mut self, anio: i32) -> &mut Baremo {
        if let Some(i) = self.versiones.iter().position(|b| b.anio == anio) {
            return &mut self.versiones[i];
        }
        let mut nuevo = self.vigente(anio).cloned().unwrap_or_else(|| Baremo::ejemplo(anio));
        nuevo.anio = anio;
        self.versiones.push(nuevo);
        self.versiones.sort_by_key(|b| b.anio);
        let i = self.versiones.iter().position(|b| b.anio == anio).unwrap_or(0);
        &mut self.versiones[i]
    }
}

// --------------------------------------------------------------- expediente

// --------------------------------------------------------------- expediente

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disciplina {
    Rite,
    Pci,
}

impl Disciplina {
    pub fn sigla(self) -> &'static str {
        match self {
            Self::Rite => "RITE",
            Self::Pci => "PCI",
        }
    }
    fn nombre(self) -> &'static str {
        match self {
            Self::Rite => "instalaciones térmicas (RITE)",
            Self::Pci => "protección contra incendios (RIPCI)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Documento {
    Memoria,
    Proyecto,
}

/// Uso del edificio: cambia la tasa y la EICI de las memorias, el mínimo por
/// vivienda y la tabla EICI de bloques.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Uso {
    Terciario,
    Viviendas,
}

/// Uso del establecimiento a efectos del DB SI 4 (tabla 1.1), para avisar de
/// si la PCI requiere proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsoPci {
    Comercial,
    PublicaConcurrencia,
    Administrativo,
    Docente,
    ResidencialPublico,
    Aparcamiento,
    Otro,
}

impl UsoPci {
    pub const TODOS: [UsoPci; 7] = [
        UsoPci::Comercial,
        UsoPci::PublicaConcurrencia,
        UsoPci::Administrativo,
        UsoPci::Docente,
        UsoPci::ResidencialPublico,
        UsoPci::Aparcamiento,
        UsoPci::Otro,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Comercial => "comercial",
            Self::PublicaConcurrencia => "pública concurrencia",
            Self::Administrativo => "administrativo",
            Self::Docente => "docente",
            Self::ResidencialPublico => "residencial público",
            Self::Aparcamiento => "aparcamiento",
            Self::Otro => "otro",
        }
    }

    /// Superficie (m²) a partir de la que el DB SI 4 pide algo más que lo
    /// general (BIE, alarma o detección). Orientativo: la tabla 1.1 manda.
    fn umbral(self) -> Option<(u32, &'static str)> {
        match self {
            Self::Comercial => Some((500, "BIE a partir de 500 m²")),
            Self::PublicaConcurrencia => Some((500, "BIE a partir de 500 m²")),
            Self::Administrativo => Some((1000, "alarma a partir de 1.000 m²")),
            Self::Docente => Some((1000, "alarma a partir de 1.000 m²")),
            Self::ResidencialPublico => Some((500, "detección y alarma a partir de 500 m²")),
            Self::Aparcamiento => Some((500, "BIE y detección a partir de 500 m²")),
            Self::Otro => None,
        }
    }
}

/// Refrigerante de la instalación frigorífica (grupos del RSIF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refrigerante {
    L1,
    A2l,
    L2,
    L3,
}

/// Registro de instalación frigorífica que acompaña a la justificación RSIF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegistroIf {
    MemoriaA2l,
    MemoriaL1,
    Proyecto,
    ProyectoConSala,
}

/// Datos de un expediente (una disciplina de la obra).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expediente {
    pub disciplina: Disciplina,
    pub documento: Documento,
    /// PEM de la disciplina (base del % de los honorarios y de la tasa).
    pub pem: Decimal,
    /// Proyecto redactado por otro técnico.
    pub ajeno: bool,
    pub uso: Uso,
    /// Nº de viviendas (solo con uso Viviendas; 1 = unifamiliar).
    pub viviendas: u32,
    /// RITE: suma de las potencias térmicas nominales de los generadores de
    /// calor y, por separado, de los de frío del edificio (RITE art. 15.2).
    pub potencia_calor_kw: Decimal,
    pub potencia_frio_kw: Decimal,
    /// RITE: edificio de viviendas con sala de máquinas (cambia la EICI).
    pub sala_maquinas: bool,
    /// RITE: circuito primario frigorífico.
    pub primario_frio: bool,
    /// PCI: nº de instalaciones (extintores, BIE, detección…).
    pub instalaciones_pci: u32,
    /// PCI: superficie (m²) para la EICI de proyecto.
    pub superficie: Decimal,
    pub presion_diferencial: bool,
    /// PCI: memoria inspeccionable (aumenta recorridos de evacuación o
    /// superficie de sectorización): EICI con tarifa de proyecto y visita.
    pub pci_inspeccionable: bool,
    /// PCI: uso del establecimiento (para el aviso de proyecto).
    pub uso_pci: UsoPci,
    /// PCI: hay BIE (cálculo hidráulico) y detección (cobertura y baterías).
    pub pci_bie: bool,
    /// PCI: una sola BIE de 25 mm (en Madrid basta memoria y tasa única).
    #[serde(default)]
    pub pci_bie_unica_25: bool,
    pub pci_deteccion: bool,
    /// PCI: solo extintores, mantas ignífugas, alumbrado de emergencia o
    /// señalización (en varias comunidades, sin expediente de registro).
    #[serde(default)]
    pub pci_solo_basicos: bool,
    /// PCI: la instalación compensa (aumenta superficie de sector o
    /// recorridos de evacuación), extinción de campana de cocina o control
    /// de humos: en Madrid, memoria inspeccionable.
    #[serde(default)]
    pub pci_compensa: bool,
    #[serde(default)]
    pub pci_campana: bool,
    #[serde(default)]
    pub pci_humos: bool,
    /// Instalación existente (regularización), no nueva.
    #[serde(default)]
    pub existente: bool,
    /// Modificación (reforma o ampliación) de una instalación ya
    /// registrada: se aporta el nº de expediente anterior.
    #[serde(default)]
    pub modificacion: bool,
    /// Justificación RITE (memorias RITE y proyectos de otro técnico; en los
    /// proyectos propios va en la redacción).
    pub justificar_rite: bool,
    /// Circuitos frigoríficos a justificar por RSIF (0 = sin RSIF: no se
    /// supera la carga mínima) y, de ellos, modelos distintos (0 = todos distintos).
    pub circuitos_rsif: u32,
    pub modelos_rsif: u32,
    pub registro_if: Option<RegistroIf>,
    /// La instalación frigorífica tiene circuito primario (adicional de la EICI).
    pub if_primario: bool,
    /// Frigorífica: potencia de compresores del mayor sistema y total (kW),
    /// refrigerante y cámaras de atmósfera artificial (para el aviso de nivel).
    pub if_kw_sistema: Decimal,
    pub if_kw_total: Decimal,
    pub refrigerante: Refrigerante,
    pub atmosfera_artificial: bool,
    /// Revisiones de los planos de arquitectura que obligan a rehacer los
    /// planos as-built.
    pub revisiones_arquitectura: u32,
    /// Nº de planos as-built (0 = se estima con las horas de planos).
    pub planos: u32,
    /// Visitas de dirección de obra y segundas visitas de la OCA.
    pub visitas_obra: u32,
    pub segundas_visitas: u32,
    /// Km de ida y vuelta y horas por viaje (0 = viaje habitual del baremo).
    pub km: Decimal,
    pub horas_viaje: Decimal,
    /// Repercutir tasas, EICI y visado (si no, los paga la propiedad).
    pub repercutir: bool,
    /// Visar el proyecto en el colegio (si no, declaración responsable del
    /// técnico, admitida en Madrid).
    #[serde(default = "si")]
    pub visar: bool,
    /// Comunidad autónoma: decide quién tramita, la inspección y las tasas.
    #[serde(default)]
    pub comunidad: Comunidad,
    /// Con el baremo sencillo: honorarios por jornadas o por % del PEM.
    #[serde(default)]
    pub cobro: Cobro,
    /// Rol que factura (instalador por defecto).
    pub rol: Rol,
    /// Rol ingeniería: tamaño del encargo para el margen (`None` = según las horas).
    pub tamano: Option<Tamano>,
}

impl Expediente {
    /// Viviendas que cuentan: 0 en terciario, al menos 1 en viviendas.
    pub fn n_viviendas(&self) -> u32 {
        match self.uso {
            Uso::Terciario => 0,
            Uso::Viviendas => self.viviendas.max(1),
        }
    }

    pub fn nuevo(disciplina: Disciplina, documento: Documento, pem: Decimal) -> Self {
        Self {
            disciplina,
            documento,
            pem,
            ajeno: false,
            uso: Uso::Terciario,
            viviendas: 1,
            potencia_calor_kw: Decimal::ZERO,
            potencia_frio_kw: Decimal::ZERO,
            sala_maquinas: false,
            primario_frio: false,
            instalaciones_pci: 1,
            superficie: Decimal::ZERO,
            presion_diferencial: false,
            pci_inspeccionable: false,
            uso_pci: UsoPci::Otro,
            pci_bie: false,
            pci_bie_unica_25: false,
            pci_solo_basicos: false,
            pci_compensa: false,
            pci_campana: false,
            pci_humos: false,
            existente: false,
            modificacion: false,
            pci_deteccion: false,
            justificar_rite: disciplina == Disciplina::Rite && documento == Documento::Memoria,
            circuitos_rsif: 0,
            modelos_rsif: 0,
            registro_if: None,
            if_primario: false,
            if_kw_sistema: Decimal::ZERO,
            if_kw_total: Decimal::ZERO,
            refrigerante: Refrigerante::A2l,
            atmosfera_artificial: false,
            revisiones_arquitectura: 0,
            planos: 0,
            visitas_obra: if documento == Documento::Proyecto { 2 } else { 1 },
            segundas_visitas: 0,
            km: Decimal::ZERO,
            horas_viaje: Decimal::ZERO,
            repercutir: true,
            visar: true,
            comunidad: Comunidad::Madrid,
            cobro: Cobro::Jornadas,
            rol: Rol::Instalador,
            tamano: None,
        }
    }

    /// Potencia que decide la documentación RITE: la mayor de la suma de
    /// generadores de calor y la de frío (art. 15.2).
    pub fn potencia(&self) -> Decimal {
        self.potencia_calor_kw.max(self.potencia_frio_kw)
    }

    /// Documento que exige el RITE (art. 15): proyecto por encima de 70 kW,
    /// memoria técnica de 5 a 70 kW y ninguno por debajo de 5 kW. `None` si no
    /// es RITE o no se conoce la potencia.
    pub fn documento_exigido(&self) -> Option<Option<Documento>> {
        let p = self.potencia();
        if self.disciplina != Disciplina::Rite || p.is_zero() {
            None
        } else if p > d(70) {
            Some(Some(Documento::Proyecto))
        } else if p >= d(5) {
            Some(Some(Documento::Memoria))
        } else {
            Some(None)
        }
    }

    /// PCI: condiciones de la tabla 1.1 del DB SI 4 que alcanza el uso con
    /// su superficie construida. Docente completo (DB SI consolidado
    /// 4/3/2025, pág. 34); el resto, orientativo por el primer umbral.
    pub fn condiciones_pci(&self) -> Vec<String> {
        let s = self.superficie;
        let mut v = Vec::new();
        if s.is_zero() {
            return v;
        }
        if self.uso_pci == UsoPci::Docente {
            if s > d(1000) {
                v.push("sistema de alarma (> 1.000 m²)".to_owned());
            }
            if s > d(2000) {
                v.push("BIE y detección en zonas de riesgo alto (> 2.000 m²)".to_owned());
            }
            if s > d(5000) {
                v.push("detección en todo el edificio (> 5.000 m²)".to_owned());
            }
            if s >= d(5000) && s <= d(10000) {
                v.push("un hidrante exterior (5.000 a 10.000 m²)".to_owned());
            }
        } else if let Some((m2, que)) = self.uso_pci.umbral()
            && s > d(m2)
        {
            v.push(que.to_owned());
        }
        v
    }

    /// PCI con memoria: motivos por los que la EICI debe inspeccionarla antes
    /// del registro (memoria inspeccionable). Resolución de 14/11/2014 (BOCM
    /// n.º 296, 12/12/2014, pág. 44): almacenes, aumentar la superficie de
    /// sectorización o los recorridos de evacuación; Resolución de 11/04/2019
    /// (BOCM n.º 120, 22/05/2019, pág. 30): detección y alarma de escaleras,
    /// presión diferencial, campanas, cortinas de agua y control de humos.
    pub fn inspeccion_memoria(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.disciplina != Disciplina::Pci || self.documento != Documento::Memoria {
            return v;
        }
        if self.presion_diferencial {
            v.push("sistema de presión diferencial para escalera protegida (Res. 11/04/2019)".to_owned());
        }
        if self.pci_compensa {
            v.push(
                "aumenta la superficie de sectorización o los recorridos de evacuación (Res. 14/11/2014)".to_owned(),
            );
        }
        if self.pci_campana {
            v.push("extinción de campana de cocina (Res. 11/04/2019)".to_owned());
        }
        if self.pci_humos {
            v.push("control de humos (Res. 11/04/2019)".to_owned());
        }
        v
    }

    /// PCI: documento que exige la Orden de 12/03/2014 (art. 4): proyecto
    /// salvo que, para el uso, no se alcance ninguna condición de la tabla
    /// 1.1 del DB SI 4. Decide el uso, no lo que se instala: una detección
    /// voluntaria admite memoria. Con BIE se pide proyecto salvo una sola de
    /// 25 mm (criterio de la Comunidad de Madrid en sus tasas). Devuelve el documento y los
    /// motivos; `None` si no es PCI o faltan el uso y la superficie.
    pub fn documento_pci(&self) -> Option<(Documento, Vec<String>)> {
        if self.disciplina != Disciplina::Pci {
            return None;
        }
        let mut motivos = Vec::new();
        let condiciones = self.condiciones_pci();
        if !condiciones.is_empty() {
            motivos.push(format!(
                "uso {} de {} m²: {}",
                self.uso_pci.nombre(),
                corto(self.superficie),
                condiciones.join(", ")
            ));
        }
        if self.pci_bie && !self.pci_bie_unica_25 {
            motivos.push("hay BIE".to_owned());
        }
        if !motivos.is_empty() {
            Some((Documento::Proyecto, motivos))
        } else if self.uso_pci == UsoPci::Otro || self.superficie.is_zero() {
            None
        } else {
            Some((Documento::Memoria, motivos))
        }
    }

    /// Avisos de documentación para PCI (Orden 12/03/2014: proyecto salvo que
    /// no se alcance ninguna condición de la tabla 1.1 del DB SI 4) y para la
    /// instalación frigorífica (RSIF art. 8 y 20.2: nivel 1 o A2L dentro de
    /// límites → memoria; nivel 2 → proyecto).
    pub fn avisos_documentacion(&self) -> Vec<String> {
        let mut a = Vec::new();
        match (self.documento_pci(), self.proyecto()) {
            (Some((Documento::Proyecto, m)), false) => a.push(format!(
                "PCI: {} → se alcanzan condiciones de la tabla 1.1 del DB SI 4; la Orden de 12/03/2014 exige proyecto, no memoria.",
                m.join("; ")
            )),
            (Some((Documento::Memoria, _)), true) => a.push(
                "PCI: sin BIE ni detección y por debajo de los umbrales del uso; si no se alcanza ninguna condición de la tabla 1.1 del DB SI 4, basta memoria.".into(),
            ),
            _ => {}
        }
        if self.disciplina == Disciplina::Rite
            && let Some(reg) = self.registro_if
        {
            let mut nivel2 = Vec::new();
            if self.if_kw_sistema > d(30) {
                nivel2.push(format!("un sistema de {} kW (> 30)", corto(self.if_kw_sistema)));
            }
            if self.if_kw_total > d(100) {
                nivel2.push(format!("{} kW en total (> 100)", corto(self.if_kw_total)));
            }
            if self.atmosfera_artificial {
                nivel2.push("cámaras de atmósfera artificial".into());
            }
            if matches!(self.refrigerante, Refrigerante::L2 | Refrigerante::L3) {
                nivel2.push("refrigerante L2/L3".into());
            }
            let es_memoria = matches!(reg, RegistroIf::MemoriaA2l | RegistroIf::MemoriaL1);
            let datos = !self.if_kw_sistema.is_zero() || !self.if_kw_total.is_zero();
            if es_memoria && !nivel2.is_empty() {
                a.push(format!(
                    "Frigorífica: {} → nivel 2; el RSIF (art. 20.2) exige proyecto, no memoria.",
                    nivel2.join(", ")
                ));
            } else if !es_memoria && nivel2.is_empty() && datos {
                a.push(format!(
                    "Frigorífica: nivel 1{} → basta memoria (RSIF art. 20.2).",
                    if self.refrigerante == Refrigerante::A2l {
                        " (A2L dentro de los límites)"
                    } else {
                        ""
                    }
                ));
            }
        }
        a
    }

    /// Circuitos RSIF de modelos distintos y repetidos.
    pub fn rsif_modelos_repetidos(&self) -> (u32, u32) {
        let m = if self.modelos_rsif == 0 {
            self.circuitos_rsif
        } else {
            self.modelos_rsif.min(self.circuitos_rsif)
        };
        (m, self.circuitos_rsif - m)
    }

    /// Justificación RITE aparte por defecto: en memorias RITE y en proyectos
    /// de otro técnico; en los proyectos propios va en la redacción.
    pub fn justificar_rite_por_defecto(&self) -> bool {
        self.disciplina == Disciplina::Rite && (!self.proyecto() || self.ajeno)
    }

    fn proyecto(&self) -> bool {
        self.documento == Documento::Proyecto
    }
}

fn si() -> bool {
    true
}

// ----------------------------------------------------------------- cálculo

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perfil {
    Senior,
    Junior,
    Tecnico,
    Documentacion,
}

impl Perfil {
    const TODOS: [Perfil; 4] = [Perfil::Senior, Perfil::Junior, Perfil::Tecnico, Perfil::Documentacion];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Senior => "Ingeniero senior",
            Self::Junior => "Ingeniero junior",
            Self::Tecnico => "Técnico",
            Self::Documentacion => "Técnico de documentación",
        }
    }

    fn parte(self, r: &Reparto) -> Decimal {
        match self {
            Self::Senior => r.senior,
            Self::Junior => r.junior,
            Self::Tecnico => r.tecnico,
            Self::Documentacion => r.documentacion,
        }
    }
}

/// Clase de línea: decide si lleva margen y cómo se suma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    ManoObra,
    Indirecto,
    Margen,
    Repercutido,
}

/// Línea del descompuesto de la partida de legalización.
#[derive(Debug, Clone, PartialEq)]
pub struct Linea {
    pub resumen: String,
    pub unidad: String,
    pub cantidad: Decimal,
    pub precio: Decimal,
    pub tipo: Tipo,
}

impl Linea {
    pub fn importe(&self) -> Decimal {
        redondear(self.cantidad * self.precio, 2)
    }

    pub fn naturaleza(&self) -> Naturaleza {
        match self.tipo {
            Tipo::ManoObra => Naturaleza::ManoObra,
            Tipo::Margen => Naturaleza::Porcentaje,
            Tipo::Indirecto | Tipo::Repercutido => Naturaleza::Otros,
        }
    }
}

fn importe_fijo(resumen: String, precio: Decimal, tipo: Tipo) -> Linea {
    Linea {
        resumen,
        unidad: "ud".into(),
        cantidad: Decimal::ONE,
        precio: redondear(precio, 2),
        tipo,
    }
}

fn por_unidad(resumen: String, unidad: &str, n: Decimal, precio: Decimal, tipo: Tipo) -> Linea {
    Linea {
        resumen,
        unidad: unidad.into(),
        cantidad: redondear(n, 3),
        precio: redondear(precio, 2),
        tipo,
    }
}

/// Grupo de líneas con su explicación (para la vista previa).
#[derive(Debug, Clone, PartialEq)]
pub struct Bloque {
    pub titulo: String,
    /// Cómo se ha calculado (honorario de baremo, mínimo aplicado…).
    pub regla: String,
    pub lineas: Vec<Linea>,
}

impl Bloque {
    pub fn importe(&self) -> Decimal {
        self.lineas.iter().map(Linea::importe).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calculo {
    pub resumen: String,
    pub texto: String,
    pub bloques: Vec<Bloque>,
    /// Mano de obra y desplazamientos (coste, sin margen).
    pub coste: Decimal,
    pub margen: Decimal,
    pub repercutidos: Decimal,
    /// Horas de mano de obra (incluidas las de viaje).
    pub horas: Decimal,
    /// Rol ingeniería: tamaño aplicado y margen (% sobre coste). En el rol
    /// instalador no hay margen en la partida.
    pub tamano: Option<Tamano>,
    pub pct_margen: Decimal,
    /// Honorarios de referencia de mercado (baremo en % del PEM), para comparar.
    pub referencia: Decimal,
    pub avisos: Vec<String>,
}

impl Calculo {
    /// Honorarios: coste + margen.
    pub fn honorarios(&self) -> Decimal {
        self.coste + self.margen
    }

    pub fn total(&self) -> Decimal {
        self.honorarios() + self.repercutidos
    }

    pub fn lineas(&self) -> impl Iterator<Item = &Linea> {
        self.bloques.iter().flat_map(|b| &b.lineas)
    }
}

/// Número sin ceros sobrantes («25», «0,7», «0,26»).
pub(crate) fn corto(v: Decimal) -> String {
    let n = v.normalize();
    num(n, n.scale())
}

/// Honorario por tramos acumulativos y su explicación.
fn por_pem(tramos: &[Tramo], pem: Decimal) -> (Decimal, String) {
    let partes = por_tramos(tramos, pem);
    let importe = partes
        .iter()
        .map(|(_, _, pct, parte)| redondear(*parte * *pct / CIEN, 2))
        .sum();
    let txt = partes
        .iter()
        .map(|(_, _, pct, parte)| format!("{} % de {}", corto(*pct), eur(*parte)))
        .collect::<Vec<_>>()
        .join(" + ");
    (importe, txt)
}

/// Líneas de mano de obra: `horas` repartidas por perfil a su coste.
fn horas_perfil(b: &Baremo, que: &str, horas: Decimal, r: &Reparto) -> Vec<Linea> {
    Perfil::TODOS
        .iter()
        .filter(|p| !p.parte(r).is_zero())
        .map(|p| {
            por_unidad(
                format!("{}: {que}", p.nombre()),
                "h",
                horas * p.parte(r) / CIEN,
                b.coste(*p),
                Tipo::ManoObra,
            )
        })
        .collect()
}

/// Honorarios de referencia de mercado (baremo en % del PEM con mínimos).
pub fn referencia(b: &Baremo, e: &Expediente) -> Decimal {
    let proyecto = e.proyecto();
    let n_viv = d(e.n_viviendas());
    let minimo = if !proyecto && !b.tramitacion_minimo_memoria.is_zero() {
        b.tramitacion_minimo_memoria
    } else {
        b.tramitacion_minimo
    };
    let tramos = if !proyecto && !b.tramitacion_memoria.is_empty() {
        &b.tramitacion_memoria
    } else {
        &b.tramitacion
    };
    let mut r = por_pem(tramos, e.pem).0.max(minimo).max(b.minimo_vivienda * n_viv);
    if e.ajeno {
        r = redondear(r * (CIEN + b.recargo_ajeno) / CIEN, 2);
    }
    if proyecto && !e.ajeno && !b.redaccion.is_empty() {
        r += por_pem(&b.redaccion, e.pem).0.max(b.redaccion_minimo);
    }
    if e.disciplina == Disciplina::Rite && e.justificar_rite {
        r += redondear(e.pem * b.justif_rite_pct / CIEN, 2).max(b.justif_rite_minimo);
    }
    if e.disciplina == Disciplina::Rite && e.circuitos_rsif > 0 {
        let (m, rep) = e.rsif_modelos_repetidos();
        let p_rep = if b.rsif_repetido.is_zero() {
            b.rsif_circuito
        } else {
            b.rsif_repetido
        };
        r += (d(m) * b.rsif_circuito + d(rep) * p_rep).max(b.rsif_minimo);
    }
    r
}

/// Calcula la partida de legalización de un expediente con un baremo:
/// nuestras horas a nuestro coste, desplazamientos y margen, y los
/// repercutidos sin margen.
pub fn calcular(b: &Baremo, e: &Expediente) -> Calculo {
    let mut c = calcular_sin_revisiones(b, e);
    if e.proyecto() {
        c.texto.push_str(&format!(
            " Incluye {} de los planos de arquitectura; las revisiones adicionales se valorarán aparte por \
             horas de oficina técnica.",
            match e.revisiones_arquitectura {
                0 => "la versión vigente".to_owned(),
                1 => "1 revisión".to_owned(),
                n => format!("{n} revisiones"),
            }
        ));
    }
    c
}

fn calcular_sin_revisiones(b: &Baremo, e: &Expediente) -> Calculo {
    // Tablas públicas del año (EICI RITE, tasa frigorífica) sobre el baremo
    let carpeta = ruta().and_then(|r| r.parent().map(Path::to_path_buf));
    let b = &comunidades::con_publicas(b, e.comunidad, e.disciplina, carpeta.as_deref());
    let mut c = Calculo::default();
    let proyecto = e.proyecto();
    let doc = if proyecto { "proyecto" } else { "memoria técnica" };
    let viviendas = e.n_viviendas();
    let n_viv = d(viviendas);

    // 1. Memoria técnica, o tramitación y dirección de la instalación
    let (titulo, que, horas, reparto) = if proyecto {
        (
            "Tramitación y dirección de la instalación",
            "tramitación y dirección de la instalación",
            &b.horas_tramitacion,
            &b.reparto_tramitacion,
        )
    } else {
        (
            "Elaboración y tramitación de la memoria técnica",
            "memoria técnica, as-built y tramitación",
            &b.horas_memoria,
            &b.reparto_memoria,
        )
    };
    let pci_memoria = !proyecto && e.disciplina == Disciplina::Pci;
    let horas = if pci_memoria && b.horas_memoria_pci != Horas::default() {
        &b.horas_memoria_pci
    } else {
        horas
    };
    let mut h = horas.de(e.pem, n_viv);
    let mut regla = horas.texto(n_viv);
    if pci_memoria && !b.horas_pci_instalacion.is_zero() {
        let n = e.instalaciones_pci.max(1);
        h += d(n) * b.horas_pci_instalacion;
        regla.push_str(&format!(" + {n} instalaciones × {} h", corto(b.horas_pci_instalacion)));
    }
    if e.ajeno && !b.recargo_ajeno.is_zero() {
        h = h * (CIEN + b.recargo_ajeno) / CIEN;
        regla.push_str(&format!(
            ", +{} % por revisar el proyecto de otro técnico",
            corto(b.recargo_ajeno)
        ));
    }
    c.bloques.push(Bloque {
        titulo: titulo.into(),
        regla: format!("{} h ({regla})", num(h, 1)),
        lineas: horas_perfil(b, que, h, reparto),
    });

    // 2. Proyecto: redacción (si es propio), planos as-built y cálculos
    if proyecto {
        let mut tareas = Vec::new();
        if !e.ajeno {
            tareas.push((
                "Redacción del proyecto de legalización (as-built)",
                "redacción: memoria, presupuesto, pliego y seguridad y salud",
                if e.disciplina == Disciplina::Pci && b.horas_redaccion_pci != Horas::default() {
                    &b.horas_redaccion_pci
                } else {
                    &b.horas_redaccion
                },
                &b.reparto_redaccion,
            ));
        }
        tareas.push((
            "Anexos: certificados, fichas técnicas y manuales",
            "anexos: certificados, fichas y manuales",
            &b.horas_anexos,
            &b.reparto_anexos,
        ));
        let revisiones = e.revisiones_arquitectura;
        tareas.push(("Planos as-built", "planos as-built", &b.horas_planos, &b.reparto_planos));
        if !e.ajeno && e.disciplina == Disciplina::Rite {
            tareas.push((
                "Cálculos justificativos",
                "cálculos justificativos",
                &b.horas_calculos,
                &b.reparto_calculos,
            ));
        }
        for (titulo, que, horas, reparto) in tareas {
            let mut h = horas.de(e.pem, n_viv);
            let mut regla = horas.texto(n_viv);
            if titulo == "Planos as-built" && revisiones > 0 && !b.horas_revision_plano.is_zero() {
                let (n, estimado) = if e.planos > 0 {
                    (d(e.planos), false)
                } else if b.horas_por_plano > Decimal::ZERO {
                    ((h / b.horas_por_plano).ceil().max(Decimal::ONE), true)
                } else {
                    (Decimal::ONE, true)
                };
                h += d(revisiones) * n * b.horas_revision_plano;
                regla.push_str(&format!(
                    "; + {revisiones} revisiones de arquitectura × {} planos{} × {} h",
                    n,
                    if estimado { " (estimados)" } else { "" },
                    corto(b.horas_revision_plano)
                ));
            }
            if h > Decimal::ZERO {
                c.bloques.push(Bloque {
                    titulo: titulo.into(),
                    regla: format!("{} h ({regla})", num(h, 1)),
                    lineas: horas_perfil(b, que, h, reparto),
                });
            }
        }
        if !e.ajeno && e.disciplina == Disciplina::Pci {
            let mut h = b.horas_calc_pci_base;
            let mut partes = vec![format!("{} h", corto(b.horas_calc_pci_base))];
            if e.pci_bie {
                h += b.horas_calc_bie;
                partes.push(format!("hidráulico de BIE {} h", corto(b.horas_calc_bie)));
            }
            if e.pci_deteccion {
                h += b.horas_calc_deteccion;
                partes.push(format!(
                    "cobertura y baterías de detección {} h",
                    corto(b.horas_calc_deteccion)
                ));
            }
            if h > Decimal::ZERO {
                c.bloques.push(Bloque {
                    titulo: "Cálculos justificativos".into(),
                    regla: format!("{} h ({})", num(h, 1), partes.join(" + ")),
                    lineas: horas_perfil(b, "cálculos justificativos PCI", h, &b.reparto_calculos),
                });
            }
        }
    }

    // 3. Justificaciones
    if e.disciplina == Disciplina::Rite && e.justificar_rite {
        let h = b.horas_justif_rite.de(e.pem, n_viv);
        if h > Decimal::ZERO {
            c.bloques.push(Bloque {
                titulo: "Justificación RITE".into(),
                regla: format!("{} h ({})", num(h, 1), b.horas_justif_rite.texto(n_viv)),
                lineas: horas_perfil(b, "justificación RITE", h, &b.reparto_justificacion),
            });
        }
    }
    let mut rep_if = Vec::new();
    if e.disciplina == Disciplina::Rite && e.circuitos_rsif > 0 {
        let (modelos, repetidos) = e.rsif_modelos_repetidos();
        // Los primeros circuitos van en las horas fijas; se descuentan primero
        // de los modelos distintos.
        let incluidos = b.rsif_circuitos_base;
        let extra_modelos = (d(modelos) - incluidos).max(Decimal::ZERO);
        let extra_repetidos = (d(e.circuitos_rsif) - incluidos).max(Decimal::ZERO) - extra_modelos;
        let extra_repetidos = extra_repetidos.max(Decimal::ZERO).min(d(repetidos));
        let h = b.rsif_horas_base + extra_modelos * b.rsif_horas_modelo + extra_repetidos * b.rsif_horas_repetido;
        if h > Decimal::ZERO {
            let mut regla = format!("{} h", corto(b.rsif_horas_base));
            if !incluidos.is_zero() {
                regla.push_str(&format!(" hasta {} circuitos", corto(incluidos)));
            }
            if !extra_modelos.is_zero() {
                regla.push_str(&format!(
                    " + {} modelos × {} h",
                    extra_modelos,
                    corto(b.rsif_horas_modelo)
                ));
            }
            if !extra_repetidos.is_zero() {
                regla.push_str(&format!(
                    " + {} repetidos × {} h",
                    extra_repetidos,
                    corto(b.rsif_horas_repetido)
                ));
            }
            c.bloques.push(Bloque {
                titulo: format!("Justificación RSIF ({} circuitos)", e.circuitos_rsif),
                regla: format!("{} h ({regla})", num(h, 1)),
                lineas: horas_perfil(b, "justificación RSIF", h, &b.reparto_justificacion),
            });
        }
        if e.repercutir
            && e.disciplina == Disciplina::Rite
            && let Some(nivel) = e.registro_if
        {
            let (txt, eici) = match nivel {
                RegistroIf::MemoriaA2l => ("memoria nivel 1 (A2L)", b.eici_if_memoria_a2l),
                RegistroIf::MemoriaL1 => ("memoria nivel 2 (L1)", b.eici_if_memoria_l1),
                RegistroIf::Proyecto => ("proyecto nivel 2 sin sala", b.eici_if_proyecto),
                RegistroIf::ProyectoConSala => ("proyecto nivel 2 con sala", b.eici_if_proyecto_sala),
            };
            rep_if.push(importe_fijo(
                format!("EICI registro instalación frigorífica, {txt}"),
                eici,
                Tipo::Repercutido,
            ));
            if e.if_primario && !b.eici_if_primario.is_zero() {
                rep_if.push(importe_fijo(
                    "EICI frigoríficas: coste adicional por circuito primario".into(),
                    b.eici_if_primario,
                    Tipo::Repercutido,
                ));
            }
            if !b.tasa_if.is_zero() {
                rep_if.push(importe_fijo(
                    "Tasa de registro de instalación frigorífica".into(),
                    b.tasa_if,
                    Tipo::Repercutido,
                ));
            }
        }
    }

    // 4. Visitas: de obra y de la OCA
    let horas_visita = if !proyecto && !b.horas_visita_memoria.is_zero() {
        b.horas_visita_memoria
    } else {
        b.horas_visita_obra
    };
    if e.visitas_obra > 0 && !horas_visita.is_zero() {
        c.bloques.push(Bloque {
            titulo: format!("Visitas a obra ({})", e.visitas_obra),
            regla: format!("{} h por visita", corto(horas_visita)),
            lineas: vec![por_unidad(
                format!(
                    "{}: {} en obra",
                    Perfil::Tecnico.nombre(),
                    if proyecto {
                        "dirección de la instalación"
                    } else {
                        "comprobación"
                    }
                ),
                "h",
                horas_visita * d(e.visitas_obra),
                b.coste_tecnico,
                Tipo::ManoObra,
            )],
        });
    }
    let inspeccion = proyecto || (e.disciplina == Disciplina::Pci && e.pci_inspeccionable);
    let visitas_oca = u32::from(inspeccion) + e.segundas_visitas;
    if visitas_oca > 0 && !b.oca_horas.is_zero() {
        c.bloques.push(Bloque {
            titulo: format!("Visitas de inspección de la OCA ({visitas_oca})"),
            regla: format!("{} h por visita", corto(b.oca_horas)),
            lineas: vec![por_unidad(
                format!(
                    "{}: preparación y asistencia a la visita de la OCA",
                    Perfil::Tecnico.nombre()
                ),
                "h",
                b.oca_horas * d(visitas_oca),
                b.coste_tecnico,
                Tipo::ManoObra,
            )],
        });
    }

    // 5. Desplazamientos
    let viajes = e.visitas_obra + visitas_oca;
    if viajes > 0 {
        let km = if e.km > Decimal::ZERO { e.km } else { b.viaje_km };
        let horas = if e.horas_viaje > Decimal::ZERO {
            e.horas_viaje
        } else {
            b.viaje_horas
        };
        let v = d(viajes);
        let mut lineas = Vec::new();
        if !horas.is_zero() {
            lineas.push(por_unidad(
                format!("{}: horas de viaje", Perfil::Tecnico.nombre()),
                "h",
                horas * v,
                b.coste_tecnico,
                Tipo::ManoObra,
            ));
        }
        if !km.is_zero() && !b.km.is_zero() {
            lineas.push(por_unidad("Kilometraje".into(), "km", km * v, b.km, Tipo::Indirecto));
        }
        if !b.aparcamiento.is_zero() {
            lineas.push(por_unidad(
                "Aparcamiento".into(),
                "ud",
                v,
                b.aparcamiento,
                Tipo::Indirecto,
            ));
        }
        if km > b.km_umbral && !b.dieta.is_zero() {
            lineas.push(por_unidad("Dietas".into(), "ud", v, b.dieta, Tipo::Indirecto));
        }
        if !lineas.is_empty() {
            c.bloques.push(Bloque {
                titulo: format!("Desplazamientos ({viajes} viajes)"),
                regla: format!(
                    "{} visitas a obra + {visitas_oca} de la OCA; {} km y {} h por viaje",
                    e.visitas_obra,
                    corto(km),
                    corto(horas)
                ),
                lineas,
            });
        }
    }

    // 5b. Jornadas completas: el total de horas se redondea al alza a jornadas
    // y la diferencia va en un bloque propio, repartida como la tarea principal.
    let mut horas_mo: Decimal = c.lineas().filter(|l| l.unidad == "h").map(|l| l.cantidad).sum();
    let jornada = if proyecto {
        b.horas_jornada
    } else {
        b.horas_jornada_memoria
    };
    if jornada > Decimal::ZERO && horas_mo > Decimal::ZERO {
        let jornadas = (horas_mo / jornada).ceil();
        let extra = jornadas * jornada - horas_mo;
        if extra > Decimal::ZERO {
            let mut nuevas = horas_perfil(b, "ajuste a jornada completa", extra, reparto);
            // El redondeo de cada línea no debe descuadrar el total.
            let suma: Decimal = nuevas.iter().map(|l| l.cantidad).sum();
            if let Some(ultima) = nuevas.last_mut() {
                ultima.cantidad += extra - suma;
            }
            // Antes de los desplazamientos no hace falta: va al final de la mano de obra.
            c.bloques.push(Bloque {
                titulo: "Ajuste a jornada completa".into(),
                regla: format!(
                    "{} h para completar {} jornadas de {} h ({} h de trabajo)",
                    num(extra, 1),
                    jornadas,
                    corto(jornada),
                    num(horas_mo, 1)
                ),
                lineas: nuevas,
            });
            horas_mo = jornadas * jornada;
        }
    }

    // 5c. Baremo sencillo: los honorarios salen de las jornadas del ingeniero
    // o del % del PEM; del cálculo detallado solo quedan los gastos de viaje.
    let simple = &b.simple;
    if simple.activo {
        let gastos: Vec<Linea> = c
            .bloques
            .iter()
            .filter(|bl| bl.titulo.starts_with("Desplazamientos"))
            .flat_map(|bl| bl.lineas.iter().filter(|l| l.tipo == Tipo::Indirecto).cloned())
            .collect();
        c.bloques.clear();
        let bloque = match e.cobro {
            Cobro::Jornadas => {
                let j = simple.jornadas(e);
                let n = j.de(e.pem);
                horas_mo = n * simple.horas_jornada;
                Bloque {
                    titulo: format!("Honorarios del ingeniero ({doc})"),
                    regla: format!(
                        "{} jornadas fijas + {} por cada 100.000 € de PEM, al alza: {} jornadas",
                        corto(j.fijas),
                        corto(j.por_100k),
                        corto(n)
                    ),
                    lineas: vec![por_unidad(
                        format!("Jornada de ingeniero: {doc}, as-built y tramitación"),
                        "jornada",
                        n,
                        simple.coste_jornada,
                        Tipo::ManoObra,
                    )],
                }
            }
            Cobro::PorcentajePem => {
                let (pct, minimo) = if proyecto {
                    (simple.pct_proyecto, simple.minimo_proyecto)
                } else {
                    (simple.pct_memoria, simple.minimo_memoria)
                };
                let importe = (e.pem * pct / CIEN).max(minimo);
                horas_mo = Decimal::ZERO;
                Bloque {
                    titulo: format!("Honorarios del ingeniero ({doc})"),
                    regla: format!("{} % de {} de PEM, mínimo {}", corto(pct), eur(e.pem), eur(minimo)),
                    lineas: vec![importe_fijo(
                        format!("Honorarios de {doc}, as-built y tramitación ({} % del PEM)", corto(pct)),
                        importe,
                        Tipo::ManoObra,
                    )],
                }
            }
        };
        c.bloques.push(bloque);
        if !gastos.is_empty() {
            c.bloques.push(Bloque {
                titulo: "Gastos de desplazamiento".into(),
                regla: "Kilometraje, aparcamiento y dietas de las visitas".into(),
                lineas: gastos,
            });
        }
    }

    // 6. Margen: instalador, sobre venta; ingeniería, según tamaño del encargo
    let base: Decimal = c.lineas().map(Linea::importe).sum();
    // Rol instalador: sin margen en la partida; lo pone la obra (sus costes
    // indirectos y su margen sobre venta), como al resto de partidas.
    let tamano = e.tamano.unwrap_or_else(|| b.tamano_por_horas(horas_mo));
    // El % del PEM ya es un honorario de venta: sin margen encima.
    let pct = if e.rol == Rol::Ingenieria && !(simple.activo && e.cobro == Cobro::PorcentajePem) {
        b.margen_de(tamano)
    } else {
        Decimal::ZERO
    };
    if e.rol == Rol::Ingenieria {
        c.tamano = Some(tamano);
        c.pct_margen = pct;
    }
    if !pct.is_zero() {
        let precio = redondear(base / CIEN, 3);
        c.bloques.push(Bloque {
            titulo: "Costes indirectos, gestión y beneficio".into(),
            regla: format!("{} % (encargo {}) sobre {}", corto(pct), tamano.nombre(), eur(base)),
            lineas: vec![Linea {
                resumen: "Costes indirectos, gestión y beneficio de ingeniería".into(),
                unidad: "%".into(),
                cantidad: pct,
                precio,
                tipo: Tipo::Margen,
            }],
        });
    }
    c.referencia = referencia(b, e);

    // 7. Repercutidos
    if e.repercutir {
        let mut lineas = repercutidos(b, e, &mut c.avisos);
        if e.segundas_visitas > 0 && !b.eici_segunda_visita.is_zero() {
            lineas.push(por_unidad(
                "EICI segunda visita o posterior".into(),
                "ud",
                d(e.segundas_visitas),
                b.eici_segunda_visita,
                Tipo::Repercutido,
            ));
        }
        lineas.extend(rep_if);
        aplicar_comunidad(b, e, &mut lineas, &mut c.avisos);
        if !lineas.is_empty() {
            c.bloques.push(Bloque {
                titulo: "Tasas, inspección y visados (repercutidos sin margen)".into(),
                regla: "Tablas oficiales del año".into(),
                lineas,
            });
        }
    }

    for l in c.bloques.iter().flat_map(|b| &b.lineas) {
        match l.tipo {
            Tipo::ManoObra => {
                c.coste += l.importe();
                if l.unidad == "h" {
                    c.horas += l.cantidad;
                }
            }
            Tipo::Indirecto => c.coste += l.importe(),
            Tipo::Margen => c.margen += l.importe(),
            Tipo::Repercutido => c.repercutidos += l.importe(),
        }
    }
    if simple.activo {
        c.horas = horas_mo;
    }
    c.avisos.extend(e.avisos_documentacion());
    match e.documento_exigido() {
        Some(Some(Documento::Proyecto)) if !proyecto => c.avisos.push(format!(
            "Con {} kW (suma de generadores, RITE art. 15.2) hace falta proyecto, no memoria técnica.",
            corto(e.potencia())
        )),
        Some(Some(Documento::Memoria)) if proyecto => c.avisos.push(format!(
            "Con {} kW basta con memoria técnica (RITE art. 15); el proyecto es opcional.",
            corto(e.potencia())
        )),
        Some(None) => c.avisos.push(format!(
            "Con {} kW (menos de 5 kW) el RITE no exige memoria ni proyecto.",
            corto(e.potencia())
        )),
        _ => {}
    }
    if e.pem <= Decimal::ZERO {
        c.avisos
            .push("El PEM de la instalación es cero: los honorarios quedan en el mínimo. Si la legalización va aparte, fuerce el PEM.".into());
    }

    c.resumen = format!("Legalización de {} mediante {doc}", e.disciplina.nombre());
    let tasas = if e.repercutir {
        if proyecto {
            ", con tasas, inspección de la EICI y visados"
        } else {
            ", con tasas e inspección de la EICI"
        }
    } else {
        ""
    };
    c.texto = match (e.disciplina, proyecto) {
        (Disciplina::Rite, true) => format!(
            "Legalización de las instalaciones térmicas (RITE) mediante proyecto{}. Incluye memoria, presupuesto, \
             pliego de condiciones, estudio de seguridad y salud y anexos (certificados, fichas y manuales), \
             dirección de la instalación y certificado final, planos as-built, cálculos justificativos, libro de uso y \
             mantenimiento, cumplimentación de la documentación 3.1.5, aportación del CIE del instalador \
             eléctrico, asistencia a la inspección de la OCA, desplazamientos y gestión del expediente ante \
             el órgano competente de la Comunidad Autónoma{tasas}.",
            if e.ajeno {
                " de otro técnico"
            } else {
                ", incluida su redacción sobre la instalación ejecutada (as-built)"
            }
        ),
        (Disciplina::Rite, false) => format!(
            "Legalización de las instalaciones térmicas (RITE) mediante memoria técnica sobre la instalación ejecutada (as-built). Incluye elaboración \
             de la memoria con la justificación del RITE y, en su caso, del RSIF, comprobación en obra, planos as-built, libro de uso \
             y mantenimiento, cumplimentación de la documentación 3.1.5, aportación del CIE del instalador \
             eléctrico, desplazamientos y gestión del expediente ante el órgano competente de la Comunidad \
             Autónoma{tasas}."
        ),
        (Disciplina::Pci, true) => format!(
            "Legalización de las instalaciones de protección contra incendios (RIPCI) mediante proyecto{}. \
             Incluye dirección de la instalación y certificado final, planos as-built, cálculos \
             justificativos, manual de uso y mantenimiento, asistencia a la inspección de la OCA, \
             desplazamientos y gestión del expediente ante el órgano competente de la Comunidad \
             Autónoma{tasas}.",
            if e.ajeno {
                " de otro técnico"
            } else {
                ", incluida su redacción sobre la instalación ejecutada (as-built)"
            }
        ),
        (Disciplina::Pci, false) => format!(
            "Legalización de las instalaciones de protección contra incendios (RIPCI) mediante memoria \
             técnica{}. Incluye elaboración de la memoria, solicitud de conformidad de la instalación \
             (firmada por el titular), certificado de la empresa instaladora y acta de pruebas a presión, \
             certificado de dirección y terminación de obra, comprobación en obra, planos as-built, manual \
             de uso y mantenimiento, desplazamientos y gestión del expediente ante el órgano competente de \
             la Comunidad Autónoma{tasas}.",
            if e.pci_inspeccionable {
                " inspeccionable, con asistencia a la inspección de la OCA"
            } else {
                ""
            }
        ),
    };
    c
}

/// EICI de la tabla de proyectos PCI (nº de instalaciones × superficie).
fn eici_pci_proyecto(b: &Baremo, e: &Expediente) -> Option<Decimal> {
    let fila = (e.instalaciones_pci.max(1) as usize - 1).min(b.eici_pci_proyecto.len().saturating_sub(1));
    let col = b
        .eici_pci_superficies
        .iter()
        .position(|&s| e.superficie < s)
        .unwrap_or(b.eici_pci_superficies.len());
    b.eici_pci_proyecto
        .get(fila)
        .and_then(|f| f.get(col.min(f.len().saturating_sub(1))))
        .copied()
}

/// Tasas, EICI y OCA según la comunidad: las tasas públicas del año (si
/// están) sustituyen a las del baremo; fuera de Madrid no hay EICI.
/// RITE en Galicia: inspección inicial (Orden de 24/02/2010, art. 6.1).
fn gran_potencia(e: &Expediente) -> bool {
    e.potencia_calor_kw > d(5000) || e.potencia_frio_kw > d(1000)
}

fn aplicar_comunidad(b: &Baremo, e: &Expediente, l: &mut Vec<Linea>, avisos: &mut Vec<String>) {
    let reglas = e.comunidad.reglas();
    if !reglas.eici {
        l.retain(|x| !x.resumen.starts_with("EICI") && x.resumen != "Tasa de registro de instalación frigorífica");
    }
    let proyecto = e.documento == Documento::Proyecto;
    let prefijo = match e.disciplina {
        Disciplina::Pci => "Tasa de registro PCI",
        Disciplina::Rite => "Tasa de registro RITE",
    };
    let carpeta = ruta().and_then(|r| r.parent().map(Path::to_path_buf));
    let publicas = comunidades::tasas(e.comunidad, b.anio, carpeta.as_deref());
    let nueva = publicas.as_ref().and_then(|t| {
        let etiqueta = format!("{} {}", reglas.nombre, t.anio);
        let n_viv = e.n_viviendas();
        match e.disciplina {
            Disciplina::Pci => {
                let p = t.pci.as_ref()?;
                if let Some(f) = &p.lineal {
                    return Some(importe_fijo(
                        format!("{prefijo} ({}: {} m²; tasa {etiqueta})", f.codigo, corto(e.superficie)),
                        f.importe(Decimal::ZERO, e.superficie),
                        Tipo::Repercutido,
                    ));
                }
                if proyecto {
                    p.proyecto.as_ref()?.importe(e.pem).map(|v| {
                        importe_fijo(
                            format!("{prefijo}, proyecto (inversión {}; tasa {etiqueta})", eur(e.pem)),
                            v,
                            Tipo::Repercutido,
                        )
                    })
                } else {
                    p.memoria
                        .map(|v| importe_fijo(format!("{prefijo}, memoria (tasa {etiqueta})"), v, Tipo::Repercutido))
                }
            }
            Disciplina::Rite => {
                let r = t.rite.as_ref()?;
                if let Some(f) = &r.lineal {
                    return Some(importe_fijo(
                        format!("{prefijo} ({}: {} kW; tasa {etiqueta})", f.codigo, corto(e.potencia())),
                        f.importe(e.potencia(), Decimal::ZERO),
                        Tipo::Repercutido,
                    ));
                }
                if proyecto {
                    r.proyecto.as_ref()?.importe(e.pem).map(|v| {
                        importe_fijo(
                            format!("{prefijo}, proyecto (inversión {}; tasa {etiqueta})", eur(e.pem)),
                            v,
                            Tipo::Repercutido,
                        )
                    })
                } else if n_viv > 0 {
                    r.memoria_vivienda.map(|v| {
                        por_unidad(
                            format!("{prefijo}, memoria de vivienda (tasa {etiqueta})"),
                            "ud",
                            d(n_viv),
                            v,
                            Tipo::Repercutido,
                        )
                    })
                } else {
                    r.memoria_otro
                        .map(|v| importe_fijo(format!("{prefijo}, memoria (tasa {etiqueta})"), v, Tipo::Repercutido))
                }
            }
        }
    });
    match nueva {
        Some(linea) => {
            l.retain(|x| !x.resumen.starts_with(prefijo));
            l.insert(0, linea);
        }
        None if reglas.sin_tasa.is_some() => {
            // Sin tasa de registro (declaración responsable)
            l.retain(|x| !x.resumen.starts_with(prefijo));
        }
        None if e.comunidad != Comunidad::Madrid => {
            l.retain(|x| !x.resumen.starts_with(prefijo));
            avisos.push(format!(
                "Faltan las tasas de {} de {} en el programa: añada su fichero o póngalas a mano.",
                reglas.nombre, b.anio
            ));
        }
        None => {}
    }
    if e.comunidad == Comunidad::Galicia && e.disciplina == Disciplina::Pci && e.repercutir {
        avisos.push(
            "Galicia: la tasa 32.19.11 suma además 10 € por nivel de riesgo; en uso no industrial confirme el nivel con la Xefatura Territorial.".into(),
        );
    }
    if e.comunidad == Comunidad::Galicia && e.modificacion && !e.existente && e.repercutir {
        avisos.push(
            "Galicia: una modificación paga la tasa sobre la variación (32.19.34 PCI, 32.19.36 RITE): ajuste kW o m² a lo que cambia.".into(),
        );
    }
    if e.modificacion && !e.existente {
        avisos.push(format!(
            "Modificación de una instalación ya registrada: aporte el nº de expediente anterior. {}",
            match e.disciplina {
                Disciplina::Rite => "Memoria o proyecto según la potencia de la instalación tras la reforma (RITE art. 15); en Madrid, mismo trámite ante la EICI (Orden 9343/2003). Ingeniería lo confirma.",
                Disciplina::Pci => "Se documenta lo modificado y se actualiza el registro; confirme con ingeniería si el cambio pasa de memoria a proyecto.",
            }
        ));
    }
    if e.existente {
        match e.comunidad {
            Comunidad::Andalucia => {
                // Tarifa 7.4: la regularización paga el doble de la tasa
                for x in l.iter_mut().filter(|x| x.resumen.starts_with(prefijo)) {
                    x.precio *= Decimal::TWO;
                    x.resumen.push_str(", regularización ×2 (tarifa 7.4)");
                }
            }
            _ if publicas.as_ref().is_some_and(|t| t.recargo_regularizacion.is_some()) => {
                let pct = publicas.as_ref().and_then(|t| t.recargo_regularizacion).unwrap_or_default();
                for x in l.iter_mut().filter(|x| x.resumen.starts_with(prefijo)) {
                    x.precio = (x.precio * (Decimal::ONE_HUNDRED + pct) / Decimal::ONE_HUNDRED).round_dp(2);
                    x.resumen.push_str(&format!(", regularización +{} %", corto(pct)));
                }
            }
            Comunidad::Aragon => avisos.push(
                "Aragón, instalación existente: regularización con acta de inspección de una OCA (C0051) y memoria de regularización."
                    .into(),
            ),
            _ => avisos.push(format!(
                "Instalación existente (regularización) en {}: confirme requisitos y tasa.",
                reglas.nombre
            )),
        }
    }
    if e.comunidad == Comunidad::Andalucia {
        avisos.push(
            "Andalucía: la Junta avisa de que la tarifa 7.2 no se aplica hasta que se publique la orden que active sus herramientas; compruébelo antes de liquidar.".into(),
        );
    }
    let oca = match e.disciplina {
        Disciplina::Pci => reglas.inspeccion_pci,
        Disciplina::Rite => reglas.inspeccion_rite,
    };
    let necesita_oca = !reglas.eici
        && match oca {
            Inspeccion::Siempre => true,
            Inspeccion::Mas70kW => e.potencia() > d(70),
            Inspeccion::GranPotencia => gran_potencia(e),
            Inspeccion::ConProyecto => proyecto,
            Inspeccion::No | Inspeccion::AConfirmar => false,
        };
    if necesita_oca {
        avisos.push(format!(
            "{}: hace falta inspección inicial de una OCA; añada su tarifa a mano (aún no está en el programa).",
            reglas.nombre
        ));
    }
}

fn repercutidos(b: &Baremo, e: &Expediente, avisos: &mut Vec<String>) -> Vec<Linea> {
    let mut r = Vec::new();
    let proyecto = e.documento == Documento::Proyecto;
    let viviendas = e.n_viviendas();
    let n_viv = d(viviendas);
    let fijo = |r: &mut Vec<Linea>, txt: String, v: Decimal| {
        if !v.is_zero() {
            r.push(importe_fijo(txt, v, Tipo::Repercutido));
        }
    };
    match (e.disciplina, proyecto) {
        (Disciplina::Rite, true) => {
            match escalon(&b.tasa_rite_proyecto, e.pem) {
                Some(v) => fijo(
                    &mut r,
                    format!("Tasa de registro RITE, proyecto (inversión {})", eur(e.pem)),
                    v,
                ),
                None => avisos.push("La tabla de tasas RITE de proyecto no cubre este PEM.".into()),
            }
            if viviendas > 0 && !e.sala_maquinas {
                let v = escalon(&b.eici_rite_viviendas, n_viv)
                    .unwrap_or(b.eici_rite_viviendas_base + b.eici_rite_por_vivienda * n_viv);
                fijo(
                    &mut r,
                    format!("EICI proyecto RITE, edificio de {viviendas} viviendas"),
                    v,
                );
            } else {
                let ultimo = b.eici_rite_kw.last().and_then(|tr| tr.hasta);
                let v = match escalon(&b.eici_rite_kw, e.potencia()) {
                    Some(v) => v,
                    None => {
                        let tope = ultimo.unwrap_or(Decimal::ZERO);
                        let base = b.eici_rite_kw.last().map_or(Decimal::ZERO, |tr| tr.valor);
                        base + b.eici_rite_por_100kw * ((e.potencia() - tope) / CIEN).ceil()
                    }
                };
                fijo(&mut r, format!("EICI proyecto RITE ({} kW)", num(e.potencia(), 0)), v);
            }
            if e.primario_frio {
                fijo(
                    &mut r,
                    "EICI coste adicional por primario frigorífico".into(),
                    b.eici_rite_primario,
                );
            }
        }
        (Disciplina::Rite, false) => {
            if viviendas > 0 {
                if !b.tasa_rite_memoria_vivienda.is_zero() {
                    r.push(por_unidad(
                        "Tasa de registro RITE, memoria de vivienda".into(),
                        "ud",
                        n_viv,
                        b.tasa_rite_memoria_vivienda,
                        Tipo::Repercutido,
                    ));
                }
                let eici = if e.primario_frio {
                    b.eici_rite_memoria_primario
                } else {
                    b.eici_rite_memoria
                };
                if !eici.is_zero() {
                    r.push(por_unidad(
                        format!(
                            "EICI memoria individual de vivienda{}",
                            if e.primario_frio {
                                " con primario frigorífico"
                            } else {
                                ""
                            }
                        ),
                        "ud",
                        n_viv,
                        eici,
                        Tipo::Repercutido,
                    ));
                }
            } else {
                fijo(
                    &mut r,
                    "Tasa de registro RITE, memoria (no vivienda)".into(),
                    b.tasa_rite_memoria_otro,
                );
                let eici = if e.primario_frio {
                    b.eici_rite_memoria_primario
                } else {
                    b.eici_rite_memoria
                };
                fijo(
                    &mut r,
                    format!(
                        "EICI memoria técnica{}",
                        if e.primario_frio {
                            " con primario frigorífico"
                        } else {
                            ""
                        }
                    ),
                    eici,
                );
            }
        }
        (Disciplina::Pci, true) => {
            let v = escalon(&b.tasa_pci, e.pem).unwrap_or_else(|| {
                if b.tasa_pci_tam_bloque.is_zero() {
                    Decimal::ZERO
                } else {
                    b.tasa_pci_bloque * (e.pem / b.tasa_pci_tam_bloque).ceil()
                }
            });
            fijo(
                &mut r,
                format!("Tasa de registro PCI, proyecto (inversión {})", eur(e.pem)),
                v,
            );
            match eici_pci_proyecto(b, e) {
                Some(v) => fijo(
                    &mut r,
                    format!(
                        "EICI proyecto PCI ({} instalaciones, {} m²)",
                        e.instalaciones_pci,
                        num(e.superficie, 0)
                    ),
                    v,
                ),
                None => avisos.push("Falta la tabla EICI de proyectos PCI en el baremo.".into()),
            }
            if e.presion_diferencial {
                fijo(
                    &mut r,
                    "EICI coste adicional por sistema de presión diferencial".into(),
                    b.eici_pci_presion,
                );
            }
        }
        (Disciplina::Pci, false) if e.pci_inspeccionable => {
            fijo(&mut r, "Tasa de registro PCI, memoria".into(), b.tasa_pci_memoria);
            match eici_pci_proyecto(b, e) {
                Some(v) => fijo(
                    &mut r,
                    format!(
                        "EICI memoria inspeccionable PCI, tarifa de proyecto ({} instalaciones, {} m²)",
                        e.instalaciones_pci,
                        num(e.superficie, 0)
                    ),
                    v,
                ),
                None => avisos.push("Falta la tabla EICI de proyectos PCI en el baremo.".into()),
            }
            if e.presion_diferencial {
                fijo(
                    &mut r,
                    "EICI coste adicional por sistema de presión diferencial".into(),
                    b.eici_pci_presion,
                );
            }
        }
        (Disciplina::Pci, false) => {
            fijo(&mut r, "Tasa de registro PCI, memoria".into(), b.tasa_pci_memoria);
            let i = (e.instalaciones_pci.max(1) as usize - 1).min(b.eici_pci_memoria.len().saturating_sub(1));
            match b.eici_pci_memoria.get(i) {
                Some(&v) => fijo(
                    &mut r,
                    format!("EICI memoria PCI ({} instalaciones)", e.instalaciones_pci),
                    v,
                ),
                None => avisos.push("Falta la tabla EICI de memorias PCI en el baremo.".into()),
            }
        }
    }
    let visado_obligatorio = e.disciplina == Disciplina::Pci && e.comunidad.reglas().visado_obligatorio_pci;
    if proyecto && (e.visar || visado_obligatorio) {
        // Derechos públicos del COGITIM del año si los hay; si no, el baremo
        let carpeta = ruta().and_then(|r| r.parent().map(Path::to_path_buf));
        let (vp, vd, de) = match comunidades::visado(b.anio, carpeta.as_deref()) {
            Some(col) => {
                let (p, dd) = col.derechos(e.pem, b.visado_direccion_obra);
                (
                    p,
                    dd,
                    format!(" ({} {})", col.colegio.split(' ').next().unwrap_or("colegio"), col.anio),
                )
            }
            None => {
                let v: Decimal = por_tramos(&b.visado, e.pem)
                    .iter()
                    .map(|(_, _, k, parte)| *parte * *k)
                    .sum();
                (
                    v,
                    if b.visado_direccion_obra { v } else { Decimal::ZERO },
                    String::new(),
                )
            }
        };
        fijo(
            &mut r,
            format!("Derechos de visado del proyecto (PEM {}){de}", eur(e.pem)),
            vp,
        );
        fijo(
            &mut r,
            format!("Derechos de visado del certificado de dirección de obra{de}"),
            vd,
        );
    }
    r
}

// ------------------------------------------------------- en el presupuesto

/// Código de la partida de una disciplina dentro del capítulo `LEG`.
pub fn codigo_partida(disciplina: Disciplina) -> String {
    format!("{CAPITULO}-{}", disciplina.sigla())
}

/// Importe de cada capítulo de primer nivel (para elegir la base del PEM),
/// sin el de legalización.
pub fn capitulos(p: &Presupuesto) -> Result<Vec<(String, String, Decimal)>, ErrorMotor> {
    let v = p.valorar()?;
    let raiz = p.concepto(&p.raiz)?;
    Ok(raiz
        .descomposicion
        .iter()
        .filter(|l| l.hijo != CAPITULO)
        .filter_map(|l| {
            let c = p.conceptos.get(&l.hijo)?;
            let precio = v.precios.get(&l.hijo).copied().unwrap_or_default();
            Some((c.codigo.clone(), c.resumen.clone(), redondear(precio * l.cantidad(), 2)))
        })
        .collect())
}

/// Escribe (o sustituye) la partida `LEG-<disciplina>` en el capítulo `LEG`
/// con todo su descompuesto. Si algo falla, el presupuesto queda como estaba.
pub fn aplicar(p: &mut Presupuesto, disciplina: Disciplina, calculo: &Calculo) -> Result<(), ErrorMotor> {
    let copia = p.clone();
    let r = aplicar_sin_deshacer(p, disciplina, calculo);
    if r.is_err() {
        *p = copia;
    }
    r
}

fn aplicar_sin_deshacer(p: &mut Presupuesto, disciplina: Disciplina, calculo: &Calculo) -> Result<(), ErrorMotor> {
    let raiz = p.raiz.clone();
    if !p.conceptos.contains_key(CAPITULO) {
        p.nuevo_capitulo(&raiz, CAPITULO, "LEGALIZACIÓN")?;
    }
    let codigo = codigo_partida(disciplina);
    if p.conceptos.contains_key(&codigo) {
        for padre in p.padres(&codigo) {
            p.quitar_y_purgar(&padre, &codigo)?;
        }
    }
    let mut lineas = Vec::new();
    for (i, l) in calculo.lineas().enumerate() {
        let rc = if l.tipo == Tipo::Margen {
            format!("{codigo}%CI")
        } else {
            format!("{codigo}-{:02}", i + 1)
        };
        let concepto = if l.tipo == Tipo::Margen {
            Concepto::porcentaje(&rc, &l.resumen)
        } else {
            Concepto::basico(&rc, &l.unidad, &l.resumen, l.naturaleza(), l.precio)
        };
        p.insertar(concepto)?;
        lineas.push(LineaDescomposicion::new(rc, l.cantidad));
    }
    let mut c = Concepto::partida(&codigo, "ud", &calculo.resumen, lineas);
    c.texto = Some(calculo.texto.clone());
    p.insertar(c)?;
    p.anadir_linea(CAPITULO, &codigo, Decimal::ONE)?;
    p.validar()
}

// ------------------------------------------------------------ paso a paso

/// Estado de un paso del asistente de legalización.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPaso {
    Hecho,
    Revisar,
    Falta,
}

/// Un paso del asistente: qué se ha decidido o calculado, por qué y con qué
/// norma.
#[derive(Debug, Clone, PartialEq)]
pub struct Paso {
    pub titulo: String,
    pub estado: EstadoPaso,
    pub detalle: String,
    /// Norma y página en que se apoya, si la hay.
    pub norma: Option<String>,
}

fn paso(titulo: &str, estado: EstadoPaso, detalle: String, norma: Option<&str>) -> Paso {
    Paso {
        titulo: titulo.to_owned(),
        estado,
        detalle,
        norma: norma.map(str::to_owned),
    }
}

const ORDEN_PCI: &str = "Orden de 12/03/2014 de la Comunidad de Madrid, art. 4 (BOCM n.º 120, 22/05/2014, págs. 29-30)";
const TABLA_SI4: &str = "DB SI 4, tabla 1.1 (texto consolidado de 4/3/2025: general págs. 32-33, docente pág. 34)";
const INSPECCION_PCI: &str = "Orden de 12/03/2014, art. 9.2 a 9.4 (BOCM 22/05/2014, pág. 31); memorias inspeccionables: Res. 14/11/2014 (BOCM 12/12/2014, pág. 44) y Res. 11/04/2019 (BOCM 22/05/2019, pág. 30)";
const DOCUMENTOS_PCI: &str = "Orden de 12/03/2014, art. 5.1 (BOCM 22/05/2014, pág. 30)";
const TASA_PCI: &str = "Comunidad de Madrid, tasa de registro PCI no industrial (epígrafe 3100): tramos por valor de la inversión; tasa única sin proyecto";
const RITE_15: &str = "RITE, art. 15: proyecto por encima de 70 kW; memoria técnica de 5 a 70 kW";

/// Paso a paso para valorar la legalización: uso, documento exigido,
/// inspección, PEM, horas, desplazamientos, costes externos y resultado.
pub fn pasos(b: &Baremo, e: &Expediente) -> Vec<Paso> {
    use EstadoPaso::{Falta, Hecho, Revisar};
    let c = calcular(b, e);
    let proyecto = e.documento == Documento::Proyecto;
    let doc = |d: Documento| match d {
        Documento::Memoria => "memoria técnica",
        Documento::Proyecto => "proyecto",
    };
    let mut v = Vec::new();
    let reglas = e.comunidad.reglas();

    // Comunidad y trámite
    v.push(paso(
        "Comunidad y trámite",
        Hecho,
        format!(
            "{}: {}.",
            reglas.nombre,
            match e.disciplina {
                Disciplina::Pci => reglas.presenta_pci,
                Disciplina::Rite => reglas.presenta_rite,
            }
        ),
        Some(match e.disciplina {
            Disciplina::Pci => reglas.norma_pci,
            Disciplina::Rite => reglas.norma_rite,
        }),
    ));

    // 1. Disciplina y uso
    match e.disciplina {
        Disciplina::Pci => {
            let falta = e.superficie.is_zero() || e.uso_pci == UsoPci::Otro;
            v.push(paso(
                "Disciplina y uso",
                if falta { Falta } else { Hecho },
                if falta {
                    "PCI: indique el uso del DB SI 4 y la superficie construida (la del Catastro), que deciden memoria o proyecto.".into()
                } else {
                    format!("PCI · uso {} · {} m² construidos.", e.uso_pci.nombre(), corto(e.superficie))
                },
                Some(TABLA_SI4),
            ));
        }
        Disciplina::Rite => {
            let p = e.potencia();
            v.push(paso(
                "Disciplina y potencia",
                if p.is_zero() { Falta } else { Hecho },
                if p.is_zero() {
                    "RITE: indique la suma de potencias de los generadores de calor y de frío.".into()
                } else {
                    format!("RITE · {} kW (la mayor de calor o frío).", corto(p))
                },
                Some(RITE_15),
            ));
        }
    }

    // 2. Documento exigido
    let exigido = match e.disciplina {
        Disciplina::Pci => e.documento_pci().map(|(d, m)| (Some(d), m)),
        Disciplina::Rite => e.documento_exigido().map(|d| (d, Vec::new())),
    };
    let norma_doc = match (e.disciplina, e.comunidad) {
        (Disciplina::Pci, Comunidad::Madrid) => ORDEN_PCI,
        (Disciplina::Pci, _) => reglas.norma_pci,
        (Disciplina::Rite, _) => RITE_15,
    };
    v.push(match exigido {
        None => paso(
            "Documento exigido",
            Falta,
            format!("Faltan datos del paso 1 para decidirlo. Ahora: {}.", doc(e.documento)),
            Some(norma_doc),
        ),
        Some((None, _)) => paso(
            "Documento exigido",
            Hecho,
            "Por debajo de 5 kW no hace falta documento.".into(),
            Some(norma_doc),
        ),
        Some((Some(d), motivos)) => {
            let por = if motivos.is_empty() {
                if e.disciplina == Disciplina::Pci {
                    " No se alcanza ninguna condición de la tabla 1.1: basta memoria, firmada por el responsable técnico de la instaladora.".to_owned()
                } else {
                    String::new()
                }
            } else {
                format!(" Porque: {}.", motivos.join("; "))
            };
            if d == e.documento {
                paso("Documento exigido", Hecho, format!("{}.{por}", primera_mayuscula(doc(d))), Some(norma_doc))
            } else {
                paso(
                    "Documento exigido",
                    Revisar,
                    format!("Se exige {}, pero está elegido {}.{por}", doc(d), doc(e.documento)),
                    Some(norma_doc),
                )
            }
        }
    });
    if e.disciplina == Disciplina::Pci
        && e.comunidad != Comunidad::Madrid
        && let Some(p) = v.last_mut()
    {
        p.detalle.push_str(&format!(
            " Criterio del DB SI 4 (el de Madrid); confirme el propio de {}.",
            reglas.nombre
        ));
        if reglas.visado_obligatorio_pci {
            p.detalle.push_str(" Proyecto y memoria van visados.");
        }
    }

    // Inspección inicial fuera de Madrid
    if e.comunidad != Comunidad::Madrid {
        let (insp, texto) = match e.disciplina {
            Disciplina::Pci => (reglas.inspeccion_pci, "PCI"),
            Disciplina::Rite => (reglas.inspeccion_rite, "RITE"),
        };
        let (estado, detalle) = match insp {
            Inspeccion::Siempre => (
                Hecho,
                format!("Sí: certificado de inspección inicial de una OCA ({texto})."),
            ),
            Inspeccion::ConProyecto => (Hecho, format!("Con proyecto: inspección inicial de una OCA ({texto}).")),
            Inspeccion::Mas70kW => (
                Hecho,
                if e.potencia() > d(70) {
                    "Sí: más de 70 kW, inspección inicial de una OCA.".to_owned()
                } else {
                    "No: 70 kW o menos.".to_owned()
                },
            ),
            Inspeccion::GranPotencia => (
                Hecho,
                if gran_potencia(e) {
                    "Sí: más de 5.000 kW en calor o 1.000 kW en frío, inspección inicial de una OCA.".to_owned()
                } else {
                    "No: solo por encima de 5.000 kW en calor o 1.000 kW en frío (o 400 kW solares).".to_owned()
                },
            ),
            Inspeccion::No => (Hecho, "No consta inspección inicial en esta comunidad.".to_owned()),
            Inspeccion::AConfirmar => (Revisar, format!("Por confirmar: {}.", reglas.pendiente)),
        };
        v.push(paso("Inspección inicial", estado, detalle, None));
    }

    // 3. Inspección inicial (PCI, Madrid)
    if e.disciplina == Disciplina::Pci && e.comunidad == Comunidad::Madrid {
        v.push(paso(
            "Inspección inicial de la EICI",
            if !proyecto && !e.pci_inspeccionable && !e.inspeccion_memoria().is_empty() { Revisar } else { Hecho },
            if proyecto {
                "Sí: la EICI inspecciona todas las instalaciones con proyecto; el director de obra o la instaladora la acompañan (visita incluida en las horas).".into()
            } else if e.pci_inspeccionable {
                "Memoria inspeccionable: tarifa EICI de proyecto y visita de inspección.".into()
            } else if !e.inspeccion_memoria().is_empty() {
                format!("Debe ser memoria inspeccionable: {}. Márquela.", e.inspeccion_memoria().join("; "))
            } else {
                "No, salvo que la instalación aumente la superficie de sectorización o los recorridos de evacuación, sea un almacén, o proteja escaleras, campanas, cajas escénicas o el control de humos: entonces es memoria inspeccionable.".into()
            },
            Some(INSPECCION_PCI),
        ));
    }

    // 4. PEM
    v.push(if e.pem.is_zero() {
        paso(
            "PEM de la instalación",
            Falta,
            "Sin PEM: los honorarios quedan en el mínimo y la tasa en el primer tramo. Si la legalización va aparte, fuerce el PEM.".into(),
            None,
        )
    } else {
        paso(
            "PEM de la instalación",
            Hecho,
            format!("{} € (base de la tasa por tramos y de los honorarios por %).", eur(e.pem)),
            None,
        )
    });

    // 5. Horas
    let horas_viaje = c
        .bloques
        .iter()
        .filter(|bl| bl.titulo.to_lowercase().contains("desplaz"))
        .map(Bloque::importe)
        .sum::<Decimal>();
    if b.simple.activo {
        let s = &b.simple;
        let (detalle, norma) = match e.cobro {
            Cobro::Jornadas => (
                format!(
                    "{} jornadas de ingeniero × {} € = {} € (baremo sencillo).",
                    corto(c.horas / s.horas_jornada.max(Decimal::ONE)),
                    eur(s.coste_jornada),
                    eur(c.coste)
                ),
                "Baremo propio sencillo: jornadas fijas + por cada 100.000 € de PEM, al alza",
            ),
            Cobro::PorcentajePem => (
                format!("{} € de honorarios por % del PEM (baremo sencillo).", eur(c.coste)),
                "Baremo propio sencillo: % del PEM con mínimo",
            ),
        };
        v.push(paso(
            "Honorarios del ingeniero",
            if c.coste.is_zero() { Falta } else { Hecho },
            detalle,
            Some(norma),
        ));
    } else {
        v.push(paso(
            "Horas de oficina técnica y visitas",
            if c.horas.is_zero() { Falta } else { Hecho },
            format!(
                "{} h en total (redacción, cálculos, planos, anexos, tramitación, visitas y viajes) · coste {} €.",
                corto(c.horas),
                eur(c.coste)
            ),
            Some("Baremo propio: horas por tarea × coste de cada perfil"),
        ));
    }

    // 6. Desplazamientos
    let viajes = e.visitas_obra + e.segundas_visitas + u32::from(proyecto || e.pci_inspeccionable);
    v.push(paso(
        "Desplazamientos",
        Hecho,
        format!(
            "{} viaje(s) · {} km ida y vuelta · {} h por viaje{}.",
            viajes,
            if e.km.is_zero() { corto(b.viaje_km) } else { corto(e.km) },
            if e.horas_viaje.is_zero() {
                corto(b.viaje_horas)
            } else {
                corto(e.horas_viaje)
            },
            if horas_viaje.is_zero() {
                String::new()
            } else {
                format!(" · {} €", eur(horas_viaje))
            }
        ),
        None,
    ));

    // 7. Costes externos
    let externos: Vec<String> = c
        .lineas()
        .filter(|l| l.tipo == Tipo::Repercutido)
        .map(|l| format!("{}: {} €", l.resumen, eur(l.importe())))
        .collect();
    let mut detalle = if !e.repercutir {
        "No se repercuten: tasa, EICI y visado los paga la propiedad (no van en la partida).".to_owned()
    } else if externos.is_empty() && reglas.sin_tasa.is_some() {
        format!("Ninguno: {} no cobra tasa por registrar la instalación.", reglas.nombre)
    } else if externos.is_empty() {
        "Ninguno con el baremo actual: revise las tablas de tasas y EICI.".to_owned()
    } else {
        format!("{} · total {} €.", externos.join(" · "), eur(c.repercutidos))
    };
    if proyecto && !e.visar {
        detalle.push_str(" Sin visado: declaración responsable del técnico.");
    }
    if e.disciplina == Disciplina::Pci && e.comunidad == Comunidad::Madrid {
        detalle.push_str(" La EICI cobra su tarifa + IVA; la tasa se paga con el modelo 030 antes de presentar.");
    }
    v.push(paso(
        "Tasas, EICI y visado",
        if e.repercutir && externos.is_empty() && reglas.sin_tasa.is_none() {
            Revisar
        } else {
            Hecho
        },
        detalle,
        Some(if e.comunidad == Comunidad::Madrid && e.disciplina == Disciplina::Pci {
            TASA_PCI
        } else if let Some(fuente) = reglas.sin_tasa {
            fuente
        } else {
            "Tasas públicas de la comunidad del año (ficheros del programa, con su fuente)"
        }),
    ));

    // 8. Documentos a pedir (PCI, Madrid)
    if e.disciplina == Disciplina::Pci && e.comunidad == Comunidad::Madrid {
        v.push(paso(
            "Documentación del expediente",
            Hecho,
            format!(
                "Solicitud de conformidad · {} · certificado de dirección y terminación de obra · {}justificantes de la tasa (030) y de la EICI. De la propiedad: titular y representante, autorización, referencia catastral, planos DWG.",
                if proyecto { "proyecto firmado por técnico competente" } else { "memoria firmada por el responsable técnico de la instaladora" },
                if e.pci_bie { "acta de pruebas de presión · " } else { "" }
            ),
            Some(DOCUMENTOS_PCI),
        ));
    }

    // 9. Resultado
    v.push(paso(
        "Resultado",
        if c.avisos.is_empty() { Hecho } else { Revisar },
        format!(
            "Coste {} € · margen {} € · repercutidos {} € · total de la partida {} €.",
            eur(c.coste),
            eur(c.margen),
            eur(c.repercutidos),
            eur(c.total())
        ),
        None,
    ));
    for (i, p) in v.iter_mut().enumerate() {
        p.titulo = format!("{}. {}", i + 1, p.titulo);
    }
    v
}

fn primera_mayuscula(t: &str) -> String {
    let mut c = t.chars();
    c.next()
        .map(|p| p.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// Baremo de ejemplo sin redondeo a jornadas, para comprobar cada tarea.
    fn b() -> Baremo {
        Baremo {
            horas_jornada: Decimal::ZERO,
            horas_jornada_memoria: Decimal::ZERO,
            // Año sin tasas públicas incluidas: las pruebas usan las del baremo
            ..Baremo::ejemplo(2020)
        }
    }

    fn bloque<'a>(c: &'a Calculo, titulo: &str) -> Option<&'a Bloque> {
        c.bloques.iter().find(|b| b.titulo.starts_with(titulo))
    }

    fn horas(c: &Calculo, titulo: &str) -> Decimal {
        bloque(c, titulo).unwrap().lineas.iter().map(|l| l.cantidad).sum()
    }

    #[test]
    fn horas_por_tarea_a_coste_por_perfil() {
        // Memoria: 4 h + 0,4 h por 10.000 € → 150.000 € = 10 h.
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(150000));
        e.rol = Rol::Ingenieria;
        e.justificar_rite = false;
        e.circuitos_rsif = 0;
        e.visitas_obra = 0;
        let c = calcular(&b(), &e);
        let m = bloque(&c, "Elaboración").unwrap();
        assert_eq!(horas(&c, "Elaboración"), dec!(10));
        // Reparto de memorias: 10 % senior a 50 €/h, 50 % junior a 40…
        assert_eq!(m.lineas[0].cantidad, dec!(1));
        assert_eq!(m.lineas[0].precio, dec!(50));
        // Coste = Σ horas × coste; margen de encargo pequeño (25 %).
        assert_eq!(
            c.coste,
            dec!(1) * dec!(50) + dec!(5) * dec!(40) + dec!(1) * dec!(40) + dec!(3) * dec!(30)
        );
        assert_eq!(c.tamano, Some(Tamano::Pequeno));
        assert_eq!(c.margen, redondear(redondear(c.coste / CIEN, 3) * dec!(25), 2));
        // El baremo en % del PEM solo es referencia: 1,5 % de 50.000 + 0,75 % de 100.000.
        assert_eq!(c.referencia, dec!(1500));
    }

    #[test]
    fn horas_con_minimo() {
        let h = Horas {
            base: d(24),
            por_10k: Decimal::new(2, 1),
            por_vivienda: Decimal::ZERO,
            minimo: d(32),
        };
        assert_eq!(h.de(dec!(120000), Decimal::ZERO), dec!(32));
        assert_eq!(h.de(dec!(400000), Decimal::ZERO), dec!(32));
        assert_eq!(h.de(dec!(1000000), Decimal::ZERO), dec!(44));
        assert!(h.texto(Decimal::ZERO).contains("mínimo 32 h"));
    }

    #[test]
    fn revisiones_adicionales_por_horas_de_oficina_tecnica() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(200000));
        e.revisiones_arquitectura = 1;
        let c = calcular(&b(), &e);
        assert!(c.texto.contains("Incluye 1 revisión de los planos de arquitectura"));
        assert!(c.texto.contains("se valorarán aparte por horas de oficina técnica"));
        assert!(!c.texto.contains('%'));
        e.documento = Documento::Memoria;
        assert!(!calcular(&b(), &e).texto.contains("oficina técnica"));
    }

    #[test]
    fn memoria_pci_por_instalaciones_e_inspeccionable() {
        let mut bp = b();
        bp.horas_memoria_pci = Horas {
            base: d(1),
            por_10k: Decimal::ZERO,
            por_vivienda: Decimal::ZERO,
            minimo: Decimal::ZERO,
        };
        bp.horas_pci_instalacion = d(1);
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(20000));
        e.instalaciones_pci = 1;
        assert_eq!(horas(&calcular(&bp, &e), "Elaboración"), dec!(2));
        e.instalaciones_pci = 6;
        let c = calcular(&bp, &e);
        assert_eq!(horas(&c, "Elaboración"), dec!(7));
        // No inspeccionable: EICI de memoria (3.ª fila y siguientes: 300), sin OCA.
        assert!(bloque(&c, "Visitas de inspección").is_none());
        assert!(
            c.lineas()
                .any(|l| l.resumen.starts_with("EICI memoria PCI") && l.importe() == dec!(300))
        );
        // Inspeccionable: EICI de proyecto (última fila, S < 1.000: 450) y visita de la OCA.
        e.pci_inspeccionable = true;
        let c = calcular(&bp, &e);
        assert!(bloque(&c, "Visitas de inspección").is_some());
        assert!(
            c.lineas()
                .any(|l| l.resumen.contains("inspeccionable") && l.importe() == dec!(450))
        );
    }

    #[test]
    fn avisos_de_proyecto_pci_y_frigorifica() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(20000));
        assert!(e.avisos_documentacion().is_empty());
        e.pci_bie = true;
        assert!(e.avisos_documentacion()[0].contains("exige proyecto"));
        e.pci_bie = false;
        e.uso_pci = UsoPci::Comercial;
        e.superficie = dec!(800);
        assert!(e.avisos_documentacion()[0].contains("comercial de 800 m²"));
        e.superficie = dec!(300);
        assert!(e.avisos_documentacion().is_empty());
        e.documento = Documento::Proyecto;
        assert!(e.avisos_documentacion()[0].contains("basta memoria"));
        // Frigorífica
        let mut f = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(20000));
        f.registro_if = Some(RegistroIf::MemoriaA2l);
        f.if_kw_sistema = dec!(20);
        f.if_kw_total = dec!(60);
        assert!(f.avisos_documentacion().is_empty());
        f.if_kw_sistema = dec!(35);
        assert!(f.avisos_documentacion()[0].contains("nivel 2"));
        f.if_kw_sistema = dec!(20);
        f.registro_if = Some(RegistroIf::ProyectoConSala);
        assert!(f.avisos_documentacion()[0].contains("basta memoria"));
    }

    #[test]
    fn en_pci_no_sale_nada_de_rite_ni_frigorificas() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(20000));
        assert!(!e.justificar_rite);
        // Aunque queden datos térmicos de antes, en PCI no cuentan
        e.circuitos_rsif = 3;
        e.registro_if = Some(RegistroIf::ProyectoConSala);
        e.if_kw_sistema = dec!(50);
        e.if_primario = true;
        e.repercutir = true;
        let c = calcular(&b(), &e);
        for l in c.lineas() {
            let r = l.resumen.to_uppercase();
            assert!(
                !r.contains("RITE") && !r.contains("RSIF") && !r.contains("FRIGOR"),
                "{}",
                l.resumen
            );
        }
        assert!(e.avisos_documentacion().iter().all(|a| !a.contains("frigor")));
    }

    #[test]
    fn calculos_pci_segun_sistemas() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(85000));
        assert_eq!(horas(&calcular(&b(), &e), "Cálculos"), dec!(1));
        e.pci_bie = true;
        assert_eq!(horas(&calcular(&b(), &e), "Cálculos"), dec!(5));
        e.pci_deteccion = true;
        let c = calcular(&b(), &e);
        assert_eq!(horas(&c, "Cálculos"), dec!(8));
        assert!(bloque(&c, "Cálculos").unwrap().regla.contains("baterías"));
    }

    #[test]
    fn anexos_iguales_en_rite_y_pci() {
        let mut bp = b();
        bp.horas_anexos = Horas {
            base: d(8),
            por_10k: Decimal::ZERO,
            por_vivienda: Decimal::ZERO,
            minimo: Decimal::ZERO,
        };
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(85000));
        assert_eq!(horas(&calcular(&bp, &e), "Anexos"), dec!(8));
        e.disciplina = Disciplina::Rite;
        e.ajeno = true;
        assert_eq!(horas(&calcular(&bp, &e), "Anexos"), dec!(8));
        // Las memorias no llevan el bloque.
        e.documento = Documento::Memoria;
        assert!(bloque(&calcular(&bp, &e), "Anexos").is_none());
    }

    #[test]
    fn redaccion_pci_propia() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(200000));
        // Sin horas de PCI se usan las de RITE: 12 + 1,5 × 20.
        assert_eq!(horas(&calcular(&b(), &e), "Redacción"), dec!(42));
        let mut bp = b();
        bp.horas_redaccion_pci = Horas {
            base: d(10),
            por_10k: Decimal::ZERO,
            por_vivienda: Decimal::ZERO,
            minimo: d(20),
        };
        assert_eq!(horas(&calcular(&bp, &e), "Redacción"), dec!(20));
        e.disciplina = Disciplina::Rite;
        assert_eq!(horas(&calcular(&bp, &e), "Redacción"), dec!(42));
    }

    #[test]
    fn horas_en_jornadas_completas() {
        // Memoria de 7.000 €: 4,28 h + 2,07 + 1,5 + visita 2 + viaje 1 = 10,85 → 16 h.
        let e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(7000));
        let c = calcular(&Baremo::ejemplo(2026), &e);
        assert_eq!(c.horas, dec!(16));
        let a = bloque(&c, "Ajuste a jornada completa").unwrap();
        assert!(a.regla.contains("2 jornadas de 8 h"));
        // La memoria muestra sus horas reales: 4 h + 0,4 × 0,7.
        assert_eq!(horas(&c, "Elaboración"), dec!(4.28));
        // Sin jornada no se redondea.
        assert!(calcular(&b(), &e).horas < dec!(11));
        // Jornada propia de las memorias: sin redondeo en la memoria y con
        // él en el proyecto.
        let mut bm = Baremo::ejemplo(2026);
        bm.horas_jornada_memoria = Decimal::ZERO;
        assert!(calcular(&bm, &e).horas < dec!(11));
        let p = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(7000));
        assert!(bloque(&calcular(&bm, &p), "Ajuste a jornada completa").is_some());
    }

    #[test]
    fn importar_sustituye_el_mismo_anio() {
        let mut bs = Baremos {
            versiones: vec![Baremo::ejemplo(2025), Baremo::ejemplo(2026)],
        };
        let mut nuevo = Baremo::ejemplo(2026);
        nuevo.aparcamiento = Decimal::ZERO;
        let anios = bs.importar(Baremos {
            versiones: vec![nuevo, Baremo::ejemplo(2027)],
        });
        assert_eq!(anios, vec![2026, 2027]);
        assert_eq!(bs.versiones.len(), 3);
        assert!(bs.vigente(2026).unwrap().aparcamiento.is_zero());
        assert!(!bs.vigente(2025).unwrap().aparcamiento.is_zero());
    }

    #[test]
    fn visita_de_memoria() {
        let mut bm = b();
        bm.horas_visita_memoria = dec!(1.25);
        let e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(30000));
        assert_eq!(horas(&calcular(&bm, &e), "Visitas a obra"), dec!(1.25));
        // En proyectos manda la visita general (2 visitas × 2 h).
        let p = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(80000));
        assert_eq!(horas(&calcular(&bm, &p), "Visitas a obra"), dec!(4));
        // Sin valor propio, la memoria usa la general.
        assert_eq!(horas(&calcular(&b(), &e), "Visitas a obra"), dec!(2));
    }

    #[test]
    fn proyecto_tramitacion_redaccion_y_ajeno() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(200000));
        e.potencia_calor_kw = dec!(250);
        let c = calcular(&b(), &e);
        assert_eq!(horas(&c, "Tramitación"), dec!(28)); // 8 + 1 × 20
        assert_eq!(horas(&c, "Redacción del proyecto de legalización"), dec!(42)); // 12 + 1,5 × 20
        assert_eq!(horas(&c, "Planos as-built"), dec!(11)); // 6 + 0,25 × 20
        // 2 revisiones × 6 planos estimados (11 h / 2 h) × 1,5 h = 18 h.
        let mut r = e.clone();
        r.revisiones_arquitectura = 2;
        assert_eq!(horas(&calcular(&b(), &r), "Planos as-built"), dec!(29));
        // Con 10 planos indicados: 2 × 10 × 1,5 = 30 h.
        r.planos = 10;
        let c = calcular(&b(), &r);
        assert_eq!(horas(&c, "Planos as-built"), dec!(41));
        assert!(!bloque(&c, "Planos as-built").unwrap().regla.contains("estimados"));
        assert_eq!(horas(&c, "Cálculos"), dec!(8)); // 4 + 0,2 × 20
        assert!(bloque(&c, "Justificación RITE").is_none());
        e.ajeno = true;
        e.justificar_rite = e.justificar_rite_por_defecto();
        let c = calcular(&b(), &e);
        assert!(bloque(&c, "Redacción").is_none());
        assert!(bloque(&c, "Cálculos").is_none());
        assert!(bloque(&c, "Planos as-built").is_some());
        assert_eq!(horas(&c, "Tramitación"), dec!(33.6)); // 28 + 20 %
        assert_eq!(horas(&c, "Justificación RITE"), dec!(4)); // 2 + 0,1 × 20
    }

    #[test]
    fn viviendas_suman_horas_por_vivienda() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(50000));
        e.viviendas = 10;
        let terciario = horas(&calcular(&b(), &e), "Elaboración");
        e.uso = Uso::Viviendas;
        let c = calcular(&b(), &e);
        assert_eq!(horas(&c, "Elaboración"), terciario + dec!(10));
        // Repercutidos por vivienda: tasa 3 + EICI 60, sin margen.
        assert_eq!(c.repercutidos, dec!(10) * dec!(63));
    }

    #[test]
    fn rol_instalador_va_a_coste() {
        let e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(50000));
        assert_eq!(e.rol, Rol::Instalador);
        let c = calcular(&b(), &e);
        assert_eq!(c.tamano, None);
        assert_eq!(c.margen, Decimal::ZERO);
        assert!(!c.lineas().any(|l| l.tipo == Tipo::Margen));
        assert_eq!(c.honorarios(), c.coste);
    }

    #[test]
    fn margen_segun_tamano_del_encargo() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(400000));
        e.rol = Rol::Ingenieria;
        e.potencia_calor_kw = dec!(300);
        let c = calcular(&b(), &e);
        assert!(c.horas >= dec!(80));
        assert_eq!(c.tamano, Some(Tamano::Grande));
        assert_eq!(c.pct_margen, dec!(35));
        e.tamano = Some(Tamano::Mediano);
        assert_eq!(calcular(&b(), &e).pct_margen, dec!(30));
        // Sin márgenes por tamaño se usa el general.
        let mut b0 = b();
        b0.margen_grande = Decimal::ZERO;
        e.tamano = None;
        assert_eq!(calcular(&b0, &e).pct_margen, dec!(25));
    }

    #[test]
    fn memoria_rite_lleva_justificacion_rite_y_rsif() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(10000));
        // Sin circuitos: no se supera la carga mínima y no hay RSIF.
        assert!(e.justificar_rite && e.circuitos_rsif == 0);
        let c = calcular(&b(), &e);
        assert_eq!(horas(&c, "Justificación RITE"), dec!(2.1));
        assert!(bloque(&c, "Justificación RSIF").is_none());
        // 3 circuitos distintos: 1 + 3 × 1 = 4 h.
        e.circuitos_rsif = 3;
        assert_eq!(horas(&calcular(&b(), &e), "Justificación RSIF"), dec!(4));
        let pci = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(7000));
        assert!(!pci.justificar_rite);
        let mut p = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(7000));
        assert!(!p.justificar_rite_por_defecto());
        p.ajeno = true;
        assert!(p.justificar_rite_por_defecto());
    }

    #[test]
    fn rsif_horas_fijas_hasta_tres_circuitos() {
        let mut bp = b();
        bp.rsif_horas_base = d(2);
        bp.rsif_circuitos_base = d(3);
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(50000));
        for n in 1..=3 {
            e.circuitos_rsif = n;
            assert_eq!(horas(&calcular(&bp, &e), "Justificación RSIF"), dec!(2));
        }
        // 5 circuitos distintos: 2 + 2 × 1.
        e.circuitos_rsif = 5;
        assert_eq!(horas(&calcular(&bp, &e), "Justificación RSIF"), dec!(4));
        // 40 circuitos de 2 modelos: 2 + 37 repetidos × 0,25.
        e.circuitos_rsif = 40;
        e.modelos_rsif = 2;
        assert_eq!(
            redondear(horas(&calcular(&bp, &e), "Justificación RSIF"), 2),
            dec!(11.25)
        );
    }

    #[test]
    fn rsif_por_modelo_y_repetido_con_registro() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(50000));
        e.circuitos_rsif = 40;
        e.modelos_rsif = 2;
        e.registro_if = Some(RegistroIf::MemoriaA2l);
        let c = calcular(&b(), &e);
        assert_eq!(horas(&c, "Justificación RSIF"), dec!(1) + dec!(2) + dec!(9.5));
        assert!(
            c.lineas()
                .any(|l| l.tipo == Tipo::Repercutido && l.importe() == dec!(120))
        );
        assert!(
            c.lineas()
                .any(|l| l.tipo == Tipo::Repercutido && l.importe() == dec!(35))
        );
        // Circuito primario: adicional de la EICI de frigoríficas.
        e.if_primario = true;
        assert_eq!(calcular(&b(), &e).repercutidos, c.repercutidos + dec!(150));
    }

    #[test]
    fn visitas_y_desplazamientos() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(50000));
        e.potencia_calor_kw = dec!(120);
        e.segundas_visitas = 1;
        let c = calcular(&b(), &e);
        // 2 visitas a obra × 2 h × 40; 2 de la OCA × 2 h × 40.
        assert_eq!(bloque(&c, "Visitas a obra").unwrap().importe(), dec!(160));
        assert_eq!(bloque(&c, "Visitas de inspección").unwrap().importe(), dec!(160));
        // 4 viajes: 4 h × 40 + 160 km × 0,25 + 4 × 10; sin dietas.
        assert_eq!(
            bloque(&c, "Desplazamientos").unwrap().importe(),
            dec!(160) + dec!(40) + dec!(40)
        );
        e.km = dec!(250);
        e.horas_viaje = dec!(3);
        let c = calcular(&b(), &e);
        let desp = bloque(&c, "Desplazamientos").unwrap();
        assert_eq!(
            desp.importe(),
            dec!(12) * dec!(40) + dec!(1000) * dec!(0.25) + dec!(40) + dec!(120)
        );
        // La EICI de segunda visita se repercute sin margen.
        let rep = bloque(&c, "Tasas").unwrap();
        assert!(
            rep.lineas
                .iter()
                .any(|l| l.resumen.contains("segunda visita") && l.importe() == dec!(300))
        );
        let base: Decimal = c
            .lineas()
            .filter(|l| matches!(l.tipo, Tipo::ManoObra | Tipo::Indirecto))
            .map(Linea::importe)
            .sum();
        assert_eq!(c.coste, base);
    }

    #[test]
    fn documentacion_segun_potencia_rite_art_15() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(300000));
        assert_eq!(e.documento_exigido(), None);
        e.uso = Uso::Viviendas;
        e.viviendas = 40;
        e.potencia_calor_kw = dec!(160);
        e.potencia_frio_kw = dec!(180);
        assert_eq!(e.potencia(), dec!(180));
        assert_eq!(e.documento_exigido(), Some(Some(Documento::Proyecto)));
        assert!(
            calcular(&b(), &e)
                .avisos
                .iter()
                .any(|a| a.contains("hace falta proyecto"))
        );
        e.documento = Documento::Proyecto;
        let c = calcular(&b(), &e);
        assert!(c.avisos.is_empty());
        assert!(c.lineas().any(|l| l.resumen.contains("edificio de 40 viviendas")));
        e.sala_maquinas = true;
        assert!(calcular(&b(), &e).lineas().any(|l| l.resumen.contains("(180 kW)")));
        e.potencia_calor_kw = dec!(12);
        e.potencia_frio_kw = dec!(9);
        assert_eq!(e.documento_exigido(), Some(Some(Documento::Memoria)));
        e.potencia_calor_kw = dec!(4);
        e.potencia_frio_kw = dec!(3.5);
        assert_eq!(e.documento_exigido(), Some(None));
    }

    #[test]
    fn repercutidos_de_proyecto() {
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(200000));
        e.potencia_calor_kw = dec!(250);
        let c = calcular(&b(), &e);
        // Tasa 50 + EICI 800 + visado (200 + 100) × 2.
        assert_eq!(c.repercutidos, dec!(50) + dec!(800) + dec!(600));
        e.potencia_calor_kw = dec!(1250); // 800 + 10 × ceil(250/100)
        let c = calcular(&b(), &e);
        assert!(
            c.lineas()
                .any(|l| l.resumen.starts_with("EICI proyecto") && l.importe() == dec!(830))
        );
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(150000));
        e.instalaciones_pci = 5;
        e.superficie = dec!(2000);
        e.presion_diferencial = true;
        assert_eq!(
            calcular(&b(), &e).repercutidos,
            dec!(300) + dec!(550) + dec!(150) + dec!(500)
        );
        // Memoria: sin visado ni OCA.
        let e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(30000));
        let c = calcular(&b(), &e);
        assert!(bloque(&c, "Visitas de inspección").is_none());
        assert!(!c.lineas().any(|l| l.resumen.contains("visado")));
        assert!(c.texto.contains("comprobación en obra"));
    }

    #[test]
    fn aplicar_crea_una_partida_con_todo_el_descompuesto() {
        let mut p = ppto_core::ejemplos::suelo_radiante();
        let pem_antes = p.pem().unwrap();
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, pem_antes);
        e.potencia_calor_kw = dec!(80);
        e.rol = Rol::Ingenieria; // con línea porcentual de margen
        e.segundas_visitas = 1;
        let c = calcular(&Baremo::ejemplo(2026), &e);
        assert_eq!(c.horas % dec!(8), Decimal::ZERO);
        aplicar(&mut p, Disciplina::Rite, &c).unwrap();
        // El presupuesto valora la partida igual que el cálculo (también el %).
        assert_eq!(p.pem().unwrap(), pem_antes + c.total());
        aplicar(&mut p, Disciplina::Rite, &c).unwrap();
        assert_eq!(p.pem().unwrap(), pem_antes + c.total());
        assert_eq!(p.concepto(CAPITULO).unwrap().descomposicion.len(), 1);
        let suma: Decimal = capitulos(&p).unwrap().iter().map(|x| x.2).sum();
        assert_eq!(suma, pem_antes);
        let partida = p.concepto("LEG-RITE").unwrap();
        assert_eq!(partida.descomposicion.len(), c.lineas().count());
        assert_eq!(p.concepto("LEG-RITE%CI").unwrap().naturaleza, Naturaleza::Porcentaje);
        assert!(partida.texto.as_deref().unwrap().contains("as-built"));
        let h = &partida.descomposicion[0].hijo;
        assert_eq!(p.concepto(h).unwrap().naturaleza, Naturaleza::ManoObra);
    }

    #[test]
    fn baremo_por_anio() {
        let mut bs = Baremos::default();
        bs.del_anio(2026).coste_senior = dec!(48.67);
        assert_eq!(bs.vigente(2027).unwrap().anio, 2026);
        let b27 = bs.del_anio(2027);
        assert_eq!(b27.coste_senior, dec!(48.67)); // copia del anterior
        b27.coste_senior = dec!(50.62);
        assert_eq!(bs.vigente(2027).unwrap().coste_senior, dec!(50.62));
        assert_eq!(bs.vigente(2026).unwrap().coste_senior, dec!(48.67));
        let json = serde_json::to_string(&bs).unwrap();
        let de: Baremos = serde_json::from_str(&json).unwrap();
        assert_eq!(de, bs);
        let parcial: Baremos = serde_json::from_str(
            r#"{"versiones":[{"anio":2026,"km":"0.26","visita_oca":"200","horas_memoria":{"base":"5"}}]}"#,
        )
        .unwrap();
        assert_eq!(parcial.versiones[0].km, dec!(0.26));
        assert_eq!(parcial.versiones[0].horas_memoria.base, dec!(5));
        assert!(parcial.versiones[0].visado_direccion_obra);
        assert_eq!(parcial.versiones[0].reparto_tramitacion.tecnico, dec!(30));
    }

    #[test]
    fn paso_a_paso_pci_docente_exige_proyecto_e_inspeccion() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(60000));
        e.uso_pci = UsoPci::Docente;
        e.superficie = dec!(5000);
        // 5.000 m² docente: alarma, BIE y detección en riesgo alto, hidrante
        let cond = e.condiciones_pci();
        assert_eq!(cond.len(), 3, "{cond:?}");
        assert!(
            cond.iter().all(|c| !c.contains("todo el edificio")),
            "> 5.000, no 5.000"
        );
        let p = pasos(&b(), &e);
        let doc = p.iter().find(|x| x.titulo.contains("Documento")).unwrap();
        assert_eq!(doc.estado, EstadoPaso::Revisar);
        assert!(doc.detalle.contains("Se exige proyecto") && doc.norma.as_ref().unwrap().contains("12/03/2014"));
        e.documento = Documento::Proyecto;
        let p = pasos(&b(), &e);
        assert!(
            p.iter()
                .all(|x| x.estado != EstadoPaso::Revisar || x.titulo.contains("Resultado")),
            "{p:?}"
        );
        let insp = p.iter().find(|x| x.titulo.contains("Inspección")).unwrap();
        assert!(insp.detalle.starts_with("Sí"));
        // Numerados del 1 al último, el último el resultado
        assert!(p[0].titulo.starts_with("1. "));
        assert!(p.last().unwrap().titulo.ends_with("Resultado"));
        // Nada térmico en PCI
        assert!(
            p.iter()
                .all(|x| !x.detalle.contains("RITE") && !x.detalle.contains("RSIF"))
        );
    }

    #[test]
    fn una_sola_bie_de_25_admite_memoria_y_el_visado_es_opcional() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(8000));
        e.uso_pci = UsoPci::Docente;
        e.superficie = dec!(800);
        e.pci_bie = true;
        assert_eq!(e.documento_pci().unwrap().0, Documento::Proyecto);
        e.pci_bie_unica_25 = true;
        assert_eq!(e.documento_pci(), Some((Documento::Memoria, vec![])));
        // Proyecto sin visado: sin derechos de visado
        let mut p = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(85000));
        p.repercutir = true;
        let con = calcular(&b(), &p);
        p.visar = false;
        let sin = calcular(&b(), &p);
        assert!(con.lineas().any(|l| l.resumen.contains("visado")));
        assert!(sin.lineas().all(|l| !l.resumen.contains("visado")));
        assert!(
            pasos(&b(), &p)
                .iter()
                .any(|x| x.detalle.contains("declaración responsable"))
        );
    }

    #[test]
    fn deteccion_voluntaria_admite_memoria_y_presion_diferencial_la_hace_inspeccionable() {
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Memoria, dec!(8000));
        e.uso_pci = UsoPci::Administrativo;
        e.superficie = dec!(400);
        e.pci_deteccion = true;
        assert_eq!(
            e.documento_pci().unwrap().0,
            Documento::Memoria,
            "decide el uso, no lo instalado"
        );
        e.presion_diferencial = true;
        assert!(!e.inspeccion_memoria().is_empty());
        let p = pasos(&b(), &e);
        let i = p.iter().find(|x| x.titulo.contains("Inspección")).unwrap();
        assert_eq!(i.estado, EstadoPaso::Revisar);
        e.pci_inspeccionable = true;
        let p = pasos(&b(), &e);
        assert_eq!(
            p.iter().find(|x| x.titulo.contains("Inspección")).unwrap().estado,
            EstadoPaso::Hecho
        );
    }

    #[test]
    fn tasas_publicas_por_comunidad_y_sin_eici_fuera_de_madrid() {
        let b26 = Baremo { anio: 2026, ..b() };
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(60000));
        e.repercutir = true;
        e.visar = false;
        // Madrid 2026: tasa pública 238,23 y EICI del baremo
        let c = calcular(&b26, &e);
        let tasa = c
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro PCI"))
            .unwrap();
        assert_eq!(tasa.importe(), dec!(238.23));
        assert!(tasa.resumen.contains("Comunidad de Madrid 2026"));
        assert!(c.lineas().any(|l| l.resumen.starts_with("EICI")));
        // Andalucía: su tasa, sin EICI, y el aviso de la tarifa 7.2
        e.comunidad = Comunidad::Andalucia;
        let c = calcular(&b26, &e);
        assert_eq!(
            c.lineas()
                .find(|l| l.resumen.starts_with("Tasa de registro PCI"))
                .unwrap()
                .importe(),
            dec!(19.26)
        );
        assert!(c.lineas().all(|l| !l.resumen.starts_with("EICI")));
        assert!(c.avisos.iter().any(|a| a.contains("7.2")));
        // Aragón: sin tasas en el programa (aviso), visado obligatorio, OCA en RITE > 70 kW
        e.comunidad = Comunidad::Aragon;
        let c = calcular(&b26, &e);
        assert!(c.lineas().all(|l| !l.resumen.starts_with("Tasa de registro")));
        assert!(c.avisos.iter().any(|a| a.contains("Faltan las tasas de Aragón")));
        assert!(
            c.lineas().any(|l| l.resumen.contains("visado")),
            "visado obligatorio en Aragón"
        );
        let mut r = Expediente::nuevo(Disciplina::Rite, Documento::Proyecto, dec!(90000));
        r.comunidad = Comunidad::Aragon;
        r.potencia_calor_kw = dec!(150);
        r.repercutir = true;
        assert!(calcular(&b26, &r).avisos.iter().any(|a| a.contains("OCA")));
    }

    #[test]
    fn baremo_sencillo_por_jornadas_o_por_pem() {
        let mut b = Baremo::ejemplo(2020);
        b.simple.activo = true;
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(150000));
        e.repercutir = false;
        // Memoria RITE: 1 + 1 × 1,5 = 2,5 → 3 jornadas × 400 €
        let c = calcular(&b, &e);
        let h = &c.bloques[0];
        assert!(h.titulo.starts_with("Honorarios del ingeniero"), "{:?}", c.bloques);
        assert_eq!(h.importe(), dec!(1200));
        assert_eq!(c.horas, dec!(24));
        assert!(!c.lineas().any(|l| l.unidad == "h"), "sin horas del baremo detallado");
        // % del PEM: 4 % de 150.000 = 6.000; con mínimo de 500 si el PEM es pequeño
        e.cobro = Cobro::PorcentajePem;
        assert_eq!(calcular(&b, &e).bloques[0].importe(), dec!(6000));
        e.pem = dec!(5000);
        assert_eq!(calcular(&b, &e).bloques[0].importe(), dec!(500));
        // Ingeniería: el % del PEM no lleva margen encima; las jornadas sí
        e.rol = Rol::Ingenieria;
        assert!(calcular(&b, &e).margen.is_zero());
        e.cobro = Cobro::Jornadas;
        assert!(calcular(&b, &e).margen > Decimal::ZERO);
        // Desactivado: manda el detallado
        b.simple.activo = false;
        assert!(calcular(&b, &e).lineas().any(|l| l.unidad == "h"));
    }

    #[test]
    fn eici_oca_global_y_tasa_frigorifica_de_madrid_2026() {
        let b = Baremo {
            anio: 2026,
            ..Baremo::default()
        };
        let mut e = Expediente::nuevo(Disciplina::Rite, Documento::Memoria, dec!(30000));
        e.uso = Uso::Terciario;
        e.potencia_frio_kw = dec!(25);
        e.primario_frio = true;
        e.repercutir = true;
        let c = calcular(&b, &e);
        let eici = c
            .lineas()
            .find(|l| l.resumen.starts_with("EICI memoria técnica"))
            .unwrap();
        assert_eq!(eici.importe(), dec!(128.29), "{}", eici.resumen);
        e.primario_frio = false;
        let c = calcular(&b, &e);
        let eici = c
            .lineas()
            .find(|l| l.resumen.starts_with("EICI memoria técnica"))
            .unwrap();
        assert_eq!(eici.importe(), dec!(66.43));
        assert_eq!(
            comunidades::con_publicas(&b, Comunidad::Madrid, Disciplina::Rite, None).tasa_if,
            dec!(36.64)
        );
    }

    #[test]
    fn eici_pci_oca_global_madrid_2026() {
        let b = comunidades::con_publicas(
            &Baremo {
                anio: 2026,
                ..Baremo::default()
            },
            Comunidad::Madrid,
            Disciplina::Pci,
            None,
        );
        assert_eq!(b.eici_pci_memoria[0], dec!(218.41));
        let mut e = Expediente::nuevo(Disciplina::Pci, Documento::Proyecto, dec!(60000));
        e.superficie = dec!(5000);
        e.instalaciones_pci = 2;
        // 5.000 ≤ S < 10.000 m², dos instalaciones
        assert_eq!(eici_pci_proyecto(&b, &e), Some(dec!(565.36)));
        assert_eq!(b.eici_segunda_visita, dec!(303.70));
    }
}
