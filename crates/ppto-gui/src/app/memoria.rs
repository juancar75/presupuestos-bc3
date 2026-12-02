// SPDX-License-Identifier: GPL-3.0-or-later
//! Panel **Memoria de obras anteriores** en la partida abierta: las partidas
//! guardadas en la biblioteca más parecidas (por rasgos, código o
//! referencia, unidad y características técnicas), con el precio de hoy y
//! por qué se proponen. «Usar» pega su descompuesto en la partida y el
//! programa lo aprende para la próxima vez.

use super::*;
use ppto_biblioteca::Biblioteca;
use ppto_biblioteca::memoria::{Significado, Sugerencia, ruta_vectores};
use ppto_core::emparejar::Nivel;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// Búsqueda por significado: modelo cargado, cargándose o descargándose.
#[derive(Default)]
pub(super) struct EstadoSignificado {
    pub(super) listo: Option<Arc<Significado>>,
    cargando: Option<Receiver<Result<Significado, String>>>,
    descarga: Option<Descarga>,
    /// Último fallo (se enseña y no se reintenta solo).
    error: Option<String>,
}

struct Descarga {
    hecho: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
    fin: Receiver<Result<(), String>>,
}

/// Resultado de la memoria para una partida (se recalcula si cambia).
pub(super) struct CacheMemoria {
    clave: String,
    bib: Arc<Biblioteca>,
    pub(super) v: Vec<Sugerencia>,
}

fn color_nivel(n: Nivel) -> Color32 {
    match n {
        Nivel::Seguro => Color32::from_rgb(80, 175, 110),
        Nivel::Dudoso => Color32::from_rgb(230, 150, 60),
        Nivel::Ninguno => Color32::from_rgb(200, 80, 70),
    }
}

impl Aplicacion {
    /// Sugerencias para `c` (con caché por código, resumen, texto y unidad).
    pub(super) fn sugerencias_memoria(&mut self, c: &ppto_core::Concepto) -> Option<&CacheMemoria> {
        let sig = self.significado.listo.clone();
        let clave = format!(
            "{}|{}|{}|{}|{}",
            c.codigo,
            c.resumen,
            c.texto.as_deref().unwrap_or(""),
            c.unidad,
            sig.is_some()
        );
        if self.memoria.as_ref().is_none_or(|m| m.clave != clave) {
            let bib = Arc::new(self.ruta_biblioteca.as_deref().map(Biblioteca::cargar)?);
            let v = bib.memoria_con(
                &c.resumen,
                c.texto.as_deref().unwrap_or(""),
                &c.unidad,
                6,
                sig.as_deref(),
            );
            self.memoria = Some(CacheMemoria { clave, bib, v });
        }
        self.memoria.as_ref()
    }

