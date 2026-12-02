// SPDX-License-Identifier: GPL-3.0-or-later
//! Panel **Memoria de obras anteriores** en la partida abierta: las partidas
//! guardadas en la biblioteca más parecidas (por rasgos, código o
//! referencia, unidad y características técnicas), con el precio de hoy y
//! por qué se proponen. «Usar» pega su descompuesto en la partida y el
//! programa lo aprende para la próxima vez.

use super::*;
use ppto_biblioteca::Biblioteca;
use ppto_biblioteca::memoria::Sugerencia;
use ppto_core::emparejar::Nivel;
use std::sync::Arc;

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
        let clave = format!(
            "{}|{}|{}|{}",
            c.codigo,
            c.resumen,
            c.texto.as_deref().unwrap_or(""),
            c.unidad
        );
        if self.memoria.as_ref().is_none_or(|m| m.clave != clave) {
            let bib = Arc::new(self.ruta_biblioteca.as_deref().map(Biblioteca::cargar)?);
            let v = bib.memoria(&c.resumen, c.texto.as_deref().unwrap_or(""), &c.unidad, 6);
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
}
