// SPDX-License-Identifier: GPL-3.0-or-later
//! Ventana «Legalización»: una partida por disciplina en el capítulo `LEG`
//! con todos los costes en el descompuesto (horas por perfil, visitas de la
//! OCA, desplazamientos, costes indirectos y beneficio, y tasas, EICI y
//! visados repercutidos).
//!
//! El baremo (honorarios y tablas por año) está en `legalizacion.json`, en la
//! carpeta de configuración, fuera del repositorio.

use super::Aplicacion;
use eframe::egui::{self, Color32, RichText};
use ppto_core::Decimal;
use ppto_core::formato::{eur, leer, num};
use ppto_legalizacion::{
    Baremo, Baremos, Calculo, Cobro, Comunidad, Disciplina, Documento, EstadoPaso, Expediente, Lectura, Refrigerante,
    RegistroIf, Rol, Semaforo, Tamano, Tipo, TipoEdificio, Tramo, Uso, UsoPci, aplicar, calcular, capitulos, pasos,
};
use std::path::PathBuf;

/// Costes, horas, margen y referencias editables en la ventana (los repartos
/// por perfil y las tablas oficiales, en el JSON).
const CAMPOS: [(&str, &str); 80] = [
    ("Costes horarios (€/h)", "Ingeniero senior"),
    ("Costes horarios (€/h)", "Ingeniero junior"),
    ("Costes horarios (€/h)", "Técnico"),
    ("Costes horarios (€/h)", "Documentación"),
    ("Margen (%)", "Encargo pequeño"),
    ("Margen (%)", "Encargo mediano"),
    ("Margen (%)", "Encargo grande"),
    ("Margen (%)", "Mediano desde (h)"),
    ("Margen (%)", "Grande desde (h)"),
    ("Horas por tarea", "Memoria: fijas"),
    ("Horas por tarea", "Memoria: por 10.000 € PEM"),
    ("Horas por tarea", "Memoria: por vivienda"),
    ("Horas por tarea", "Memoria PCI: fijas"),
    ("Horas por tarea", "PCI: horas por instalación"),
    ("Horas por tarea", "Tramitación proyecto: fijas"),
    ("Horas por tarea", "Tramitación proyecto: por 10.000 €"),
    ("Horas por tarea", "Tramitación proyecto: por vivienda"),
    ("Horas por tarea", "Redacción RITE: fijas"),
    ("Horas por tarea", "Redacción RITE: por 10.000 €"),
    ("Horas por tarea", "Redacción RITE: por vivienda"),
    ("Horas por tarea", "Redacción RITE: mínimo"),
    ("Horas por tarea", "Redacción PCI: fijas"),
    ("Horas por tarea", "Redacción PCI: por 10.000 €"),
    ("Horas por tarea", "Redacción PCI: mínimo"),
    ("Horas por tarea", "Anexos (certificados, fichas, manuales): fijas"),
    ("Horas por tarea", "Anexos: por 10.000 €"),
    ("Horas por tarea", "Planos as-built: fijas"),
    ("Horas por tarea", "Planos as-built: por 10.000 €"),
    ("Horas por tarea", "Planos as-built: por vivienda"),
    ("Horas por tarea", "Planos: h por plano y revisión de arquitectura"),
    ("Horas por tarea", "Planos: h por plano (para estimar nº)"),
    ("Horas por tarea", "Cálculos RITE: fijas"),
    ("Horas por tarea", "Cálculos RITE: por 10.000 €"),
    ("Horas por tarea", "Cálculos PCI: fijas"),
    ("Horas por tarea", "Cálculos PCI: hidráulico BIE"),
    ("Horas por tarea", "Cálculos PCI: cobertura y baterías"),
    ("Horas por tarea", "Justificación RITE: fijas"),
    ("Horas por tarea", "Justificación RITE: por 10.000 €"),
    ("Horas por tarea", "RSIF: fijas"),
    ("Horas por tarea", "RSIF: circuitos incluidos en las fijas"),
    ("Horas por tarea", "RSIF: por modelo"),
    ("Horas por tarea", "RSIF: por circuito repetido"),
    ("Horas por tarea", "Visita a obra"),
    ("Horas por tarea", "Visita a obra en memorias (0 = como proyectos)"),
    ("Horas por tarea", "Visita de la OCA"),
    ("Horas por tarea", "Proyecto ajeno: + % horas"),
    ("Horas por tarea", "Horas por jornada en proyectos (0 = sin redondeo)"),
    ("Horas por tarea", "Horas por jornada en memorias (0 = sin redondeo)"),
    ("Desplazamientos", "Viaje habitual: km ida y vuelta"),
    ("Desplazamientos", "Viaje habitual: horas"),
    ("Desplazamientos", "€/km"),
    ("Desplazamientos", "Aparcamiento (€/viaje)"),
    ("Desplazamientos", "Dieta (€/viaje)"),
    ("Desplazamientos", "Dietas a partir de (km)"),
    ("Repercutidos (€)", "EICI 2ª visita"),
    ("Repercutidos (€)", "Tasa registro frigorífica"),
    ("Repercutidos (€)", "EICI frigoríficas: circuito primario"),
    ("Referencia de mercado (€)", "Mínimo proyecto"),
    ("Referencia de mercado (€)", "Mínimo memoria"),
    ("Referencia de mercado (€)", "Mínimo por vivienda"),
    ("Referencia de mercado (€)", "Mínimo redacción"),
    ("Referencia de mercado (€)", "Justificación RITE (% PEM)"),
    ("Referencia de mercado (€)", "Justificación RITE mínimo"),
    ("Referencia de mercado (€)", "RSIF por modelo"),
    ("Referencia de mercado (€)", "RSIF por repetido"),
    ("Referencia de mercado (€)", "RSIF mínimo"),
    ("Baremo sencillo", "Coste de la jornada del ingeniero (€)"),
    ("Baremo sencillo", "Horas de la jornada"),
    ("Baremo sencillo", "Memoria RITE: jornadas fijas"),
    ("Baremo sencillo", "Memoria RITE: jornadas por 100.000 € de PEM"),
    ("Baremo sencillo", "Memoria PCI: jornadas fijas"),
    ("Baremo sencillo", "Memoria PCI: jornadas por 100.000 € de PEM"),
    ("Baremo sencillo", "Proyecto RITE: jornadas fijas"),
    ("Baremo sencillo", "Proyecto RITE: jornadas por 100.000 € de PEM"),
    ("Baremo sencillo", "Proyecto PCI: jornadas fijas"),
    ("Baremo sencillo", "Proyecto PCI: jornadas por 100.000 € de PEM"),
    ("Baremo sencillo", "Memoria: % del PEM"),
    ("Baremo sencillo", "Memoria: mínimo (€)"),
    ("Baremo sencillo", "Proyecto: % del PEM"),
    ("Baremo sencillo", "Proyecto: mínimo (€)"),
];

