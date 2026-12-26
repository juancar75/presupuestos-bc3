// SPDX-License-Identifier: GPL-3.0-or-later
//! **Trabajo en equipo** en la misma obra (carpeta de red): al guardar, si un
//! compañero guardó antes, se juntan sus cambios con los míos
//! ([`ppto_core::fusion`]); lo que tocamos los dos distinto se elige aquí.
//! Mientras se trabaja, se avisa cuando otro guarda.

use super::*;
use ppto_core::fusion::{self, Conflicto};

/// Lo que se juntó al guardar.
#[derive(Debug, Clone)]
pub(super) struct Juntado {
    /// Quién guardó antes y su revisión («Ana · R5»).
    pub otro: String,
    pub del_otro: usize,
    pub conflictos: Vec<Conflicto>,
    /// Datos de la obra (GG, BI…) que cambiamos los dos.
    pub datos_en_choque: Vec<String>,
}

/// Valor de un conflicto en pocas palabras.
pub(super) fn breve(v: &Option<serde_json::Value>) -> String {
    use serde_json::Value;
    match v {
        None => "(borrado)".into(),
        Some(Value::String(s)) => {
            let s = s.replace('\n', " ");
            if s.chars().count() > 60 {
                format!("«{}…»", s.chars().take(60).collect::<String>())
            } else {
                format!("«{s}»")
            }
        }
        Some(Value::Null) => "(nada)".into(),
        Some(Value::Bool(b)) => if *b { "sí" } else { "no" }.into(),
        Some(Value::Number(n)) => n.to_string().replace('.', ","),
        Some(Value::Array(_) | Value::Object(_)) => "(otra versión)".into(),
    }
}

impl Aplicacion {
    /// Junta lo mío con la última revisión de un compañero si guardó después
    /// de que yo abriera. Devuelve lo que hay que guardar y lo juntado.
    #[allow(clippy::type_complexity)]
    pub(super) fn juntar_con_companeros(
        &self,
        a: &Almacen,
        pid: i64,
    ) -> ppto_db::Resultado<Option<(Presupuesto, BTreeMap<String, String>, Juntado)>> {
        let conocida = self
            .revisiones
            .iter()
            .filter(|r| r.presupuesto_id == pid)
            .map(|r| r.id)
            .max();
        let (Some(conocida), Some(base)) = (conocida, self.revision_actual) else {
            return Ok(None);
        };
        let Some(ultima) = a
            .listar_revisiones()?
            .into_iter()
            .filter(|r| r.presupuesto_id == pid && r.id > conocida)
            .max_by_key(|r| r.id)
        else {
            return Ok(None);
        };
        let base_p = a.cargar_revision(base)?;
        let suyo = a.cargar_revision(ultima.id)?;
        let Ok(f) = fusion::fusionar(&base_p, &self.p, &suyo) else {
            return Ok(None);
        };
        let (datos, choques) =
            fusion::fusionar_mapa(&a.datos_obra(base)?, &self.datos_obra(), &a.datos_obra(ultima.id)?);
        Ok(Some((
            f.presupuesto,
            datos,
            Juntado {
                otro: format!("{} · {}", ultima.autor, ultima.etiqueta),
                del_otro: f.del_otro,
                conflictos: f.conflictos,
                datos_en_choque: choques,
            },
        )))
    }

    /// Mira (una vez por minuto) si un compañero ha guardado la obra abierta.
    pub(super) fn vigilar_companeros(&mut self) {
        let (Some(ruta), Some(pid)) = (self.fichero.clone(), self.presupuesto_id) else {
            return;
        };
        let conocida = self.revisiones.iter().map(|r| r.id).max().unwrap_or(0);
        let Ok(revs) = Almacen::abrir(&ruta).and_then(|a| a.listar_revisiones()) else {
            return;
        };
        if let Some(r) = revs
            .iter()
            .filter(|r| r.presupuesto_id == pid && r.id > conocida.max(self.avisada_rev))
            .max_by_key(|r| r.id)
        {
            self.avisada_rev = r.id;
            self.info(format!(
                "{} ha guardado la revisión {} de esta obra. Al guardar usted, se juntan sus cambios con los suyos.",
                r.autor, r.etiqueta
            ));
        }
    }

    /// Lleva la ficha a la partida o recurso del conflicto.
    fn ir_a_codigo(&mut self, cod: &str) {
        if let Some(padre) = self
            .p
            .conceptos
            .values()
            .find(|c| c.descomposicion.iter().any(|l| l.hijo == cod))
            .map(|c| c.codigo.clone())
        {
            self.aplicar(vec![Accion::Seleccionar(padre, cod.to_owned())]);
        }
    }

    pub(super) fn ventana_juntado(&mut self, ctx: &egui::Context) {
        let Some(j) = self.juntado.clone() else { return };
        let otro = j.otro.split(" · ").next().unwrap_or("el compañero").to_owned();
        let mut cerrar = false;
        let mut usar: Option<usize> = None;
        let mut quedar: Option<usize> = None;
        egui::Window::new("Cambios de compañeros juntados")
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(format!(
                    "{} guardó antes que usted ({}). Se han juntado sus cambios ({} conceptos) con los suyos.",
                    otro, j.otro, j.del_otro
                ));
                if !j.datos_en_choque.is_empty() {
                    ui.label(format!(
                        "Datos de la obra que cambiasteis los dos (se queda lo de usted): {}.",
                        j.datos_en_choque.join(", ")
                    ));
                }
                if j.conflictos.is_empty() {
                    ui.label(RichText::new("No habéis tocado lo mismo: no hay nada que elegir.").strong());
                } else {
                    ui.label(
                        RichText::new(format!(
                            "Habéis cambiado lo mismo de forma distinta en {} sitios. Se ha quedado lo de usted; elija en cada uno:",
                            j.conflictos.len()
                        ))
                        .strong(),
                    );
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        egui::Grid::new("conflictos_equipo").striped(true).show(ui, |ui| {
                            ui.label(RichText::new("Dónde").weak());
                            ui.label(RichText::new("Lo de usted").weak());
                            ui.label(RichText::new(format!("De {otro}")).weak());
                            ui.label("");
                            ui.end_row();
                            for (i, c) in j.conflictos.iter().enumerate() {
                                let r = ui.link(c.donde());
                                if r.clicked()
                                    && let Some(cod) = c.concepto()
                                {
                                    self.ir_a_codigo(cod);
                                }
                                ui.label(breve(&c.mio));
                                ui.label(breve(&c.suyo));
                                ui.horizontal(|ui| {
                                    if ui.button(format!("Usar el de {otro}")).clicked() {
                                        usar = Some(i);
                                    }
                                    if ui.button("Dejar el mío").clicked() {
                                        quedar = Some(i);
                                    }
                                });
                                ui.end_row();
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                if ui.button("Cerrar").clicked() {
                    cerrar = true;
                }
            });
        if let Some(i) = usar {
            let c = j.conflictos[i].clone();
            match fusion::usar_suyo(&self.p, &c) {
                Ok(p) => {
                    self.p = p;
                    self.cambios = true;
                    self.recalcular();
                }
                Err(e) => self.error(format!("No se pudo usar el de {otro}: {e}")),
            }
            quedar = Some(i);
        }
        if let Some(i) = quedar
            && let Some(jj) = self.juntado.as_mut()
        {
            jj.conflictos.remove(i);
        }
        if cerrar {
            self.juntado = None;
        }
    }
}