    /// Panel plegable con las partidas parecidas de otras obras.
    pub(super) fn panel_memoria(&mut self, ui: &mut Ui, c: &ppto_core::Concepto, acciones: &mut Vec<Accion>) {
        if self.ruta_biblioteca.is_none() {
            return;
        }
        let sin_descomponer = c.descomposicion.is_empty();
        egui::CollapsingHeader::new(RichText::new("🧠 Parecidas en obras anteriores").strong())
            .id_salt(("memoria", &c.codigo))
            .default_open(sin_descomponer)
            .show(ui, |ui| {
                self.linea_significado(ui);
                let Some(m) = self.sugerencias_memoria(c) else {
                    return;
                };
                if m.v.is_empty() {
                    ui.label(RichText::new("No hay partidas parecidas en la biblioteca.").weak());
                    return;
                }
                let bib = m.bib.clone();
                let lista = m.v.clone();
                let mut usar = None;
                egui::Grid::new(("memoria_grid", &c.codigo))
                    .striped(true)
                    .num_columns(5)
                    .show(ui, |ui| {
                        for s in &lista {
                            let n = s.nivel();
                            ui.label(
                                RichText::new(format!("● {}%{}", s.puntos, if s.recordada { " ★" } else { "" }))
                                    .color(color_nivel(n)),
                            )
                            .on_hover_text(if s.recordada {
                                "Elegida antes para este mismo texto"
                            } else {
                                "Parecido: datos técnicos, palabras, código o referencia y unidad"
                            });
                            ui.label(RichText::new(&s.codigo).monospace());
                            ui.label(corto(&s.resumen, 60)).on_hover_text(s.motivo());
                            let rango = if s.versiones > 1 && s.minimo != s.maximo {
                                format!("  ({}–{})", eur(s.minimo), eur(s.maximo))
                            } else {
                                String::new()
                            };
                            ui.label(format!("{} €/{}{rango}", eur(s.precio_hoy), s.unidad))
                                .on_hover_text(format!(
                                    "Hoy, con las tarifas vigentes y su descuento. Al guardarla: {} €",
                                    eur(s.precio_guardado)
                                ));
                            let r = ui
                                .add_enabled(sin_descomponer, egui::Button::new("Usar"))
                                .on_hover_text(
                                    "Pega su descompuesto en esta partida (precios de hoy, PVP y descuento a la \\
                                     vista) y lo recuerda para la próxima vez",
                                )
                                .on_disabled_hover_text(
                                    "La partida ya tiene descompuesto: vacíela antes para usar otro",
                                );
                            if r.clicked() {
                                usar = Some(s.codigo.clone());
                            }
                            ui.end_row();
                            // Segunda fila: por qué
                            ui.label("");
                            ui.label("");
                            ui.horizontal_wrapped(|ui| {
                                if let Some(p) = s.significado.filter(|p| *p >= 50) {
                                    ui.label(
                                        RichText::new(format!("≈ significado {p} %"))
                                            .small()
                                            .color(Color32::from_rgb(110, 150, 220)),
                                    )
                                    .on_hover_text("Parecida por lo que dice, aunque use otras palabras");
                                }
                                if !s.coinciden.is_empty() {
                                    ui.label(
                                        RichText::new(format!("✔ {}", s.coinciden.join(", ")))
                                            .small()
                                            .color(Color32::from_rgb(80, 175, 110)),
                                    );
                                }
                                if !s.difieren.is_empty() {
                                    ui.label(
                                        RichText::new(format!("≠ {}", s.difieren.join(", ")))
                                            .small()
                                            .color(Color32::from_rgb(230, 150, 60)),
                                    );
                                }
                                ui.label(RichText::new(format!("{} · {}", s.obra, s.fecha)).small().weak());
                            });
                            ui.label("");
                            ui.label("");
                            ui.end_row();
                        }
                    });
                if let Some(codigo) = usar {
                    self.usar_memoria(&bib, &codigo, c, acciones);
                }
            });
    }

    /// Pega el descompuesto de la partida `codigo` de la biblioteca en `c` y
    /// recuerda la pareja.
    pub(super) fn usar_memoria(
        &mut self,
        bib: &Biblioteca,
        codigo: &str,
        c: &ppto_core::Concepto,
        acciones: &mut Vec<Accion>,
    ) {
        let Some(f) = bib.fragmento_de(codigo) else {
            self.error(format!("La partida {codigo} ya no está en la biblioteca."));
            return;
        };
        acciones.push(Accion::PegarLineas(
            Box::new(f),
            vec![c.codigo.clone()],
            ppto_core::fragmento::SiYaEsta::Sumar,
        ));
        if let Some(r) = self.ruta_biblioteca.clone() {
            let (resumen, unidad) = (c.resumen.clone(), c.unidad.clone());
            if let Err(e) = Biblioteca::modificar(&r, |b| b.recordar_memoria(&resumen, &unidad, codigo)) {
                self.error(format!("No se pudo recordar la elección en la biblioteca: {e}"));
            }
        }
        self.memoria = None;
    }

    /// Recoge lo que haya terminado en segundo plano (carga o descarga del
    /// modelo).
    pub(super) fn recibir_significado(&mut self) {
        if let Some(rx) = &self.significado.cargando
            && let Ok(r) = rx.try_recv()
        {
            self.significado.cargando = None;
            match r {
                Ok(s) => {
                    self.significado.listo = Some(Arc::new(s));
                    self.memoria = None;
                }
                Err(e) => self.significado.error = Some(format!("No se pudo cargar el modelo: {e}")),
            }
        }
        if let Some(d) = &self.significado.descarga
            && let Ok(r) = d.fin.try_recv()
        {
            self.significado.descarga = None;
            match r {
                Ok(()) => {
                    self.significado.error = None;
                    self.cargar_significado();
                }
                Err(e) => self.significado.error = Some(format!("No se pudo descargar el modelo: {e}")),
            }
        }
    }

    /// Carga el modelo y los vectores de la biblioteca en segundo plano (si
    /// está descargado y aún no se cargó).
    pub(super) fn cargar_significado(&mut self) {
        let s = &self.significado;
        if s.listo.is_some() || s.cargando.is_some() || s.descarga.is_some() || s.error.is_some() {
            return;
        }
        let Some(ruta) = self.ruta_biblioteca.clone() else {
            return;
        };
        let carpeta = ppto_semantica::carpeta_modelo(&ruta);
        if !ppto_semantica::hay_modelo(&carpeta) {
            return;
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = ppto_semantica::Modelo::cargar(&carpeta).map(|m| {
                let b = Biblioteca::cargar(&ruta);
                Significado::preparar(Arc::new(m), &b, Some(&ruta_vectores(&ruta)))
            });
            let _ = tx.send(r);
        });
        self.significado.cargando = Some(rx);
    }

    /// Descarga el modelo a `modelos` junto a la biblioteca.
    pub(super) fn descargar_significado(&mut self) {
        let Some(ruta) = self.ruta_biblioteca.clone() else {
            return;
        };
        let carpeta = ppto_semantica::carpeta_modelo(&ruta);
        let hecho = Arc::new(AtomicU64::new(0));
        let total = Arc::new(AtomicU64::new(0));
        let (tx, rx) = channel();
        let (h, t) = (hecho.clone(), total.clone());
        std::thread::spawn(move || {
            let r = ppto_semantica::FICHEROS.iter().try_for_each(|f| {
                let destino = carpeta.join(f);
                if destino.is_file() {
                    return Ok(());
                }
                ppto_actualizar::descargar_fichero(&ppto_semantica::url(f), &destino, &h, &t).map(|_| ())
            });
            let _ = tx.send(r);
        });
        self.significado.error = None;
        self.significado.descarga = Some(Descarga { hecho, total, fin: rx });
    }

    /// Línea de estado de la búsqueda por significado en el panel.
    fn linea_significado(&mut self, ui: &mut Ui) {
        self.recibir_significado();
        self.cargar_significado();
        let s = &self.significado;
        let gris = |t: String| RichText::new(t).small().weak();
        if let Some(sig) = &s.listo {
            ui.label(gris(format!(
                "≈ Búsqueda también por significado ({} partidas con vector)",
                sig.partidas()
            )));
        } else if s.cargando.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(gris(
                    "Cargando la búsqueda por significado… (mientras, por palabras)".into(),
                ));
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        } else if let Some(d) = &s.descarga {
            let (h, t) = (d.hecho.load(Ordering::Relaxed), d.total.load(Ordering::Relaxed));
            let mb = |x: u64| x / (1024 * 1024);
            let mut barra = egui::ProgressBar::new(if t > 0 { (h as f32 / t as f32).min(1.0) } else { 0.0 })
                .text(format!("Descargando el modelo: {} de {} MB", mb(h), mb(t).max(mb(h))));
            if t == 0 {
                barra = barra.animate(true);
            }
            ui.add(barra);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        } else {
            let mut descargar = false;
            ui.horizontal_wrapped(|ui| {
                if let Some(e) = &s.error {
                    ui.label(RichText::new(e).small().color(Color32::from_rgb(200, 80, 70)));
                } else {
                    ui.label(gris("Ahora busca por palabras, códigos y datos técnicos.".into()));
                }
                descargar = ui
                    .small_button("Buscar también por significado…")
                    .on_hover_text(format!(
                        "Descarga una vez el modelo {} (≈500 MB, licencia MIT) a la carpeta «modelos» junto a la \
                         biblioteca. Funciona sin Internet y no envía nada: «llave de bola» encontrará «válvula de \
                         esfera».",
                        ppto_semantica::MODELO
                    ))
                    .clicked();
            });
            if descargar {
                self.descargar_significado();
            }
        }
    }
}