fn campo(b: &mut Baremo, i: usize) -> &mut Decimal {
    match i {
        0 => &mut b.coste_senior,
        1 => &mut b.coste_junior,
        2 => &mut b.coste_tecnico,
        3 => &mut b.coste_documentacion,
        4 => &mut b.margen,
        5 => &mut b.margen_mediano,
        6 => &mut b.margen_grande,
        7 => &mut b.horas_mediano,
        8 => &mut b.horas_grande,
        9 => &mut b.horas_memoria.base,
        10 => &mut b.horas_memoria.por_10k,
        11 => &mut b.horas_memoria.por_vivienda,
        12 => &mut b.horas_memoria_pci.base,
        13 => &mut b.horas_pci_instalacion,
        14 => &mut b.horas_tramitacion.base,
        15 => &mut b.horas_tramitacion.por_10k,
        16 => &mut b.horas_tramitacion.por_vivienda,
        17 => &mut b.horas_redaccion.base,
        18 => &mut b.horas_redaccion.por_10k,
        19 => &mut b.horas_redaccion.por_vivienda,
        20 => &mut b.horas_redaccion.minimo,
        21 => &mut b.horas_redaccion_pci.base,
        22 => &mut b.horas_redaccion_pci.por_10k,
        23 => &mut b.horas_redaccion_pci.minimo,
        24 => &mut b.horas_anexos.base,
        25 => &mut b.horas_anexos.por_10k,
        26 => &mut b.horas_planos.base,
        27 => &mut b.horas_planos.por_10k,
        28 => &mut b.horas_planos.por_vivienda,
        29 => &mut b.horas_revision_plano,
        30 => &mut b.horas_por_plano,
        31 => &mut b.horas_calculos.base,
        32 => &mut b.horas_calculos.por_10k,
        33 => &mut b.horas_calc_pci_base,
        34 => &mut b.horas_calc_bie,
        35 => &mut b.horas_calc_deteccion,
        36 => &mut b.horas_justif_rite.base,
        37 => &mut b.horas_justif_rite.por_10k,
        38 => &mut b.rsif_horas_base,
        39 => &mut b.rsif_circuitos_base,
        40 => &mut b.rsif_horas_modelo,
        41 => &mut b.rsif_horas_repetido,
        42 => &mut b.horas_visita_obra,
        43 => &mut b.horas_visita_memoria,
        44 => &mut b.oca_horas,
        45 => &mut b.recargo_ajeno,
        46 => &mut b.horas_jornada,
        47 => &mut b.horas_jornada_memoria,
        48 => &mut b.viaje_km,
        49 => &mut b.viaje_horas,
        50 => &mut b.km,
        51 => &mut b.aparcamiento,
        52 => &mut b.dieta,
        53 => &mut b.km_umbral,
        54 => &mut b.eici_segunda_visita,
        55 => &mut b.tasa_if,
        56 => &mut b.eici_if_primario,
        57 => &mut b.tramitacion_minimo,
        58 => &mut b.tramitacion_minimo_memoria,
        59 => &mut b.minimo_vivienda,
        60 => &mut b.redaccion_minimo,
        61 => &mut b.justif_rite_pct,
        62 => &mut b.justif_rite_minimo,
        63 => &mut b.rsif_circuito,
        64 => &mut b.rsif_repetido,
        65 => &mut b.rsif_minimo,
        66 => &mut b.simple.coste_jornada,
        67 => &mut b.simple.horas_jornada,
        68 => &mut b.simple.memoria_rite.fijas,
        69 => &mut b.simple.memoria_rite.por_100k,
        70 => &mut b.simple.memoria_pci.fijas,
        71 => &mut b.simple.memoria_pci.por_100k,
        72 => &mut b.simple.proyecto_rite.fijas,
        73 => &mut b.simple.proyecto_rite.por_100k,
        74 => &mut b.simple.proyecto_pci.fijas,
        75 => &mut b.simple.proyecto_pci.por_100k,
        76 => &mut b.simple.pct_memoria,
        77 => &mut b.simple.minimo_memoria,
        78 => &mut b.simple.pct_proyecto,
        79 => &mut b.simple.minimo_proyecto,
        _ => unreachable!("campo fuera de rango"),
    }
}

/// Selector de cobro del baremo sencillo (modo experto).
fn cobro(ui: &mut egui::Ui, c: &mut Cobro) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Honorarios").strong())
            .on_hover_text("Baremo sencillo: jornadas del ingeniero por tipo de documento, o un % del PEM con mínimo");
        ui.radio_value(c, Cobro::Jornadas, "por jornadas");
        ui.radio_value(c, Cobro::PorcentajePem, "por % del PEM");
    });
}

fn texto(v: Decimal) -> String {
    num(v.normalize(), v.normalize().scale())
}

pub(super) struct VentanaLegalizacion {
    ruta: Option<PathBuf>,
    baremos: Baremos,
    anio: i32,
    error_baremo: Option<String>,
    e: Expediente,
    // Base del PEM: capítulos de primer nivel con su importe y si cuentan.
    capitulos: Vec<(String, String, Decimal, bool)>,
    pem_manual: String,
    km: String,
    horas: String,
    potencia_calor: String,
    potencia_frio: String,
    if_kw_sistema: String,
    if_kw_total: String,
    superficie: String,
    /// Datos sacados del presupuesto (para revisar).
    lectura: Option<Lectura>,
    // Edición del baremo
    editar: bool,
    campos: Vec<String>,
    tramos: Vec<(String, String)>,
    tramos_memoria: Vec<(String, String)>,
    mensaje: Option<(String, bool)>,
    /// Modo sencillo (para quien no es ingeniero) o experto.
    sencillo: bool,
    tipo: Option<TipoEdificio>,
    direccion: String,
    maquina: Maquina,
    carga: String,
    /// Baremo sencillo (jornadas y % del PEM) en el editor; si no, el detallado.
    simple_activo: bool,
}

/// Generador frigorífico de la instalación térmica (modo sencillo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Maquina {
    Ninguna,
    ExpansionDirecta,
    AireAguaMonobloc,
    AireAguaBibloc,
}

/// Carga (kg) a partir de la que un sistema entra en el RSIF (art. 2.2 y
/// 2.3.c): L1 2,5 kg; L2 y L3 0,5 kg; A2L 6 × LII (R-32: 6 × 0,307 = 1,84 kg).
fn carga_limite(r: Refrigerante) -> Decimal {
    match r {
        Refrigerante::L1 => Decimal::new(25, 1),
        Refrigerante::L2 | Refrigerante::L3 => Decimal::new(5, 1),
        Refrigerante::A2l => Decimal::new(184, 2),
    }
}

impl VentanaLegalizacion {
    #[cfg(test)]
    pub(super) fn modo_sencillo_de_prueba(&mut self) {
        self.sencillo = true;
        self.tipo = Some(TipoEdificio::Colegio);
        self.direccion = "prueba".into();
        TipoEdificio::Colegio.aplicar(&mut self.e);
        self.e.disciplina = Disciplina::Pci;
        self.superficie = "5000".into();
        self.e.pci_bie = true;
    }

    /// Sin baremo propio: la tasa pública de Madrid de una memoria RITE.
    #[cfg(test)]
    pub(super) fn tasa_rite_sin_baremo(&mut self) -> Option<Decimal> {
        self.baremos = Baremos::default();
        self.e.disciplina = Disciplina::Rite;
        self.e.documento = Documento::Memoria;
        self.e.potencia_calor_kw = Decimal::from(60);
        self.e.repercutir = true;
        self.e.comunidad = ppto_legalizacion::Comunidad::Madrid;
        TipoEdificio::Oficina.aplicar(&mut self.e);
        calcular(&self.baremo(), &self.expediente())
            .lineas()
            .find(|l| l.resumen.starts_with("Tasa de registro RITE"))
            .map(|l| l.importe())
    }

    #[cfg(test)]
    pub(super) fn documento(&self) -> Documento {
        self.e.documento
    }

    pub fn abrir(p: &ppto_core::Presupuesto) -> Self {
        let ruta = ppto_legalizacion::ruta();
        let anio = ppto_biblioteca::anio(&ppto_biblioteca::hoy());
        let mut v = Self {
            ruta,
            baremos: Baremos::default(),
            anio,
            error_baremo: None,
            e: Expediente::nuevo(Disciplina::Rite, Documento::Memoria, Decimal::ZERO),
            capitulos: Vec::new(),
            pem_manual: String::new(),
            km: String::new(),
            horas: String::new(),
            potencia_calor: String::new(),
            potencia_frio: String::new(),
            if_kw_sistema: String::new(),
            if_kw_total: String::new(),
            superficie: String::new(),
            lectura: None,
            editar: false,
            campos: Vec::new(),
            tramos: Vec::new(),
            tramos_memoria: Vec::new(),
            mensaje: None,
            sencillo: false,
            tipo: None,
            direccion: String::new(),
            maquina: Maquina::Ninguna,
            carga: String::new(),
            simple_activo: true,
        };
        v.recargar();
        v.leer_capitulos(p);
        v
    }

    fn recargar(&mut self) {
        self.error_baremo = None;
        self.baremos = match self.ruta.as_deref().map(Baremos::cargar) {
            Some(Ok(b)) => b,
            Some(Err(e)) => {
                self.error_baremo = Some(e.to_string());
                Baremos::default()
            }
            None => Baremos::default(),
        };
        self.cargar_edicion();
    }

    fn cargar_edicion(&mut self) {
        let mut b = self.baremo().clone();
        self.simple_activo = b.simple.activo || self.baremos.versiones.is_empty();
        self.campos = (0..CAMPOS.len()).map(|i| texto(*campo(&mut b, i))).collect();
        let a_texto = |v: &[Tramo]| {
            v.iter()
                .map(|t| (t.hasta.map(texto).unwrap_or_default(), texto(t.valor)))
                .collect()
        };
        self.tramos = a_texto(&b.tramitacion);
        self.tramos_memoria = a_texto(&b.tramitacion_memoria);
        self.e.visitas_obra = match self.e.documento {
            Documento::Memoria => b.visitas_memoria,
            Documento::Proyecto => b.visitas_proyecto,
        };
    }

