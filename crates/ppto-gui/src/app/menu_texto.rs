// SPDX-License-Identifier: GPL-3.0-or-later
//! Clic derecho en un campo de texto: Cortar, Copiar, Pegar y Seleccionar
//! todo, como en cualquier programa de Windows (además de Ctrl+X/C/V/A).

use eframe::egui;
use egui::text::{CCursor, CCursorRange};

/// Qué pidió el menú (para las pruebas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Orden {
    Cortar,
    Copiar,
    Pegar,
    Todo,
}

/// Pone el menú de clic derecho al campo `r` (un `TextEdit`) con `largo`
/// caracteres de texto.
pub(super) fn menu_texto(r: &egui::Response, largo: usize) -> Option<Orden> {
    let mut orden = None;
    r.context_menu(|ui| {
        let hay_seleccion = egui::text_edit::TextEditState::load(ui.ctx(), r.id)
            .and_then(|s| s.cursor.char_range())
            .is_some_and(|c| !c.is_empty());
        if ui
            .add_enabled(hay_seleccion, egui::Button::new("Cortar      Ctrl+X"))
            .clicked()
        {
            orden = Some(Orden::Cortar);
        }
        if ui
            .add_enabled(hay_seleccion, egui::Button::new("Copiar      Ctrl+C"))
            .clicked()
        {
            orden = Some(Orden::Copiar);
        }
        if ui.button("Pegar       Ctrl+V").clicked() {
            orden = Some(Orden::Pegar);
        }
        ui.separator();
        if ui.button("Seleccionar todo   Ctrl+A").clicked() {
            orden = Some(Orden::Todo);
        }
        if orden.is_some() {
            ui.close();
        }
    });
    if let Some(o) = orden {
        aplicar(&r.ctx, r.id, largo, o);
    }
    orden
}

/// Devuelve el foco al campo (el clic en el menú se lo quita) y pide al
/// sistema la orden, que llega al campo como si se pulsara el atajo.
pub(super) fn aplicar(ctx: &egui::Context, id: egui::Id, largo: usize, o: Orden) {
    ctx.memory_mut(|m| m.request_focus(id));
    match o {
        Orden::Cortar => ctx.send_viewport_cmd(egui::ViewportCommand::RequestCut),
        Orden::Copiar => ctx.send_viewport_cmd(egui::ViewportCommand::RequestCopy),
        Orden::Pegar => ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste),
        Orden::Todo => {
            let mut s = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
            s.cursor
                .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(largo))));
            s.store(ctx, id);
        }
    }
}
