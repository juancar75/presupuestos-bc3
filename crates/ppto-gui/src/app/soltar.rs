// SPDX-License-Identifier: GPL-3.0-or-later
//! Abrir una obra **soltando el fichero** sobre la ventana, como en Presto:
//! una obra `.sqlite`, un `.bc3` o el Excel de un ciego. Si la obra abierta
//! tiene cambios sin guardar, antes pregunta. Una obra o un BC3 soltado
//! sobre una obra con contenido se puede **añadir** a ella (sus capítulos
//! pasan al final, como al pegar entre obras) o abrir como obra nueva.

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
                Some(Soltado::Obra | Soltado::Bc3) if self.obra_con_contenido() => {
                    "Suelte para añadirlo a esta obra o abrirlo aparte"
                }
                Some(Soltado::Obra) => "Suelte para abrir la obra",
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
        if matches!(tipo_soltado(&ruta), Some(Soltado::Obra | Soltado::Bc3)) && self.obra_con_contenido() {
            self.soltado_elegir = Some(ruta);
        } else if self.cambios && !self.es_ejemplo {
            self.soltado_pendiente = Some(ruta);
        } else {
            self.abrir_soltado(ruta);
        }
    }

    /// Hay una obra propia abierta con algo dentro (no la de ejemplo ni una vacía).
    pub(super) fn obra_con_contenido(&self) -> bool {
        !self.es_ejemplo
            && self
                .p
                .conceptos
                .get(&self.p.raiz)
                .is_some_and(|r| !r.descomposicion.is_empty())
    }

    /// Lee la obra (`.sqlite`, última revisión) o el BC3 sin tocar la abierta.
    fn leer_para_anadir(ruta: &Path) -> Result<Presupuesto, String> {
        match tipo_soltado(ruta) {
            Some(Soltado::Bc3) => ppto_bc3::importar_fichero(ruta)
                .map(|i| i.presupuesto)
                .map_err(|e| e.to_string()),
            Some(Soltado::Obra) => (|| -> ppto_db::Resultado<Option<Presupuesto>> {
                let a = Almacen::abrir(ruta)?;
                match a.listar_revisiones()?.last() {
                    Some(r) => Ok(Some(a.cargar_revision(r.id)?)),
                    None => Ok(None),
                }
            })()
            .map_err(|e| e.to_string())
            .and_then(|p| p.ok_or_else(|| "la obra no tiene ninguna revisión guardada".to_owned())),
            _ => Err("solo se añaden obras (.sqlite) o BC3".to_owned()),
        }
    }

    /// Añade a la obra abierta los capítulos (y partidas sueltas) de otra obra
    /// o de un BC3, al final, como al pegar entre obras: lo igual se reutiliza,
    /// lo que choca entra con código nuevo y los recursos usan los precios de
    /// esta obra. Se deshace de una vez con Ctrl+Z.
    pub(super) fn anadir_obra(&mut self, ruta: &Path) -> bool {
        let nombre = ruta
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let otra = match Self::leer_para_anadir(ruta) {
            Ok(p) => p,
            Err(e) => {
                self.error(format!("No se pudo añadir {nombre}: {e}"));
                return false;
            }
        };
        let hijos: Vec<String> = otra
            .conceptos
            .get(&otra.raiz)
            .map(|r| r.descomposicion.iter().map(|l| l.hijo.clone()).collect())
            .unwrap_or_default();
        if hijos.is_empty() {
            self.error(format!("{nombre} no tiene capítulos ni partidas que añadir."));
            return false;
        }
        match ppto_core::fragmento::copiar(&otra, &otra.raiz, &hijos) {
            Ok(mut f) => {
                if f.obra.is_empty() {
                    f.obra = nombre;
                }
                let raiz = self.p.raiz.clone();
                let antes = self.p.conceptos.len();
                self.aplicar(vec![Accion::PegarFragmento(Box::new(f), raiz)]);
                self.p.conceptos.len() > antes
            }
            Err(e) => {
                self.error(format!("No se pudo añadir {nombre}: {e}"));
                false
            }
        }
    }

    /// Ventana «¿añadir a esta obra o abrir aparte?».
    pub(super) fn ventana_soltado_elegir(&mut self, ctx: &egui::Context) {
        let Some(ruta) = self.soltado_elegir.clone() else {
            return;
        };
        let nombre = ruta
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut eleccion = None;
        egui::Window::new("¿Añadir o abrir?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(format!("¿Qué hago con «{nombre}»?"));
                ui.horizontal(|ui| {
                    if ui
                        .button("➕ Añadir a esta obra")
                        .on_hover_text(
                            "Sus capítulos pasan al final de esta obra. Lo igual se reutiliza; lo que choca entra con código nuevo (_1); los recursos usan los precios de esta obra. Ctrl+Z lo deshace.",
                        )
                        .clicked()
                    {
                        eleccion = Some(1);
                    }
                    if ui.button("Abrir como obra aparte").clicked() {
                        eleccion = Some(2);
                    }
                    if ui.button("Cancelar").clicked() {
                        eleccion = Some(0);
                    }
                });
            });
        match eleccion {
            Some(1) => {
                self.soltado_elegir = None;
                self.anadir_obra(&ruta);
            }
            Some(2) => {
                self.soltado_elegir = None;
                if self.cambios {
                    self.soltado_pendiente = Some(ruta);
                } else {
                    self.abrir_soltado(ruta);
                }
            }
            Some(_) => self.soltado_elegir = None,
            None => {}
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