    fn leer_capitulos(&mut self, p: &ppto_core::Presupuesto) {
        match capitulos(p) {
            Ok(c) => self.capitulos = c.into_iter().map(|(a, b, i)| (a, b, i, true)).collect(),
            Err(e) => self.mensaje = Some((format!("No se pudo valorar la obra: {e}"), true)),
        }
    }

    /// Rellena el expediente con lo leído en las mediciones y marca los
    /// capítulos de la disciplina como base del PEM.
    fn rellenar(&mut self, p: &ppto_core::Presupuesto) {
        let l = ppto_legalizacion::leer_presupuesto(p);
        if l.vacia() {
            self.mensaje = Some((
                "No se han encontrado equipos de climatización, frigorífica ni PCI en las mediciones.".into(),
                true,
            ));
            self.lectura = None;
            return;
        }
        self.leer_capitulos(p);
        self.lectura = Some(l);
        self.aplicar_lectura();
        let revisar = self
            .lectura
            .as_ref()
            .map_or(0, |l| l.pistas.iter().filter(|p| !p.fiable).count());
        self.mensaje = Some((
            format!(
                "Datos rellenados desde el presupuesto{}. Revíselos en «Datos sacados del presupuesto».",
                if revisar > 0 {
                    format!(" ({revisar} para revisar)")
                } else {
                    String::new()
                }
            ),
            false,
        ));
    }

    fn aplicar_lectura(&mut self) {
        let Some(l) = self.lectura.clone() else { return };
        let caps = match self.e.disciplina {
            Disciplina::Rite => &l.capitulos_rite,
            Disciplina::Pci => &l.capitulos_pci,
        };
        if !caps.is_empty() {
            for c in &mut self.capitulos {
                c.3 = caps.contains(&c.0);
            }
            self.pem_manual.clear();
        }
        l.rellenar(&mut self.e);
        let fijar = |t: &mut String, v: Decimal| {
            if !v.is_zero() {
                *t = texto(v);
            }
        };
        fijar(&mut self.potencia_calor, l.potencia_calor);
        fijar(&mut self.potencia_frio, l.potencia_frio);
        fijar(&mut self.if_kw_sistema, l.if_kw_sistema);
        fijar(&mut self.if_kw_total, l.if_kw_total);
    }

    fn baremo(&self) -> Baremo {
        // Sin baremo propio: horas a cero, pero con el año para que las
        // tablas públicas (tasas, EICI, visado) sí se apliquen.
        self.baremos.vigente(self.anio).cloned().unwrap_or_else(|| Baremo {
            anio: self.anio,
            ..Baremo::default()
        })
    }

    fn pem(&self) -> Decimal {
        leer(&self.pem_manual).unwrap_or_else(|| self.capitulos.iter().filter(|c| c.3).map(|c| c.2).sum())
    }

    fn expediente(&self) -> Expediente {
        let mut e = self.e.clone();
        e.pem = self.pem();
        e.km = leer(&self.km).unwrap_or_default();
        e.horas_viaje = leer(&self.horas).unwrap_or_default();
        e.potencia_calor_kw = leer(&self.potencia_calor).unwrap_or_default();
        e.potencia_frio_kw = leer(&self.potencia_frio).unwrap_or_default();
        e.if_kw_sistema = leer(&self.if_kw_sistema).unwrap_or_default();
        e.if_kw_total = leer(&self.if_kw_total).unwrap_or_default();
        e.superficie = leer(&self.superficie).unwrap_or_default();
        if e.disciplina == Disciplina::Pci {
            e.justificar_rite = false;
        }
        e
    }

    fn guardar_baremo(&mut self) {
        let Some(r) = self.ruta.clone() else {
            self.mensaje = Some(("No se encuentra la carpeta de configuración.".into(), true));
            return;
        };
        let mut valores = Vec::new();
        for (i, t) in self.campos.iter().enumerate() {
            match leer(t) {
                Some(v) => valores.push(v),
                None => {
                    self.mensaje = Some((format!("Revise «{}».", CAMPOS[i].1), true));
                    return;
                }
            }
        }
        let leer_tramos = |v: &[(String, String)]| -> Option<Vec<Tramo>> {
            v.iter()
                .map(|(h, p)| {
                    Some(Tramo {
                        hasta: leer(h),
                        valor: leer(p)?,
                    })
                })
                .collect()
        };
        let (Some(tramos), Some(tramos_memoria)) = (leer_tramos(&self.tramos), leer_tramos(&self.tramos_memoria))
        else {
            self.mensaje = Some(("Revise los % de los tramos de tramitación.".into(), true));
            return;
        };
        // Se relee el fichero para no pisar cambios hechos desde otro equipo.
        let mut bs = match Baremos::cargar(&r) {
            Ok(b) => b,
            Err(e) => {
                self.mensaje = Some((e.to_string(), true));
                return;
            }
        };
        let b = bs.del_anio(self.anio);
        for (i, v) in valores.into_iter().enumerate() {
            *campo(b, i) = v;
        }
        b.tramitacion = tramos;
        b.tramitacion_memoria = tramos_memoria;
        b.simple.activo = self.simple_activo;
        match bs.guardar(&r) {
            Ok(()) => {
                self.baremos = bs;
                self.mensaje = Some((format!("Baremo {} guardado.", self.anio), false));
            }
            Err(e) => self.mensaje = Some((format!("No se pudo guardar el baremo: {e}"), true)),
        }
    }

    fn importar_baremo(&mut self, f: &std::path::Path) {
        let Some(r) = self.ruta.clone() else {
            self.mensaje = Some(("No se encuentra la carpeta de configuración.".into(), true));
            return;
        };
        let otro = match Baremos::cargar(f) {
            Ok(b) if !b.versiones.is_empty() => b,
            Ok(_) => {
                self.mensaje = Some(("El fichero no trae ningún baremo.".into(), true));
                return;
            }
            Err(e) => {
                self.mensaje = Some((format!("No se pudo leer el baremo: {e}"), true));
                return;
            }
        };
        // Se relee el propio para no pisar cambios hechos desde otro equipo.
        let mut bs = match Baremos::cargar(&r) {
            Ok(b) => b,
            Err(e) => {
                self.mensaje = Some((e.to_string(), true));
                return;
            }
        };
        let anios = bs.importar(otro);
        match bs.guardar(&r) {
            Ok(()) => {
                self.baremos = bs;
                self.cargar_edicion();
                let lista: Vec<String> = anios.iter().map(ToString::to_string).collect();
                self.mensaje = Some((format!("Baremo importado: {}.", lista.join(", ")), false));
            }
            Err(e) => self.mensaje = Some((format!("No se pudo guardar el baremo: {e}"), true)),
        }
    }

    fn crear_plantilla(&mut self) {
        let Some(r) = self.ruta.clone() else {
            return;
        };
        let mut b = Baremo::ejemplo(self.anio);
        b.simple.activo = true;
        let bs = Baremos { versiones: vec![b] };
        match bs.guardar(&r) {
            Ok(()) => {
                self.recargar();
                self.mensaje = Some((
                    "Plantilla creada con valores de EJEMPLO. Sustitúyalos por los suyos (aquí o en el fichero)."
                        .into(),
                    false,
                ));
            }
            Err(e) => self.mensaje = Some((e.to_string(), true)),
        }
    }
}

/// Lista editable de tramos «hasta € · %» (el último, sin límite).
fn editar_tramos(ui: &mut egui::Ui, tramos: &mut Vec<(String, String)>) {
    let mut quitar = None;
    for (i, (h, p)) in tramos.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label("hasta");
            ui.add(
                egui::TextEdit::singleline(h)
                    .hint_text("sin límite")
                    .desired_width(90.0),
            );
            ui.label("€ ·");
            caja(ui, p, 50.0);
            ui.label("%");
            if ui.small_button("✕").clicked() {
                quitar = Some(i);
            }
        });
    }
    if let Some(i) = quitar {
        tramos.remove(i);
    }
    if ui.small_button("Añadir tramo").clicked() {
        tramos.push((String::new(), String::new()));
    }
}

fn caja(ui: &mut egui::Ui, t: &mut String, ancho: f32) {
    ui.add(egui::TextEdit::singleline(t).desired_width(ancho));
}

fn numero(ui: &mut egui::Ui, n: &mut u32) {
    ui.add(egui::DragValue::new(n).range(0..=9999));
}

