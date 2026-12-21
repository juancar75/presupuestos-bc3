// SPDX-License-Identifier: GPL-3.0-or-later
//! Abrir una obra **soltando el fichero** sobre la ventana, como en Presto:
//! una obra `.sqlite`, un `.bc3` o el Excel de un ciego. Si la obra abierta
//! tiene cambios sin guardar, antes pregunta.

use super::*;
use std::path::{Path, PathBuf};

/// Qué se hace con un fichero según su extensión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Soltado {
    Obra,
    Bc3,
    Ciego,
}

pub(super) fn tipo_soltado(ruta: &Path) -> Option<Soltado> {
    let ext = ruta.extension()?.to_string_lossy().to_lowercase();
    match ext.as_str() {
        "sqlite" | "db" => Some(Soltado::Obra),
        "bc3" => Some(Soltado::Bc3),
        "xlsx" | "xls" => Some(Soltado::Ciego),
        _ => None,
    }
}

impl Aplicacion {
    /// Recoge los ficheros soltados sobre la ventana y marca la zona mientras
    /// se arrastran por encima.
    pub(super) fn recoger_soltados(&mut self, ctx: &egui::Context) {
        let (encima, soltados): (Vec<PathBuf>, Vec<PathBuf>) = ctx.input(|i| {
            (
                i.raw.hovered_files.iter().filter_map(|f| f.path.clone()).collect(),
                i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect(),
            )
        });
        if !encima.is_empty() {
            let pantalla = ctx.content_rect();
            let pintor = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("soltar")));
            pintor.rect_filled(pantalla, 0.0, Color32::from_black_alpha(150));
            let texto = match encima.first().and_then(|r| tipo_soltado(r)) {
                Some(Soltado::Obra) => "Suelte para abrir la obra",
                Some(Soltado::Bc3) if self.hay_obra_abierta() => "Suelte para añadir el BC3 a esta obra",
                Some(Soltado::Bc3) => "Suelte para abrir el BC3 como obra nueva",
                Some(Soltado::Ciego) => "Suelte para importar el ciego (Excel de Presto)",
                None => "Solo se abren obras (.sqlite), BC3 o Excel de un ciego",
            };
            pintor.text(
                pantalla.center(),
                egui::Align2::CENTER_CENTER,
                texto,
                egui::FontId::proportional(24.0),
                Color32::WHITE,
            );
        }
        let Some(ruta) = soltados.into_iter().next() else {
            return;
        };
        if tipo_soltado(&ruta).is_none() {
            self.error(format!(
                "{}: solo se abren obras (.sqlite), BC3 o el Excel de un ciego.",
                ruta.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ));
            return;
        }
        // Un BC3 sobre una obra abierta se añade a ella: no se pierde nada
        let anade = tipo_soltado(&ruta) == Some(Soltado::Bc3) && self.hay_obra_abierta();
        if self.cambios && !self.es_ejemplo && !anade {
            self.soltado_pendiente = Some(ruta);
        } else {
            self.abrir_soltado(ruta);
        }
    }

    pub(super) fn abrir_soltado(&mut self, ruta: PathBuf) {
        match tipo_soltado(&ruta) {
            Some(Soltado::Obra) => self.abrir(ruta),
            Some(Soltado::Bc3) => {
                let _ = self.importar_bc3(ruta);
            }
            Some(Soltado::Ciego) => {
                let _ = self.importar_ciego(ruta);
            }
            None => {}
        }
    }

    /// Ventana «hay cambios sin guardar» antes de abrir lo soltado.
    pub(super) fn ventana_soltado(&mut self, ctx: &egui::Context) {
        let Some(ruta) = self.soltado_pendiente.clone() else {
            return;
        };
        let nombre = ruta
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut eleccion = None;
        egui::Window::new("Abrir lo soltado")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(format!("La obra abierta tiene cambios sin guardar. ¿Abrir «{nombre}»?"));
                ui.horizontal(|ui| {
                    if ui.button("Guardar y abrir").clicked() {
                        eleccion = Some(1);
                    }
                    if ui.button("Abrir sin guardar").clicked() {
                        eleccion = Some(2);
                    }
                    if ui.button("Cancelar").clicked() {
                        eleccion = Some(0);
                    }
                });
            });
        match eleccion {
            Some(1) => {
                self.soltado_pendiente = None;
                self.guardar(false);
                // Si no se guardó (se canceló el diálogo), no se abre
                if !self.cambios {
                    self.abrir_soltado(ruta);
                }
            }
            Some(2) => {
                self.soltado_pendiente = None;
                self.abrir_soltado(ruta);
            }
            Some(_) => self.soltado_pendiente = None,
            None => {}
        }
    }
}