impl Aplicacion {
    pub(super) fn ventana_legalizacion(&mut self, ctx: &egui::Context) {
        let Some(mut v) = self.ventana_legalizacion.take() else {
            return;
        };
        let mut abierta = true;
        let mut crear: Option<(Disciplina, Calculo)> = None;
        egui::Window::new("Legalización")
            .open(&mut abierta)
            .default_width(860.0)
            .default_height(640.0)
            .resizable(true)
            .show(ctx, |ui| {
                let baremo = v.baremo();
                // Modo: sencillo (comercial) o experto (ingeniería), recordado
                let id_modo = egui::Id::new("leg_modo_sencillo");
                if v.tipo.is_none() && v.direccion.is_empty() {
                    v.sencillo = ui.ctx().data_mut(|d| *d.get_persisted_mut_or(id_modo, v.sencillo));
                }
                ui.horizontal(|ui| {
                    ui.label("Modo:");
                    let antes = v.sencillo;
                    ui.selectable_value(&mut v.sencillo, true, "Sencillo")
                        .on_hover_text("Preguntas en palabras llanas; el programa decide y explica. Sin horas ni márgenes a la vista");
                    ui.selectable_value(&mut v.sencillo, false, "Experto")
                        .on_hover_text("Todos los datos, el baremo y el descompuesto");
                    if antes != v.sencillo {
                        let s = v.sencillo;
                        ui.ctx().data_mut(|d| d.insert_persisted(id_modo, s));
                    }
                });
                ui.separator();
                if v.sencillo {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Some(c) = modo_sencillo(&mut v, ui, &baremo, &self.p) {
                            crear = Some(c);
                        }
                    });
                    return;
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Baremo
                    ui.horizontal(|ui| {
                        ui.label("Baremo del año");
                        ui.add(egui::DragValue::new(&mut v.anio).range(2000..=2100));
                        if baremo.anio == 0 {
                            ui.label(RichText::new("sin baremo").color(Color32::from_rgb(220, 80, 60)));
                        } else if baremo.anio != v.anio {
                            ui.label(
                                RichText::new(format!("se usa el de {}", baremo.anio))
                                    .color(Color32::from_rgb(220, 150, 40)),
                            );
                        }
                        if ui.button("Recargar").clicked() {
                            v.recargar();
                        }
                        ui.toggle_value(&mut v.editar, "Editar honorarios");
                        if let Some(r) = &v.ruta
                            && ui
                                .button("Abrir carpeta")
                                .on_hover_text(
                                    "Las tablas oficiales (tasas, EICI, visado) se editan en legalizacion.json",
                                )
                                .clicked()
                        {
                            super::asistente::abrir_en_sistema(r.parent().unwrap_or(r));
                        }
                    });
                    if !baremo.nota.is_empty() {
                        ui.label(RichText::new(&baremo.nota).small().weak());
                    }
                    if let Some(e) = &v.error_baremo {
                        ui.label(RichText::new(e).color(Color32::from_rgb(220, 80, 60)));
                    } else if v.baremos.versiones.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("No hay baremo en legalizacion.json.")
                                    .color(Color32::from_rgb(220, 150, 40)),
                            );
                            if ui.button("Crear plantilla de ejemplo").clicked() {
                                v.crear_plantilla();
                            }
                        });
                    }
                    if v.editar {
                        ui.group(|ui| {
                            ui.label(RichText::new(format!("Costes y horas {}", v.anio)).strong());
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut v.simple_activo, true, "Baremo sencillo: jornadas o % del PEM");
                                ui.radio_value(&mut v.simple_activo, false, "Baremo detallado por tareas (avanzado)");
                            });
                            let simple = v.simple_activo;
                            egui::Grid::new("leg_campos").num_columns(4).show(ui, |ui| {
                                let mut seccion = "";
                                let mut col = 0;
                                for ((sec, rotulo), t) in CAMPOS.iter().zip(v.campos.iter_mut()) {
                                    // Sencillo: sus campos, el margen y los gastos de viaje
                                    let visible = if simple {
                                        matches!(*sec, "Baremo sencillo" | "Margen (%)" | "Desplazamientos")
                                    } else {
                                        *sec != "Baremo sencillo"
                                    };
                                    if !visible {
                                        continue;
                                    }
                                    if *sec != seccion {
                                        if col == 1 {
                                            ui.end_row();
                                        }
                                        ui.label(RichText::new(*sec).strong());
                                        ui.end_row();
                                        seccion = sec;
                                        col = 0;
                                    }
                                    ui.label(*rotulo);
                                    caja(ui, t, 70.0);
                                    col += 1;
                                    if col == 2 {
                                        ui.end_row();
                                        col = 0;
                                    }
                                }
                            });
                            if !simple {
                                ui.label(
                                    RichText::new("Referencia de mercado: % del PEM por tramos (no forma el precio)")
                                        .weak(),
                                );
                                ui.columns(2, |cols| {
                                    cols[0].label(RichText::new("Proyectos: % del PEM por tramos").strong());
                                    editar_tramos(&mut cols[0], &mut v.tramos);
                                    cols[1].label(RichText::new("Memorias: % del PEM por tramos").strong());
                                    editar_tramos(&mut cols[1], &mut v.tramos_memoria);
                                });
                            }
                            ui.horizontal(|ui| {
                                if ui.button(format!("Guardar baremo {}", v.anio)).clicked() {
                                    v.guardar_baremo();
                                }
                                if ui
                                    .button("Importar baremo…")
                                    .on_hover_text(
                                        "Trae un legalizacion.json (de un compañero o de Claude): cada año que \
                                         trae sustituye al mismo año de su baremo; los demás se quedan",
                                    )
                                    .clicked()
                                    && let Some(f) =
                                        rfd::FileDialog::new().add_filter("Baremo", &["json"]).pick_file()
                                {
                                    v.importar_baremo(&f);
                                }
                            });
                        });
                    }
                    ui.separator();

                    // Paso a paso: qué se ha decidido, por qué y con qué norma
                    let mut pasar_a = None;
                    egui::CollapsingHeader::new(RichText::new("Paso a paso").strong())
                        .id_salt("leg_pasos")
                        .default_open(true)
                        .show(ui, |ui| {
                            let exp = v.expediente();
                            for p in pasos(&baremo, &exp) {
                                let (marca, color) = match p.estado {
                                    EstadoPaso::Hecho => ("✔", Color32::from_rgb(80, 175, 110)),
                                    EstadoPaso::Revisar => ("⚠", Color32::from_rgb(230, 150, 60)),
                                    EstadoPaso::Falta => ("✗", Color32::from_rgb(200, 80, 70)),
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(format!("{marca} {}", p.titulo)).strong().color(color));
                                    ui.label(&p.detalle);
                                    if p.titulo.contains("Documento") && p.estado == EstadoPaso::Revisar {
                                        let otro = match v.e.documento {
                                            Documento::Memoria => Documento::Proyecto,
                                            Documento::Proyecto => Documento::Memoria,
                                        };
                                        let nombre = if otro == Documento::Proyecto { "proyecto" } else { "memoria" };
                                        if ui.small_button(format!("Pasar a {nombre}")).clicked() {
                                            pasar_a = Some(otro);
                                        }
                                    }
                                });
                                if let Some(n) = &p.norma {
                                    ui.label(RichText::new(format!("    {n}")).small().weak());
                                }
                            }
                        });
                    if let Some(d) = pasar_a {
                        v.e.documento = d;
                        if d == Documento::Proyecto {
                            v.e.visitas_obra = baremo.visitas_proyecto;
                            v.e.pci_inspeccionable = false;
                        }
                        v.e.justificar_rite = v.e.justificar_rite_por_defecto();
                    }
                    ui.separator();

                    // Expediente
                    ui.horizontal(|ui| {
                        ui.label("Comunidad:");
                        egui::ComboBox::from_id_salt("leg_comunidad")
                            .selected_text(v.e.comunidad.nombre())
                            .show_ui(ui, |ui| {
                                for c in Comunidad::TODAS {
                                    ui.selectable_value(&mut v.e.comunidad, c, c.nombre());
                                }
                            })
                            .response
                            .on_hover_text(
                                "Decide quién presenta, la inspección inicial y las tasas del año (tablas públicas con su fuente)",
                            );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Disciplina:");
                        let disciplina = v.e.disciplina;
                        ui.radio_value(&mut v.e.disciplina, Disciplina::Rite, "RITE");
                        ui.radio_value(&mut v.e.disciplina, Disciplina::Pci, "PCI");
                        if v.e.disciplina != disciplina {
                            v.e.justificar_rite = v.e.justificar_rite_por_defecto();
                            v.e.circuitos_rsif = 0;
                            v.e.modelos_rsif = 0;
                            v.e.registro_if = None;
                            v.e.if_primario = false;
                            v.aplicar_lectura();
                        }
                        ui.separator();
                        let antes = v.e.documento;
                        ui.radio_value(&mut v.e.documento, Documento::Memoria, "Memoria técnica");
                        ui.radio_value(&mut v.e.documento, Documento::Proyecto, "Proyecto");
                        if v.e.documento != antes {
                            v.e.visitas_obra = match v.e.documento {
                                Documento::Memoria => baremo.visitas_memoria,
                                Documento::Proyecto => baremo.visitas_proyecto,
                            };
                            v.e.justificar_rite = v.e.justificar_rite_por_defecto();
                        }
                        ui.separator();
                        if ui.checkbox(&mut v.e.ajeno, "Proyecto de otro técnico").changed() {
                            v.e.justificar_rite = v.e.justificar_rite_por_defecto();
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui
                            .button("Rellenar desde el presupuesto")
                            .on_hover_text(
                                "Busca en las mediciones potencias, unidades exteriores, refrigerante, frigorífica, BIE, detección y sistemas PCI. Revise lo propuesto.",
                            )
                            .clicked()
                        {
                            v.rellenar(&self.p);
                        }
                    });
                    if let Some(l) = &v.lectura {
                        ui.collapsing(format!("Datos sacados del presupuesto ({})", l.pistas.len()), |ui| {
                            egui::Grid::new("leg_pistas").striped(true).num_columns(2).show(ui, |ui| {
                                for p in &l.pistas {
                                    let t = RichText::new(&p.dato);
                                    ui.label(if p.fiable {
                                        t
                                    } else {
                                        t.color(Color32::from_rgb(220, 150, 40))
                                    })
                                    .on_hover_text(if p.fiable { "Medido" } else { "Revisar: depende de cómo esté redactada la partida" });
                                    ui.label(RichText::new(&p.fuente).weak());
                                    ui.end_row();
                                }
                            });
                            ui.label(
                                RichText::new(if v.e.disciplina == Disciplina::Rite {
                                    "No se leen: viviendas, revisiones, visitas y km. Circuitos RSIF: póngalo a 0 si no se supera la carga mínima."
                                } else {
                                    "No se leen: uso del DB SI 4, superficie, revisiones, visitas y km."
                                })
                                .small()
                                .weak(),
                            );
                        });
                    }
                    // RITE art. 15: con más de 70 kW hace falta proyecto.
                    let mut exp = v.e.clone();
                    exp.potencia_calor_kw = leer(&v.potencia_calor).unwrap_or_default();
                    exp.potencia_frio_kw = leer(&v.potencia_frio).unwrap_or_default();
                    if exp.documento_exigido() == Some(Some(Documento::Proyecto)) && v.e.documento == Documento::Memoria {
                        v.e.documento = Documento::Proyecto;
                        v.e.visitas_obra = baremo.visitas_proyecto;
                        v.e.justificar_rite = v.e.justificar_rite_por_defecto();
                        v.mensaje = Some((
                            format!(
                                "{} kW: el RITE (art. 15) exige proyecto; se ha cambiado de memoria a proyecto.",
                                texto(exp.potencia())
                            ),
                            false,
                        ));
                    }
                    ui.horizontal(|ui| {
                        ui.label("Factura:");
                        ui.radio_value(&mut v.e.rol, Rol::Instalador, "Instalador")
                            .on_hover_text("La partida va a coste; el margen es el de la obra");
                        ui.radio_value(&mut v.e.rol, Rol::Ingenieria, "Ingeniería")
                            .on_hover_text("Margen propio según el tamaño del encargo");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Uso:");
                        ui.radio_value(&mut v.e.uso, Uso::Terciario, "Terciario");
                        ui.radio_value(&mut v.e.uso, Uso::Viviendas, "Viviendas");
                        if v.e.uso == Uso::Viviendas {
                            ui.label("nº de viviendas");
                            numero(ui, &mut v.e.viviendas);
                        }
                    });
                    // PEM: del presupuesto (capítulos marcados) o forzado a mano,
                    // p. ej. cuando la legalización se ofrece aparte
                    let del_presupuesto: Decimal = v.capitulos.iter().filter(|c| c.3).map(|c| c.2).sum();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PEM de la instalación").strong()).on_hover_text(
                            "Base de los honorarios por % y de la tasa. Sale de los capítulos marcados del presupuesto; \
                             si la legalización se ofrece aparte, fuerce aquí el PEM de la instalación.",
                        );
                        let mut forzado = !v.pem_manual.trim().is_empty();
                        if ui.radio(!forzado, format!("del presupuesto: {} €", eur(del_presupuesto))).clicked() {
                            v.pem_manual.clear();
                            forzado = false;
                        }
                        if ui.radio(forzado, "forzado:").clicked() && !forzado {
                            v.pem_manual = texto(del_presupuesto);
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut v.pem_manual)
                                .hint_text("€ a mano")
                                .desired_width(100.0),
                        );
                        ui.label("€");
                    });
                    if baremo.simple.activo {
                        cobro(ui, &mut v.e.cobro);
                    }
                    if del_presupuesto.is_zero() && v.pem_manual.trim().is_empty() {
                        ui.label(
                            RichText::new(
                                "Este presupuesto no tiene capítulos de la instalación: si la legalización va aparte, escriba el PEM forzado.",
                            )
                            .small()
                            .color(Color32::from_rgb(220, 150, 40)),
                        );
                    }
                    ui.collapsing("Capítulos que forman el PEM del presupuesto", |ui| {
                        if v.capitulos.is_empty() {
                            ui.label(RichText::new("El presupuesto no tiene capítulos con importe.").weak());
                        }
                        for c in &mut v.capitulos {
                            ui.checkbox(&mut c.3, format!("{} {} — {} €", c.0, c.1, eur(c.2)));
                        }
                    });
                    egui::Grid::new("leg_datos").num_columns(4).show(ui, |ui| {
                        match v.e.disciplina {
                            Disciplina::Rite => {
                                ui.label("Potencia calor (kW)").on_hover_text(
                                    "Suma de las potencias nominales de todos los generadores de calor del edificio (RITE art. 15.2)",
                                );
                                caja(ui, &mut v.potencia_calor, 70.0);
                                ui.label("Potencia frío (kW)").on_hover_text(
                                    "Suma de las potencias nominales de todos los generadores de frío del edificio (RITE art. 15.2)",
                                );
                                caja(ui, &mut v.potencia_frio, 70.0);
                                ui.end_row();
                                ui.checkbox(&mut v.e.sala_maquinas, "Sala de máquinas")
                                    .on_hover_text("En edificios de viviendas, la EICI va por potencia en vez de por nº de viviendas");
                                ui.label("");
                                ui.end_row();
                                ui.checkbox(&mut v.e.primario_frio, "Primario frigorífico").on_hover_text(
                                    "El gas refrigerante recorre el edificio (expansión directa: split, multisplit, conductos, VRF): EICI con primario frío, habilitada también en frigoríficas. No en aerotermia aire-agua ni enfriadoras",
                                );
                                ui.checkbox(&mut v.e.justificar_rite, "Justificación RITE")
                                    .on_hover_text(
                                        "Por defecto en memorias y en proyectos de otro técnico; en los proyectos propios va en la redacción.",
                                    );
                            }
                            Disciplina::Pci => {
                                ui.label("Uso (DB SI 4)");
                                egui::ComboBox::from_id_salt("leg_uso_pci")
                                    .selected_text(v.e.uso_pci.nombre())
                                    .show_ui(ui, |ui| {
                                        for u in UsoPci::TODOS {
                                            ui.selectable_value(&mut v.e.uso_pci, u, u.nombre());
                                        }
                                    });
                                ui.end_row();
                                ui.label("Nº instalaciones PCI");
                                numero(ui, &mut v.e.instalaciones_pci);
                                ui.end_row();
                                ui.label("Superficie (m²)");
                                caja(ui, &mut v.superficie, 70.0);
                                ui.checkbox(&mut v.e.presion_diferencial, "Presión diferencial");
                                ui.end_row();
                                ui.checkbox(&mut v.e.pci_bie, "BIE").on_hover_text("Cálculo hidráulico");
                                if v.e.pci_bie {
                                    ui.checkbox(&mut v.e.pci_bie_unica_25, "una sola de 25 mm").on_hover_text(
                                        "En Madrid, una única BIE de 25 mm no exige proyecto: memoria y tasa única",
                                    );
                                }
                                ui.checkbox(&mut v.e.pci_deteccion, "Detección")
                                    .on_hover_text("Cálculo de cobertura y de baterías");
                                if v.e.documento == Documento::Memoria {
                                    ui.checkbox(&mut v.e.pci_inspeccionable, "Memoria inspeccionable").on_hover_text(
                                        "La EICI la inspecciona antes del registro (tarifa de proyecto y visita) si la instalación aumenta la superficie de sectorización o los recorridos de evacuación, es un almacén (Res. 14/11/2014), o es detección y alarma de escaleras, presión diferencial, extinción de campanas, cortinas de agua en caja escénica o control de humos (Res. 11/04/2019)",
                                    );
                                    ui.end_row();
                                    ui.checkbox(&mut v.e.pci_campana, "Campana de cocina");
                                    ui.checkbox(&mut v.e.pci_humos, "Control de humos");
                                    ui.checkbox(&mut v.e.pci_compensa, "Compensa sector o recorridos")
                                        .on_hover_text("Aumenta la superficie de sectorización o los recorridos de evacuación (Res. 14/11/2014)");
                                }
                            }
                        }
                        ui.end_row();
                        // Frigoríficas (RSIF) solo en RITE: en PCI no aparece nada térmico
                        if v.e.disciplina == Disciplina::Rite {
                        ui.label("Circuitos RSIF").on_hover_text("Solo si la carga de refrigerante supera el mínimo del RSIF; 0 = sin justificación RSIF");
                        numero(ui, &mut v.e.circuitos_rsif);
                        ui.label("de ellos, modelos distintos");
                        numero(ui, &mut v.e.modelos_rsif);
                        ui.end_row();
                        ui.label("Registro frigorífico");
                        egui::ComboBox::from_id_salt("leg_if")
                            .selected_text(match v.e.registro_if {
                                None => "no",
                                Some(RegistroIf::MemoriaA2l) => "memoria A2L",
                                Some(RegistroIf::MemoriaL1) => "memoria L1",
                                Some(RegistroIf::Proyecto) => "proyecto sin sala",
                                Some(RegistroIf::ProyectoConSala) => "proyecto con sala",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut v.e.registro_if, None, "no");
                                ui.selectable_value(&mut v.e.registro_if, Some(RegistroIf::MemoriaA2l), "memoria A2L");
                                ui.selectable_value(&mut v.e.registro_if, Some(RegistroIf::MemoriaL1), "memoria L1");
                                ui.selectable_value(
                                    &mut v.e.registro_if,
                                    Some(RegistroIf::Proyecto),
                                    "proyecto sin sala",
                                );
                                ui.selectable_value(
                                    &mut v.e.registro_if,
                                    Some(RegistroIf::ProyectoConSala),
                                    "proyecto con sala",
                                );
                            });
                        ui.checkbox(&mut v.e.if_primario, "Circuito primario")
                            .on_hover_text("Adicional de la EICI de frigoríficas por circuito primario");
                        ui.end_row();
                        if v.e.registro_if.is_some() {
                            ui.label("Frigorífica: kW del mayor sistema");
                            caja(ui, &mut v.if_kw_sistema, 70.0);
                            ui.label("kW total");
                            caja(ui, &mut v.if_kw_total, 70.0);
                            ui.end_row();
                            ui.label("Refrigerante");
                            egui::ComboBox::from_id_salt("leg_refrig")
                                .selected_text(match v.e.refrigerante {
                                    Refrigerante::L1 => "L1",
                                    Refrigerante::A2l => "A2L",
                                    Refrigerante::L2 => "L2 (no A2L)",
                                    Refrigerante::L3 => "L3",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut v.e.refrigerante, Refrigerante::L1, "L1");
                                    ui.selectable_value(&mut v.e.refrigerante, Refrigerante::A2l, "A2L");
                                    ui.selectable_value(&mut v.e.refrigerante, Refrigerante::L2, "L2 (no A2L)");
                                    ui.selectable_value(&mut v.e.refrigerante, Refrigerante::L3, "L3");
                                });
                            ui.checkbox(&mut v.e.atmosfera_artificial, "Cámaras de atmósfera artificial");
                            ui.end_row();
                        }
                        }
                        if v.e.documento == Documento::Proyecto {
                            ui.label("Revisiones de arquitectura").on_hover_text(
                                "Veces que hay que rehacer los planos as-built por cambios en los planos de arquitectura",
                            );
                            numero(ui, &mut v.e.revisiones_arquitectura);
                            ui.label("Nº de planos").on_hover_text("0 = se estima con las horas de planos as-built");
                            numero(ui, &mut v.e.planos);
                            ui.end_row();
                        }
                        ui.label("Visitas de dirección de obra");
                        numero(ui, &mut v.e.visitas_obra);
                        ui.label("Segundas visitas OCA");
                        numero(ui, &mut v.e.segundas_visitas);
                        ui.end_row();
                        ui.label("Km ida y vuelta por viaje");
                        ui.add(
                            egui::TextEdit::singleline(&mut v.km)
                                .hint_text(texto(baremo.viaje_km))
                                .desired_width(70.0),
                        );
                        ui.label("Horas por viaje");
                        ui.add(
                            egui::TextEdit::singleline(&mut v.horas)
                                .hint_text(texto(baremo.viaje_horas))
                                .desired_width(70.0),
                        );
                        ui.end_row();
                        ui.checkbox(&mut v.e.repercutir, "Repercutir tasas, EICI y visado");
                        ui.checkbox(&mut v.e.existente, "Instalación existente (regularización)");
                        ui.checkbox(&mut v.e.modificacion, "Modificación de expediente");
                        if v.e.documento == Documento::Proyecto {
                            ui.checkbox(&mut v.e.visar, "Visar el proyecto")
                                .on_hover_text("Si no, declaración responsable del técnico (admitida en Madrid): sin derechos de visado");
                        }
                        ui.end_row();
                    });
                    ui.separator();

                    // Vista previa
                    let e = v.expediente();
                    let c = calcular(&baremo, &e);
                    for a in &c.avisos {
                        ui.label(RichText::new(a).color(Color32::from_rgb(220, 150, 40)));
                    }
                    let codigo = ppto_legalizacion::codigo_partida(e.disciplina);
                    ui.label(RichText::new(format!("{codigo}  {}", c.resumen)).strong());
                    egui::Grid::new("leg_previa")
                        .striped(true)
                        .num_columns(4)
                        .show(ui, |ui| {
                            for t in ["Línea del descompuesto", "Cantidad", "Precio €", "Importe €"] {
                                ui.label(RichText::new(t).strong());
                            }
                            ui.end_row();
                            for bl in &c.bloques {
                                ui.label(RichText::new(&bl.titulo).strong())
                                    .on_hover_text(&bl.regla);
                                ui.label(RichText::new(&bl.regla).small().weak());
                                ui.label("");
                                ui.label(RichText::new(eur(bl.importe())).strong());
                                ui.end_row();
                                for l in &bl.lineas {
                                    ui.label(RichText::new(format!("   {}", l.resumen)).weak());
                                    ui.label(format!("{} {}", texto(l.cantidad), l.unidad));
                                    ui.label(if l.tipo == Tipo::Margen {
                                        format!("{} (base/100)", eur(l.precio))
                                    } else {
                                        eur(l.precio)
                                    });
                                    ui.label(eur(l.importe()));
                                    ui.end_row();
                                }
                            }
                        });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Coste: {} € ({} h)", eur(c.coste), num(c.horas, 1)));
                        ui.separator();
                        if v.e.rol == Rol::Instalador {
                            ui.label(format!(
                                "Margen: el de la obra (sobrecoste {} % en «Resumen y venta»), o el propio de la partida",
                                num(self.gg + self.bi, 2)
                            ));
                        } else {
                        ui.label("Encargo");
                        egui::ComboBox::from_id_salt("leg_tamano")
                            .selected_text(match v.e.tamano {
                                None => format!("automático ({})", c.tamano.map_or("—", |t| t.nombre())),
                                Some(t) => t.nombre().to_owned(),
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut v.e.tamano, None, "automático (por horas)");
                                for t in [Tamano::Pequeno, Tamano::Mediano, Tamano::Grande] {
                                    ui.selectable_value(&mut v.e.tamano, Some(t), t.nombre());
                                }
                            });
                        ui.label(format!("Indirectos y beneficio {} %: {} €", texto(c.pct_margen), eur(c.margen)));
                        }
                        ui.separator();
                        ui.label(RichText::new(format!("Honorarios: {} €", eur(c.honorarios()))).strong());
                        ui.separator();
                        ui.label(format!("Repercutidos: {} €", eur(c.repercutidos)));
                        ui.separator();
                        ui.label(RichText::new(format!("Total partida: {} €", eur(c.total()))).strong());
                    });
                    // En el rol instalador, la tarifa con el margen de la obra.
                    let tarifa = if v.e.rol == Rol::Instalador {
                        c.honorarios() * (Decimal::ONE_HUNDRED + self.p.costes_indirectos) / Decimal::ONE_HUNDRED
                            * (Decimal::ONE_HUNDRED + self.gg + self.bi)
                            / Decimal::ONE_HUNDRED
                    } else {
                        c.honorarios()
                    };
                    if c.referencia > Decimal::ZERO {
                        let dif = (tarifa - c.referencia) * Decimal::ONE_HUNDRED / c.referencia;
                        ui.label(
                            RichText::new(format!(
                                "Referencia de mercado: {} € · nuestra tarifa{} {} € ({}{} %)",
                                eur(c.referencia),
                                if v.e.rol == Rol::Instalador { " con el margen de la obra" } else { "" },
                                eur(tarifa),
                                if dif >= Decimal::ZERO { "+" } else { "" },
                                num(dif, 0)
                            ))
                            .weak(),
                        );
                    }
                    if let Some((m, error)) = &v.mensaje {
                        let col = if *error {
                            Color32::from_rgb(220, 80, 60)
                        } else {
                            Color32::from_rgb(80, 175, 110)
                        };
                        ui.label(RichText::new(m).color(col));
                    }
                    let existe = self.p.conceptos.contains_key(&codigo);
                    let rotulo = if existe {
                        format!("Sustituir la partida {codigo}")
                    } else {
                        format!("Crear la partida {codigo}")
                    };
                    if ui
                        .add_enabled(baremo.anio != 0, egui::Button::new(rotulo))
                        .on_hover_text("Una partida con todo el descompuesto en el capítulo LEG (LEGALIZACIÓN). Se puede deshacer.")
                        .clicked()
                    {
                        crear = Some((e.disciplina, c));
                    }
                });
            });
        if let Some((disciplina, c)) = crear {
            self.historial
                .antes(&self.p, format!("legalización {}", disciplina.sigla()), None);
            match aplicar(&mut self.p, disciplina, &c) {
                Ok(()) => {
                    self.marcar_cambio();
                    v.mensaje = Some((
                        format!(
                            "Partida {} creada: {} €.",
                            ppto_legalizacion::codigo_partida(disciplina),
                            eur(c.total())
                        ),
                        false,
                    ));
                }
                Err(e) => {
                    self.historial.deshacer.pop();
                    v.mensaje = Some((format!("No se pudo crear: {e}"), true));
                }
            }
        }
        if abierta {
            self.ventana_legalizacion = Some(v);
        }
    }
}

/// Pantalla del modo sencillo. Devuelve la partida a crear si se pulsa.
fn modo_sencillo(
    v: &mut VentanaLegalizacion,
    ui: &mut egui::Ui,
    baremo: &Baremo,
    p: &ppto_core::Presupuesto,
) -> Option<(Disciplina, Calculo)> {
    let mut crear = None;
    egui::Grid::new("leg_sencillo")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            ui.label("¿Qué hay que legalizar?");
            ui.horizontal(|ui| {
                ui.radio_value(&mut v.e.disciplina, Disciplina::Pci, "🧯 Protección contra incendios");
                ui.radio_value(&mut v.e.disciplina, Disciplina::Rite, "❄ Climatización / calefacción");
            });
            ui.end_row();

            ui.label("¿Dónde está?");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("leg_s_comunidad")
                    .selected_text(v.e.comunidad.nombre())
                    .show_ui(ui, |ui| {
                        for c in Comunidad::TODAS {
                            ui.selectable_value(&mut v.e.comunidad, c, c.nombre());
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut v.direccion)
                        .hint_text("Dirección o referencia catastral (para el expediente)")
                        .desired_width(320.0),
                );
            });
            ui.end_row();

            ui.label("¿Qué es el edificio?");
            ui.horizontal_wrapped(|ui| {
                for t in TipoEdificio::TODOS {
                    if ui.selectable_label(v.tipo == Some(t), t.nombre()).clicked() {
                        v.tipo = Some(t);
                        t.aplicar(&mut v.e);
                    }
                }
            });
            ui.end_row();

            match v.e.disciplina {
                Disciplina::Pci => {
                    ui.label("Superficie construida (m²)")
                        .on_hover_text("La del Catastro: la que figura en la ficha del inmueble");
                    ui.add(egui::TextEdit::singleline(&mut v.superficie).desired_width(90.0));
                    ui.end_row();
                    ui.label("¿Es nueva o ya existía?");
                    estado_instalacion(ui, &mut v.e);
                    ui.end_row();
                    ui.label("¿Qué hay instalado?");
                    ui.vertical(|ui| {
                        ui.checkbox(
                            &mut v.e.pci_solo_basicos,
                            "Solo extintores, mantas ignífugas, luces de emergencia o carteles",
                        );
                        if !v.e.pci_solo_basicos {
                            ui.checkbox(&mut v.e.pci_bie, "Bocas de incendio (manguera en armario rojo)");
                            if v.e.pci_bie {
                                ui.checkbox(&mut v.e.pci_bie_unica_25, "    Solo una, de 25 mm");
                            }
                            ui.checkbox(&mut v.e.pci_deteccion, "Detectores en el techo, pulsadores y sirenas");
                            ui.checkbox(
                                &mut v.e.presion_diferencial,
                                "Escalera presurizada (ventilador que mete aire en la escalera)",
                            );
                            ui.checkbox(&mut v.e.pci_campana, "Extinción automática en la campana de la cocina");
                            ui.checkbox(&mut v.e.pci_humos, "Extracción de humos (garaje cerrado, atrio o gran comercio)");
                            ui.checkbox(
                                &mut v.e.pci_compensa,
                                "Se pone para ampliar un sector o alargar recorridos de evacuación (lo dice el proyecto de arquitectura)",
                            );
                        }
                    });
                    ui.end_row();
                }
                Disciplina::Rite => {
                    ui.label("Potencia de los equipos (kW)")
                        .on_hover_text("Suma de las placas de características: la mayor entre calor y frío");
                    ui.horizontal(|ui| {
                        ui.label("calor");
                        ui.add(egui::TextEdit::singleline(&mut v.potencia_calor).desired_width(70.0));
                        ui.label("frío");
                        ui.add(egui::TextEdit::singleline(&mut v.potencia_frio).desired_width(70.0));
                    });
                    ui.end_row();
                    ui.label("¿Es nueva o ya existía?");
                    estado_instalacion(ui, &mut v.e);
                    ui.end_row();
                    if v.tipo == Some(TipoEdificio::Viviendas) {
                        ui.label("Nº de viviendas");
                        ui.add(egui::DragValue::new(&mut v.e.viviendas).range(1..=999));
                        ui.end_row();
                        ui.label("");
                        ui.checkbox(&mut v.e.sala_maquinas, "Hay sala de calderas o de máquinas común");
                        ui.end_row();
                    }
                    ui.label("Máquina de frío o bomba de calor");
                    ui.vertical(|ui| {
                        for (m, n, ayuda) in [
                            (Maquina::Ninguna, "Ninguna (solo caldera, radiadores…)", ""),
                            (
                                Maquina::ExpansionDirecta,
                                "Gas por el edificio: split, multisplit, conductos o VRF",
                                "Sistema no compacto: la instaladora hace el circuito de gas",
                            ),
                            (
                                Maquina::AireAguaMonobloc,
                                "Aire-agua compacta: aerotermia monobloc o enfriadora",
                                "Circuito primario compacto y secundario solo de agua; el instalador no toca el gas",
                            ),
                            (
                                Maquina::AireAguaBibloc,
                                "Aerotermia bibloc (tubería de gas entre unidad exterior e interior)",
                                "La instaladora hace el circuito de gas: como un split",
                            ),
                        ] {
                            ui.radio_value(&mut v.maquina, m, n).on_hover_text(ayuda);
                        }
                        if v.maquina != Maquina::Ninguna {
                            ui.horizontal(|ui| {
                                ui.label("    Gas:");
                                for (r, n) in [
                                    (Refrigerante::A2l, "R-32"),
                                    (Refrigerante::L1, "R-410A u otro no inflamable"),
                                    (Refrigerante::L3, "R-290 (propano)"),
                                    (Refrigerante::L2, "Amoniaco"),
                                ] {
                                    ui.radio_value(&mut v.e.refrigerante, r, n);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("    Carga de gas del mayor sistema (kg, placa del equipo):");
                                ui.add(egui::TextEdit::singleline(&mut v.carga).desired_width(60.0));
                            });
                        }
                    });
                    ui.end_row();
                }
            }

            ui.label("Importe de la instalación");
            ui.horizontal(|ui| {
                let del_presupuesto: Decimal = v.capitulos.iter().filter(|c| c.3).map(|c| c.2).sum();
                if del_presupuesto.is_zero() {
                    ui.add(
                        egui::TextEdit::singleline(&mut v.pem_manual)
                            .hint_text("€")
                            .desired_width(100.0),
                    );
                    ui.label(
                        RichText::new("(no hay capítulos en esta obra: escríbalo)")
                            .small()
                            .weak(),
                    );
                } else {
                    let mut a_mano = !v.pem_manual.trim().is_empty();
                    if ui
                        .radio(!a_mano, format!("el del presupuesto: {} €", eur(del_presupuesto)))
                        .clicked()
                    {
                        v.pem_manual.clear();
                        a_mano = false;
                    }
                    if ui.radio(a_mano, "otro:").clicked() && !a_mano {
                        v.pem_manual = texto(del_presupuesto);
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut v.pem_manual)
                            .hint_text("€")
                            .desired_width(100.0),
                    );
                }
            });
            ui.end_row();
            if baremo.simple.activo {
                ui.label("Honorarios");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut v.e.cobro, Cobro::Jornadas, "por jornadas de ingeniero");
                    ui.radio_value(&mut v.e.cobro, Cobro::PorcentajePem, "por % del importe");
                });
                ui.end_row();
            }
        });

    // RSIF del generador frigorífico (RITE)
    let mut nota_rsif: Option<(Semaforo, String)> = None;
    if v.e.disciplina == Disciplina::Rite {
        let carga = leer(&v.carga);
        let limite = carga_limite(v.e.refrigerante);
        let supera = carga.map(|c| c >= limite);
        match v.maquina {
            Maquina::Ninguna => {
                v.e.primario_frio = false;
                v.e.circuitos_rsif = 0;
            }
            Maquina::ExpansionDirecta | Maquina::AireAguaBibloc => {
                v.e.primario_frio = supera != Some(false);
                v.e.circuitos_rsif = u32::from(supera != Some(false));
                nota_rsif = match supera {
                    None => Some((
                        Semaforo::Naranja,
                        format!(
                            "Falta la carga de gas: con {} kg o más el circuito entra en el RSIF (primario frigorífico).",
                            texto(limite)
                        ),
                    )),
                    Some(true) => Some((
                        Semaforo::Verde,
                        "Primario frigorífico (RSIF, circuito no compacto): justificación RSIF y EICI con primario frío; en climatización se presenta con el RITE (RSIF art. 21.5).".into(),
                    )),
                    Some(false) => Some((
                        Semaforo::Verde,
                        format!(
                            "Carga por debajo de {} kg: el RSIF solo pide certificado y manual al titular (art. 2.2 y 21.6); sin primario frigorífico en el registro.",
                            texto(limite)
                        ),
                    )),
                };
            }
            Maquina::AireAguaMonobloc => {
                v.e.primario_frio = false;
                v.e.circuitos_rsif = 0;
                nota_rsif = match supera {
                    Some(false) => Some((
                        Semaforo::Verde,
                        "Equipo compacto por debajo de la carga límite: fuera del RSIF (art. 2.3.c).".into(),
                    )),
                    _ => Some((
                        Semaforo::Naranja,
                        "Aire-agua compacta: circuito primario compacto con secundario de agua; si supera la carga límite va con la memoria de la IF-20 (RSIF art. 2.5): ingeniería lo añade.".into(),
                    )),
                };
            }
        }
    }
    // Nº de sistemas PCI (cambia la tarifa de la EICI)
    if v.e.disciplina == Disciplina::Pci {
        let n = [
            v.e.pci_bie,
            v.e.pci_deteccion,
            v.e.presion_diferencial,
            v.e.pci_campana,
            v.e.pci_humos,
        ]
        .iter()
        .filter(|x| **x)
        .count();
        v.e.instalaciones_pci = u32::try_from(n.max(1)).unwrap_or(1);
    }
    // El programa decide el documento
    let mut e = v.expediente();
    let exigido = match e.disciplina {
        Disciplina::Pci => e.documento_pci().map(|(d, _)| d),
        Disciplina::Rite => e.documento_exigido().flatten(),
    };
    if let Some(d) = exigido
        && d != v.e.documento
    {
        v.e.documento = d;
        if d == Documento::Proyecto {
            v.e.visitas_obra = baremo.visitas_proyecto;
        }
        v.e.justificar_rite = v.e.justificar_rite_por_defecto();
        e = v.expediente();
    }
    v.e.pci_inspeccionable = !e.inspeccion_memoria().is_empty();
    e.pci_inspeccionable = v.e.pci_inspeccionable;
    e.repercutir = true;

    let mut r = ppto_legalizacion::sencillo(baremo, &e, v.tipo);
    if let Some((sem, m)) = nota_rsif {
        r.semaforo = r.semaforo.max(sem);
        r.motivos.retain(|x| !x.contains("gas refrigerante"));
        r.motivos.push(m);
    }
    let sin_baremo = v.baremos.vigente(v.anio).is_none();
    if sin_baremo {
        r.semaforo = Semaforo::Rojo;
        r.motivos.insert(
            0,
            "No hay baremo de honorarios (legalizacion.json): el precio no incluye horas. Cree la plantilla y ajústela en modo experto."
                .into(),
        );
    }
    ui.add_space(8.0);
    let (marca, color, que) = match r.semaforo {
        Semaforo::Verde => ("●", Color32::from_rgb(80, 175, 110), "Se puede ofertar"),
        Semaforo::Naranja => (
            "●",
            Color32::from_rgb(230, 150, 60),
            "Se puede ofertar, pero queda marcada para revisión",
        ),
        Semaforo::Rojo => (
            "●",
            Color32::from_rgb(200, 80, 70),
            "Consultar con ingeniería antes de ofertar",
        ),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(marca).size(22.0).color(color));
        ui.label(RichText::new(que).strong().color(color));
    });
    ui.label(RichText::new(&r.frase).size(15.0));
    for m in &r.motivos {
        ui.label(RichText::new(format!("• {m}")).small().color(color));
    }
    if let Some((m, error)) = &v.mensaje {
        let col = if *error {
            Color32::from_rgb(220, 80, 60)
        } else {
            Color32::from_rgb(80, 175, 110)
        };
        ui.label(RichText::new(m).color(col));
    }
    if sin_baremo && v.ruta.is_some() && ui.button("Crear plantilla de baremo (valores de ejemplo)").clicked() {
        v.crear_plantilla();
    }
    ui.add_space(6.0);
    let codigo = ppto_legalizacion::codigo_partida(e.disciplina);
    let rotulo = if p.conceptos.contains_key(&codigo) {
        format!("Sustituir la partida {codigo} en la oferta")
    } else {
        format!("Poner la legalización en la oferta ({codigo})")
    };
    if ui
        .add_enabled(!sin_baremo && r.semaforo != Semaforo::Rojo, egui::Button::new(rotulo))
        .on_disabled_hover_text("En rojo: consulte con ingeniería (o pase a modo experto)")
        .clicked()
    {
        crear = Some((e.disciplina, calcular(baremo, &e)));
    }
    crear
}

/// Nueva, modificación de un expediente registrado o existente sin legalizar.
fn estado_instalacion(ui: &mut egui::Ui, e: &mut Expediente) {
    ui.vertical(|ui| {
        if ui.radio(!e.existente && !e.modificacion, "Nueva").clicked() {
            e.existente = false;
            e.modificacion = false;
        }
        if ui
            .radio(
                e.modificacion && !e.existente,
                "Modificación o ampliación de una ya registrada (tenga a mano el nº de expediente)",
            )
            .clicked()
        {
            e.existente = false;
            e.modificacion = true;
        }
        if ui
            .radio(e.existente, "Ya existía sin legalizar (regularización)")
            .clicked()
        {
            e.existente = true;
            e.modificacion = false;
        }
    });
}
