// SPDX-License-Identifier: GPL-3.0-or-later
//! Ficha de la partida: texto, descompuesto, medición, coste y venta.

use super::*;

/// Ancho aproximado de las columnas fijas del descompuesto (código, ud,
/// tipo, cantidad, precio, importe y botones) más los espacios.
const ANCHO_FIJO_DESCOMPUESTO: f32 = 720.0;

/// Tipos a los que se puede cambiar un recurso.
const TIPOS_RECURSO: [Naturaleza; 5] = [
    Naturaleza::ManoObra,
    Naturaleza::Material,
    Naturaleza::Maquinaria,
    Naturaleza::Subcontrata,
    Naturaleza::Otros,
];

/// Desplegable «Coste … Venta …» de la ficha: se queda como lo deja el
/// usuario en todas las partidas y al volver a abrir el programa.
pub(super) struct DesplegableCoste {
    pub abierto: bool,
    /// `None` en las pruebas: no se escribe nada en el disco.
    ruta: Option<PathBuf>,
}

impl DesplegableCoste {
    pub fn sin_disco() -> Self {
        Self {
            abierto: true,
            ruta: None,
        }
    }

    pub fn en_disco() -> Self {
        Self::en(super::pdf::carpeta_config().map(|c| c.join("desplegable-coste.txt")))
    }

    pub fn en(ruta: Option<PathBuf>) -> Self {
        let guardado = ruta.as_ref().and_then(|r| std::fs::read_to_string(r).ok());
        Self {
            abierto: guardado.is_none_or(|t| t.trim() != "cerrado"),
            ruta,
        }
    }

    pub fn alternar(&mut self) {
        self.abierto = !self.abierto;
        if let Some(r) = &self.ruta {
            let _ = r.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(r, if self.abierto { "abierto" } else { "cerrado" });
        }
    }
}

impl Aplicacion {
    pub(super) fn pestana_partida(&mut self, ui: &mut Ui, acciones: &mut Vec<Accion>) {
        let Some((padre, hijo)) = self.sel.clone() else {
            ui.label("Selecciona una partida en el árbol de la izquierda.");
            return;
        };
        let Some(c) = self.p.conceptos.get(&hijo).cloned() else {
            return;
        };
        let dec = self.p.decimales;
        let linea_cap = self
            .calc
            .lineas
            .get(&padre)
            .and_then(|v| v.iter().find(|l| l.hijo == hijo))
            .cloned();

        let padre_es_capitulo = self
            .p
            .conceptos
            .get(&padre)
            .is_some_and(|p| p.naturaleza == Naturaleza::Capitulo);
        ui.horizontal(|ui| {
            let orden = self.orden_partidas();
            let pos = orden.iter().position(|x| x.0 == padre && x.1 == hijo);
            if ui
                .add_enabled(pos.is_some_and(|i| i > 0), egui::Button::new("< Anterior"))
                .on_hover_text("Ctrl+↑")
                .clicked()
            {
                acciones.push(Accion::Navegar(-1));
            }
            if ui
                .add_enabled(
                    pos.is_none_or(|i| i + 1 < orden.len()),
                    egui::Button::new("Siguiente >"),
                )
                .on_hover_text("Ctrl+↓ (pulse Intro antes para confirmar el precio)")
                .clicked()
            {
                acciones.push(Accion::Navegar(1));
            }
            if ui
                .button("Siguiente sin precio >>")
                .on_hover_text("Ctrl+Mayús+↓ (Ctrl+Mayús+↑: la anterior sin precio)")
                .clicked()
            {
                acciones.push(Accion::SiguienteSinPrecio);
            }
            if c.naturaleza == Naturaleza::Partida
                && c.descomposicion.is_empty()
                && c.precio.is_zero()
                && ui
                    .button(RichText::new("🔍 Buscar en la base").strong())
                    .on_hover_text(
                        "Las partidas de la base que mejor encajan con esta (verde, naranja o rojo); \
                         asígnela o compóngala con varias. Ctrl+B abre la base buscándola.",
                    )
                    .clicked()
            {
                acciones.push(Accion::BuscarEnBase(hijo.clone()));
            }
            // Excluir o incluir es cosa de las partidas de capítulo
            if c.naturaleza == Naturaleza::Partida && padre_es_capitulo {
                let mut ex = c.excluida;
                if ui
                    .checkbox(&mut ex, RichText::new("Excluida").strong())
                    .on_hover_text(
                        "Fuera de la oferta: conserva medición y descompuesto, pero no suma en el capítulo                          y en el PDF y el Excel sale «EXCLUIDO» en lugar del importe",
                    )
                    .changed()
                {
                    acciones.push(Accion::Excluir(hijo.clone(), ex));
                }
                let mut inc = c.incluida;
                if ui
                    .checkbox(&mut inc, RichText::new("Incluida").strong())
                    .on_hover_text(
                        "Incluida en otra partida: conserva medición y descompuesto, pero no suma en el capítulo y en el PDF y el Excel sale «INCLUIDO» en lugar del importe",
                    )
                    .changed()
                {
                    acciones.push(Accion::Incluir(hijo.clone(), inc));
                }
            }
            if let Some(i) = pos {
                let sin = orden
                    .iter()
                    .filter(|(_, h)| {
                        !self.p.conceptos.get(h).is_some_and(|c| c.fuera_de_importe())
                            && self.calc.precios.get(h).is_none_or(|p| p.is_zero())
                    })
                    .count();
                ui.label(RichText::new(format!("{} de {} · {sin} sin precio", i + 1, orden.len())).weak());
            }
        });
        self.ruta_partida(ui, &padre, &hijo, acciones);
        ui.horizontal(|ui| {
            campo_codigo(ui, &c.codigo, acciones);
            let mut unidad = c.unidad.clone();
            if ui
                .add(egui::TextEdit::singleline(&mut unidad).desired_width(40.0))
                .on_hover_text("Unidad")
                .changed()
            {
                acciones.push(Accion::Unidad(c.codigo.clone(), unidad));
            }
            let mut resumen = c.resumen.clone();
            // Hasta el borde de la ventana
            let ancho = (ui.available_width() - 8.0).clamp(240.0, 1400.0);
            if ui
                .add(egui::TextEdit::singleline(&mut resumen).desired_width(ancho))
                .changed()
            {
                acciones.push(Accion::Resumen(c.codigo.clone(), resumen));
            }
        });
        if !padre_es_capitulo && (c.naturaleza.es_basico() || c.naturaleza == Naturaleza::Partida) {
            ui.horizontal(|ui| {
                ui.label("Naturaleza:");
                combo_naturaleza(ui, &c, ui.visuals().dark_mode, acciones);
                if let Some(n) = c.clase {
                    ui.label(
                        RichText::new(format!(
                            "Compuesto de {}: su precio es la suma de su descompuesto",
                            nombre_naturaleza(n).to_lowercase()
                        ))
                        .weak(),
                    );
                }
            });
        }
        if let Some(l) = &linea_cap {
            ui.label(
                RichText::new(format!(
                    "Cantidad {} {}   ·   Precio {} €/{}   ·   Importe {} €",
                    cant(l.cantidad, dec.medicion),
                    c.unidad,
                    eur(l.precio),
                    c.unidad,
                    eur(l.importe)
                ))
                .size(15.0),
            );
            self.coste_y_venta(ui, &hijo, &c.unidad, l, acciones);
        }
        ui.add_space(6.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::CollapsingHeader::new(RichText::new("Texto descriptivo").strong())
                .id_salt(("texto", &hijo))
                .default_open(true)
                .show(ui, |ui| {
                    let mut texto = c.texto.clone().unwrap_or_default();
                    let r = ui.add(
                        egui::TextEdit::multiline(&mut texto)
                            .desired_width(f32::INFINITY)
                            .desired_rows(3)
                            .hint_text("Descripción completa de la partida (texto largo)"),
                    );
                    if r.changed() {
                        acciones.push(Accion::Texto(c.codigo.clone(), texto));
                    }
                });
            ui.add_space(6.0);
            if c.naturaleza == Naturaleza::Partida && padre_es_capitulo {
                self.panel_memoria(ui, &c, acciones);
                ui.add_space(4.0);
            }
            let y_zona = ui.cursor().top();
            ui.label(RichText::new("Precio descompuesto").strong());
            if let Some(lineas) = self.calc.lineas.get(&hijo).cloned() {
                // La columna Resumen se lleva el ancho que sobra de la ventana
                let ancho_resumen = (ui.available_width() - ANCHO_FIJO_DESCOMPUESTO).clamp(160.0, 1000.0);
                let letras = (ancho_resumen / 7.0) as usize;
                let elegidas = self.lineas_elegidas(&hijo);
                let mut clic: Option<(String, egui::Modifiers)> = None;
                let mut menu: Option<u8> = None;
                let con_tarifa = self.fabricantes_con_tarifa();
                let mut abrir: Option<(String, Option<String>)> = None;
                let mut soltar: Option<(ArrastreLineas, Option<String>)> = None;
                egui::Grid::new("descompuesto")
                    .striped(true)
                    .num_columns(8)
                    .show(ui, |ui| {
                        for t in ["Código", "Ud", "Resumen", "Tipo", "Cantidad", "Precio", "Importe", ""] {
                            ui.label(RichText::new(t).weak());
                        }
                        ui.end_row();
                        for l in &lineas {
                            let h = &self.p.conceptos[&l.hijo];
                            let y0 = ui.cursor().top();
                            // Código: clic elige la línea; Mayús+clic un bloque, Ctrl+clic sueltas
                            let marcada = elegidas.contains(&l.hijo);
                            ui.horizontal(|ui| {
                                let r = ui
                                    .add(
                                        egui::Button::selectable(marcada, &h.codigo)
                                            .sense(egui::Sense::click_and_drag()),
                                    )
                                    .on_hover_text(
                                        "Clic: elegir la línea · Doble clic: entrar en ella · Mayús+clic: elegir un bloque · \
                                         Ctrl+clic: añadir o quitar\n\
                                         Arrastrar: mover la línea (o las elegidas) a otro sitio o a otra partida del árbol\n\
                                         Ctrl+C copia las elegidas, Ctrl+V las pega en otra partida, Supr las quita\n\
                                         Botón derecho: más opciones",
                                    );
                                // Arrastrar: la línea, o todas las elegidas si es una de ellas
                                let movidas: Vec<String> = if marcada {
                                    lineas
                                        .iter()
                                        .map(|x| x.hijo.clone())
                                        .filter(|x| elegidas.contains(x))
                                        .collect()
                                } else {
                                    vec![l.hijo.clone()]
                                };
                                r.dnd_set_drag_payload(ArrastreLineas {
                                    origen: hijo.clone(),
                                    lineas: movidas,
                                });
                                if r.dragged() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                }
                                // Soltar encima: delante de esta línea
                                if let Some(a) = r.dnd_release_payload::<ArrastreLineas>() {
                                    soltar = Some(((*a).clone(), Some(l.hijo.clone())));
                                } else if r
                                    .dnd_hover_payload::<ArrastreLineas>()
                                    .is_some_and(|a| !a.lineas.contains(&l.hijo))
                                {
                                    ui.painter().hline(
                                        r.rect.x_range(),
                                        r.rect.top() - 2.0,
                                        egui::Stroke::new(2.0, Color32::from_rgb(90, 150, 230)),
                                    );
                                }
                                if r.clicked() {
                                    clic = Some((l.hijo.clone(), ui.input(|i| i.modifiers)));
                                }
                                // Doble clic: entrar en la línea (también en un recurso,
                                // para descomponerlo como en Presto)
                                if r.double_clicked() && h.naturaleza != Naturaleza::Porcentaje {
                                    acciones.push(Accion::Seleccionar(hijo.clone(), l.hijo.clone()));
                                }
                                r.context_menu(|ui| {
                                    if !marcada {
                                        clic = Some((l.hijo.clone(), egui::Modifiers::NONE));
                                    }
                                    let n = if marcada { elegidas.len() } else { 1 };
                                    super::arbol::editar_codigo(ui, r.id.with("codigo"), &l.hijo, acciones);
                                    if ui
                                        .button(format!("Sustituir {} en todo el presupuesto por…", l.hijo))
                                        .clicked()
                                    {
                                        acciones.push(Accion::PedirSustituir(l.hijo.clone()));
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button(format!("Copiar {n} líneas (Ctrl+C)")).clicked() {
                                        menu = Some(1);
                                        ui.close();
                                    }
                                    if ui.button(format!("Copiar {n} líneas a varias partidas…")).clicked() {
                                        menu = Some(2);
                                        ui.close();
                                    }
                                    if ui.button(format!("Guardar {n} líneas como kit…")).clicked() {
                                        menu = Some(4);
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button(format!("Quitar {n} líneas (Supr)")).clicked() {
                                        menu = Some(3);
                                        ui.close();
                                    }
                                });
                                if h.naturaleza != Naturaleza::Porcentaje
                                    && ui
                                        .small_button("→")
                                        .on_hover_text(if h.naturaleza == Naturaleza::Partida {
                                            "Entrar para ver o editar su descompuesto (doble clic, Alt+↓)"
                                        } else {
                                            "Entrar en el recurso (doble clic, Alt+↓): si se le añaden líneas pasa a \
                                             ser compuesto, como en Presto"
                                        })
                                        .clicked()
                                {
                                    acciones.push(Accion::Seleccionar(hijo.clone(), l.hijo.clone()));
                                }
                            });
                            // Unidad y resumen editables en los recursos (una subpartida
                            // se edita entrando en ella).
                            let editable = h.naturaleza != Naturaleza::Partida;
                            let campo_resumen = |ui: &mut Ui, acciones: &mut Vec<Accion>| {
                                if editable {
                                    let mut r = h.resumen.clone();
                                    if ui
                                        .add_sized(
                                            [ancho_resumen, 20.0],
                                            egui::TextEdit::singleline(&mut r).hint_text("escriba el resumen…"),
                                        )
                                        .on_hover_text(&h.resumen)
                                        .changed()
                                    {
                                        acciones.push(Accion::Resumen(h.codigo.clone(), r));
                                    }
                                } else {
                                    ui.add_sized(
                                        [ancho_resumen, 20.0],
                                        egui::Label::new(corto(&h.resumen, letras)).truncate(),
                                    )
                                    .on_hover_text(&h.resumen);
                                }
                            };
                            if editable {
                                let mut u = h.unidad.clone();
                                if ui
                                    .add(egui::TextEdit::singleline(&mut u).desired_width(34.0))
                                    .on_hover_text("Unidad")
                                    .changed()
                                {
                                    acciones.push(Accion::Unidad(h.codigo.clone(), u));
                                }
                            } else {
                                ui.label(&h.unidad);
                            }
                            match &h.tarifa {
                                // Material de tarifa: PVP y descuento a la vista (en el BC3
                                // sale a PVP con su línea «Descuento …»).
                                Some(t) => {
                                    let k = self.p.clave_aplicada(t);
                                    let d = self.p.texto_descuento(&k).replace('.', ",");
                                    ui.vertical(|ui| {
                                        campo_resumen(ui, acciones);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "PVP {} € − {} % {}",
                                                    num(t.pvp, dec.precio),
                                                    if d.is_empty() { "0".into() } else { d },
                                                    k
                                                ))
                                                .small()
                                                .weak(),
                                            );
                                            let r = Presupuesto::referencia_tarifa(h);
                                            if con_tarifa
                                                .contains(&ppto_biblioteca::carpeta::nombre_carpeta(&t.fabricante))
                                                && ui
                                                    .small_button("🖹")
                                                    .on_hover_text(match &r {
                                                        Some(r) => format!(
                                                            "Abrir la tarifa de {} en la página de {r}",
                                                            t.fabricante
                                                        ),
                                                        None => format!("Abrir la tarifa vigente de {}", t.fabricante),
                                                    })
                                                    .clicked()
                                            {
                                                abrir = Some((t.fabricante.clone(), r));
                                            }
                                        });
                                    });
                                }
                                None => campo_resumen(ui, acciones),
                            }
                            let oscuro = ui.visuals().dark_mode;
                            if h.naturaleza.es_basico() || h.naturaleza == Naturaleza::Partida {
                                combo_naturaleza(ui, h, oscuro, acciones);
                            } else {
                                ui.label(
                                    RichText::new(nombre_naturaleza(h.naturaleza))
                                        .color(color_naturaleza(h.naturaleza, oscuro)),
                                );
                            }
                            if let Some(v) = self.edicion.decimal(
                                ui,
                                &format!("r|{hijo}|{}", l.hijo),
                                l.cantidad,
                                dec.rendimiento,
                                ANCHO_NUM,
                            ) {
                                acciones.push(Accion::Rendimiento(hijo.clone(), l.hijo.clone(), v));
                            }
                            if h.naturaleza.es_basico() {
                                if let Some(v) =
                                    self.edicion
                                        .decimal(ui, &format!("p|{}", l.hijo), l.precio, dec.precio, ANCHO_NUM)
                                {
                                    acciones.push(Accion::Precio(l.hijo.clone(), v));
                                }
                            } else {
                                let nota = if h.naturaleza == Naturaleza::Porcentaje {
                                    " (base)"
                                } else {
                                    ""
                                };
                                ui.label(format!("{}{nota}", eur(l.precio)));
                            }
                            ui.label(eur(l.importe));
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button("+")
                                    .on_hover_text("Insertar una línea encima de esta (F5)")
                                    .clicked()
                                {
                                    acciones.push(Accion::Insertar(
                                        TipoAlta::Linea { padre: hijo.clone() },
                                        l.hijo.clone(),
                                    ));
                                }
                                if ui
                                    .small_button("📋")
                                    .on_hover_text("Copiar la línea para pegarla en otra partida")
                                    .clicked()
                                {
                                    acciones.push(Accion::CopiarLinea(hijo.clone(), l.hijo.clone()));
                                }
                                if ui.small_button("^").on_hover_text("Subir").clicked() {
                                    acciones.push(Accion::Mover(hijo.clone(), l.hijo.clone(), true));
                                }
                                if ui.small_button("v").on_hover_text("Bajar").clicked() {
                                    acciones.push(Accion::Mover(hijo.clone(), l.hijo.clone(), false));
                                }
                                if ui
                                    .small_button("x")
                                    .on_hover_text("Quitar la línea (el recurso sigue en la obra)")
                                    .clicked()
                                {
                                    acciones.push(Accion::QuitarLinea(hijo.clone(), l.hijo.clone(), false));
                                }
                            });
                            // F5 con el ratón en esta fila: línea nueva encima
                            let y1 = ui.min_rect().bottom();
                            if ui.rect_contains_pointer(egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), y0..=y1)) {
                                self.f5.replace(Some(Accion::Insertar(
                                    TipoAlta::Linea { padre: hijo.clone() },
                                    l.hijo.clone(),
                                )));
                            }
                            ui.end_row();
                        }
                        // Soltar en la fila final: al final del descompuesto
                        let fin = ui.label(RichText::new("  ⤓").weak()).on_hover_text("Suelte aquí para llevarlas al final");
                        if let Some(a) = fin.dnd_release_payload::<ArrastreLineas>() {
                            soltar = Some(((*a).clone(), None));
                        } else if fin.dnd_hover_payload::<ArrastreLineas>().is_some() {
                            ui.painter().hline(
                                fin.rect.x_range(),
                                fin.rect.top() - 2.0,
                                egui::Stroke::new(2.0, Color32::from_rgb(90, 150, 230)),
                            );
                        }
                        for _ in 0..4 {
                            ui.label("");
                        }
                        ui.label(RichText::new("Precio").strong());
                        ui.label(
                            RichText::new(eur(self.calc.precios.get(&hijo).copied().unwrap_or_default())).strong(),
                        );
                        ui.end_row();
                    });
                if let Some((f, r)) = abrir {
                    self.abrir_tarifa(f, r);
                }
                if let Some((a, antes)) = soltar
                    && let Some(x) = trasladar_lineas(&a.origen, &a.lineas, &hijo, antes.as_deref())
                {
                    acciones.push(x);
                }
                if let Some((x, m)) = clic {
                    self.clic_linea(&hijo, &x, m);
                }
                match menu {
                    Some(1) => {
                        self.copiar_lineas(&hijo);
                    }
                    Some(2) => self.abrir_copiar_a(&hijo),
                    Some(4) => self.abrir_guardar_kit(&hijo),
                    Some(3) => {
                        for x in self.lineas_elegidas(&hijo) {
                            acciones.push(Accion::QuitarLinea(hijo.clone(), x, false));
                        }
                    }
                    _ => {}
                }
                ui.horizontal(|ui| {
                    if ui
                        .button("+ Añadir línea…")
                        .on_hover_text(
                            "Ctrl+L o Insert. Busca en la obra, en las tarifas de la biblioteca y en las de \
                             subcontrata; ↑/↓ para elegir e Intro para añadir.",
                        )
                        .clicked()
                    {
                        acciones.push(Accion::Alta(TipoAlta::Linea { padre: hijo.clone() }));
                    }
                    if ui
                        .small_button("Copiar descompuesto anterior")
                        .on_hover_text("Ctrl+D: añade las líneas de la partida anterior que tenga descompuesto")
                        .clicked()
                    {
                        acciones.push(Accion::CopiarDescompuestoAnterior);
                    }
                    self.boton_pegar_linea(ui, &hijo, acciones);
                });
            } else if c.naturaleza == Naturaleza::Partida {
                ui.horizontal(|ui| {
                    ui.label("Precio directo (sin descomponer):");
                    if let Some(v) = self
                        .edicion
                        .decimal(ui, &format!("pd|{hijo}"), c.precio, dec.precio, ANCHO_NUM)
                    {
                        acciones.push(Accion::Precio(hijo.clone(), v));
                    }
                    ui.label(RichText::new(format!("€/{}", c.unidad)).weak());
                });
                ui.label(RichText::new("O descompóngala:").weak());
                ui.horizontal(|ui| {
                    if ui
                        .button("+ Añadir línea…")
                        .on_hover_text(
                            "Ctrl+L o Insert. Busca en la obra, en las tarifas de la biblioteca y en las de \
                             subcontrata; ↑/↓ para elegir e Intro para añadir.",
                        )
                        .clicked()
                    {
                        acciones.push(Accion::Alta(TipoAlta::Linea { padre: hijo.clone() }));
                    }
                    if ui
                        .small_button("Copiar descompuesto anterior")
                        .on_hover_text("Ctrl+D: añade las líneas de la partida anterior que tenga descompuesto")
                        .clicked()
                    {
                        acciones.push(Accion::CopiarDescompuestoAnterior);
                    }
                    self.boton_pegar_linea(ui, &hijo, acciones);
                });
            } else if c.naturaleza.es_basico() {
                ui.horizontal(|ui| {
                    ui.label("Precio del recurso:");
                    if c.tarifa.is_some() {
                        ui.label(eur(c.precio));
                        ui.label(RichText::new("(de tarifa)").weak());
                    } else if let Some(v) =
                        self.edicion
                            .decimal(ui, &format!("pr|{hijo}"), c.precio, dec.precio, ANCHO_NUM)
                    {
                        acciones.push(Accion::Precio(hijo.clone(), v));
                    }
                    ui.label(RichText::new(format!("€/{}", c.unidad)).weak());
                });
                ui.label(
                    RichText::new(
                        "Si le añade líneas pasa a ser compuesto (como un precio auxiliar de Presto): conserva su \
                         tipo y su precio será la suma de lo que lleve dentro. Se deshace con Ctrl+Z.",
                    )
                    .weak(),
                );
                ui.horizontal(|ui| {
                    if ui
                        .button("+ Añadir línea…")
                        .on_hover_text("Ctrl+L o Insert: lo convierte en compuesto")
                        .clicked()
                    {
                        acciones.push(Accion::Alta(TipoAlta::Linea { padre: hijo.clone() }));
                    }
                    self.boton_pegar_linea(ui, &hijo, acciones);
                });
            } else {
                ui.label(RichText::new("Este concepto no se descompone.").weak());
            }
            if c.naturaleza == Naturaleza::Partida {
                // Soltar aquí un concepto arrastrado desde Bases de precios
                let zona = egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), y_zona..=ui.cursor().top() + 4.0);
                self.soltar_de_base(ui, zona, &hijo, acciones);
            }

            ui.add_space(12.0);
            if !padre_es_capitulo {
                // Subpartida: su cantidad es el rendimiento dentro de la partida superior
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Cantidad en {padre}:")).strong());
                    if let Some(l) = &linea_cap
                        && let Some(v) = self.edicion.decimal(
                            ui,
                            &format!("q|{padre}|{hijo}"),
                            l.cantidad,
                            dec.rendimiento,
                            ANCHO_NUM,
                        )
                    {
                        acciones.push(Accion::Rendimiento(padre.clone(), hijo.clone(), v));
                    }
                    ui.label(RichText::new(&c.unidad).weak());
                });
                for a in &self.avisos {
                    ui.label(RichText::new(a.to_string()).color(Color32::from_rgb(220, 150, 40)));
                }
                return;
            }
            ui.label(RichText::new(format!("Medición en {}", padre)).strong());
            let clave = (padre.clone(), hijo.clone());
            match self.p.mediciones.get(&clave).cloned() {
                Some(m) => self.hoja_medicion(ui, &padre, &hijo, &c.unidad, m, acciones),
                None => {
                    ui.horizontal(|ui| {
                        ui.label("Cantidad sin hoja de medición:");
                        if let Some(l) = &linea_cap
                            && let Some(v) = self.edicion.decimal(
                                ui,
                                &format!("q|{padre}|{hijo}"),
                                l.cantidad,
                                dec.medicion,
                                ANCHO_NUM,
                            )
                        {
                            acciones.push(Accion::Rendimiento(padre.clone(), hijo.clone(), v));
                        }
                        if ui.button("Crear hoja de medición").clicked() {
                            let q = linea_cap.as_ref().map(|l| l.cantidad).unwrap_or(Decimal::ONE);
                            let m = Medicion::new(vec![LineaMedicion::normal("", Some(q), None, None, None)]);
                            acciones.push(Accion::Medicion(padre.clone(), hijo.clone(), m));
                        }
                    });
                }
            }
            for a in &self.avisos {
                ui.label(RichText::new(a.to_string()).color(Color32::from_rgb(220, 150, 40)));
            }
        });
    }

    /// «Pegar …» la línea copiada con 📋 en otra partida.
    fn boton_pegar_linea(&self, ui: &mut Ui, destino: &str, acciones: &mut Vec<Accion>) {
        if let Some((origen, h)) = &self.linea_copiada
            && origen != destino
            && self.p.conceptos.contains_key(origen)
            && let Some(c) = self.p.conceptos.get(h)
            && ui
                .button(format!("Pegar {h} {}", corto(&c.resumen, 40)))
                .on_hover_text(format!(
                    "Añade {h} a esta partida con la cantidad que tenía en {origen}"
                ))
                .clicked()
        {
            acciones.push(Accion::Copiar(origen.clone(), h.clone(), destino.to_owned()));
        }
    }

    pub(super) fn hoja_medicion(
        &mut self,
        ui: &mut Ui,
        padre: &str,
        hijo: &str,
        unidad: &str,
        m: Medicion,
        acciones: &mut Vec<Accion>,
    ) {
        let dec = self.p.decimales;
        let res = m.calcular(&dec, unidad);
        let parciales = res.as_ref().map(|r| r.parciales.clone()).unwrap_or_default();
        let mut nueva = m.clone();
        let mut cambio = false;
        let mut quitar = None;
        // El comentario se lleva el ancho que sobra de la ventana
        let ancho_comentario = (ui.available_width() - 640.0).clamp(160.0, 700.0);
        egui::Grid::new("medicion").striped(true).num_columns(8).show(ui, |ui| {
            for t in [
                "Comentario",
                "Uds",
                "Longitud",
                "Anchura",
                "Altura",
                "Fórmula",
                "Parcial",
                "",
            ] {
                let r = ui.label(RichText::new(t).weak());
                if t == "Fórmula" {
                    r.on_hover_text("p.ej. a*b*c — variables: a=uds, b=longitud, c=anchura, d=altura, p=π");
                }
            }
            ui.end_row();
            for (i, l) in nueva.lineas.iter_mut().enumerate() {
                // Celda con búfer: un TextEdit sobre una copia que se rehace en
                // cada fotograma perdía lo tecleado y no dejaba escribir.
                if let Some(com) =
                    self.edicion
                        .texto_izq(ui, &format!("m|{padre}|{hijo}|{i}|c"), &l.comentario, ancho_comentario)
                {
                    l.comentario = com;
                    cambio = true;
                }
                let subtotal = matches!(l.tipo, TipoLinea::SubtotalParcial | TipoLinea::SubtotalAcumulado);
                if subtotal {
                    for _ in 0..5 {
                        ui.label("");
                    }
                } else {
                    let campos: [(&str, &mut Option<Decimal>, u32); 4] = [
                        ("u", &mut l.unidades, dec.dimensiones),
                        ("l", &mut l.longitud, dec.dimensiones),
                        ("a", &mut l.anchura, dec.dimensiones),
                        ("h", &mut l.altura, dec.dimensiones),
                    ];
                    for (k, v, d) in campos {
                        if let Some(n) = self
                            .edicion
                            .opcional(ui, &format!("m|{padre}|{hijo}|{i}|{k}"), *v, d, 70.0)
                        {
                            *v = n;
                            cambio = true;
                        }
                    }
                    let f = l.formula.clone().unwrap_or_default();
                    if let Some(f) = self
                        .edicion
                        .texto_izq(ui, &format!("m|{padre}|{hijo}|{i}|f"), &f, 110.0)
                    {
                        let nueva_f = (!f.is_empty()).then_some(f);
                        if nueva_f != l.formula {
                            l.tipo = if nueva_f.is_some() {
                                TipoLinea::Formula
                            } else {
                                TipoLinea::Normal
                            };
                            l.formula = nueva_f;
                            cambio = true;
                        }
                    }
                }
                let parcial = parciales.get(i).copied().unwrap_or_default();
                let txt = RichText::new(cant(parcial, dec.medicion));
                ui.label(if subtotal { txt.italics() } else { txt });
                if ui.small_button("✖").on_hover_text("Quitar línea").clicked() {
                    quitar = Some(i);
                }
                ui.end_row();
            }
            for _ in 0..5 {
                ui.label("");
            }
            ui.label(RichText::new("Total").strong());
            let total = res.as_ref().map(|r| r.total).unwrap_or_default();
            ui.label(RichText::new(format!("{} {unidad}", cant(total, dec.medicion))).strong());
            ui.end_row();
        });
        if let Err(e) = &res {
            ui.label(RichText::new(e.to_string()).color(Color32::from_rgb(220, 80, 60)));
        }
        ui.horizontal(|ui| {
            if ui.button("+ Añadir línea").clicked() {
                nueva
                    .lineas
                    .push(LineaMedicion::normal("", Some(Decimal::ONE), None, None, None));
                cambio = true;
            }
            if ui.button("+ Subtotal").clicked() {
                nueva.lineas.push(LineaMedicion::subtotal("Subtotal"));
                cambio = true;
            }
        });
        if let Some(i) = quitar {
            nueva.lineas.remove(i);
            cambio = true;
        }
        if cambio {
            acciones.push(Accion::Medicion(padre.to_owned(), hijo.to_owned(), nueva));
        }
    }

    /// Coste y venta de la partida seleccionada, paso a paso: coste directo
    /// (por naturaleza) → costes indirectos → PEM → GG → BI → venta.
    pub(super) fn coste_y_venta(
        &mut self,
        ui: &mut Ui,
        hijo: &str,
        unidad: &str,
        l: &LineaValorada,
        acciones: &mut Vec<Accion>,
    ) {
        let d = self.p.decimales.importe;
        let q = l.cantidad;
        let coste = self.calc.precios.get(hijo).copied().unwrap_or_default();
        let Some(concepto) = self.p.conceptos.get(hijo).cloned() else {
            return;
        };
        let margen_propio = concepto.margen;
        let fija = concepto.venta_fija;
        let v = venta::venta_concepto(l.precio, &concepto, self.gg, self.bi, d);
        let imp = |x: Decimal| ppto_core::redondear(x * q, d);
        let (mut mo, mut mat, mut sub, mut maq, mut otr) = (
            Decimal::ZERO,
            Decimal::ZERO,
            Decimal::ZERO,
            Decimal::ZERO,
            Decimal::ZERO,
        );
        for lv in self.calc.lineas.get(hijo).into_iter().flatten() {
            match lv.naturaleza {
                Naturaleza::ManoObra => mo += lv.importe,
                Naturaleza::Material => mat += lv.importe,
                Naturaleza::Subcontrata => sub += lv.importe,
                Naturaleza::Maquinaria => maq += lv.importe,
                _ => otr += lv.importe,
            }
        }
        let abierto = self.desplegable_coste.abierto;
        let r = egui::CollapsingHeader::new(RichText::new(format!(
            "Coste {} €/{unidad}  →  Venta {} €/{unidad}   ·   Importe venta {} €",
            eur(coste),
            eur(v.venta),
            eur(imp(v.venta))
        )))
        .id_salt(("coste_venta", hijo))
        .default_open(abierto)
        .open(Some(abierto))
        .show(ui, |ui| {
            egui::Grid::new(("cv", hijo))
                .striped(true)
                .num_columns(3)
                .min_col_width(110.0)
                .show(ui, |ui| {
                    ui.label(RichText::new("Concepto").weak());
                    ui.label(RichText::new(format!("€/{unidad}")).weak());
                    ui.label(RichText::new(format!("× {} = €", cant(q, self.p.decimales.medicion))).weak());
                    ui.end_row();
                    let fila = |ui: &mut Ui, t: String, u: Decimal, fuerte: bool| {
                        let (a, b, c) = (RichText::new(t), RichText::new(eur(u)), RichText::new(eur(imp(u))));
                        if fuerte {
                            ui.label(a.strong());
                            ui.label(b.strong());
                            ui.label(c.strong());
                        } else {
                            ui.label(a);
                            ui.label(b);
                            ui.label(c);
                        }
                        ui.end_row();
                    };
                    for (t, x) in [
                        ("   Mano de obra", mo),
                        ("   Material", mat),
                        ("   Subcontrata", sub),
                        ("   Maquinaria", maq),
                        ("   Otros y medios auxiliares", otr),
                    ] {
                        if !x.is_zero() {
                            fila(ui, t.into(), x, false);
                        }
                    }
                    fila(ui, "Coste directo".into(), coste, true);
                    if l.precio != coste {
                        fila(
                            ui,
                            format!("+ Costes indirectos {} %", num(self.p.costes_indirectos, 2)),
                            l.precio - coste,
                            false,
                        );
                        fila(ui, "= Precio de ejecución material".into(), l.precio, true);
                    }
                    match v.margen_propio {
                        _ if v.bloqueada => fila(ui, "+ Hasta la venta bloqueada 🔒".into(), v.margen, false),
                        Some(m) => fila(
                            ui,
                            format!("+ Sobrecoste de esta partida {} %", num(m, 2)),
                            v.margen,
                            false,
                        ),
                        None => {
                            fila(
                                ui,
                                format!("+ Gastos generales {} %", num(self.gg, 2)),
                                v.gastos_generales,
                                false,
                            );
                            fila(
                                ui,
                                format!("+ Beneficio industrial {} %", num(self.bi, 2)),
                                v.beneficio_industrial,
                                false,
                            );
                        }
                    }
                    fila(ui, "= VENTA (sin IVA)".into(), v.venta, true);
                });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sobrecoste de esta partida %").strong());
                // Relleno con el de la obra; si se escribe otro, la partida tiene el suyo
                let general = self.gg + self.bi;
                let mostrado = margen_propio.unwrap_or(general);
                if let Some(n) = self.edicion.decimal(ui, &format!("margen|{hijo}"), mostrado, 2, 60.0) {
                    let nuevo = (n != general).then_some(n);
                    if nuevo != margen_propio {
                        acciones.push(Accion::Margen(hijo.to_owned(), nuevo));
                    }
                }
                if margen_propio.is_some() {
                    ui.label(RichText::new("propio").strong());
                    if ui
                        .small_button(format!("Volver al de la obra ({} %)", num(general, 2)))
                        .clicked()
                    {
                        acciones.push(Accion::Margen(hijo.to_owned(), None));
                    }
                } else {
                    ui.label(RichText::new("el de la obra (se cambia en «Resumen y venta»)").weak());
                }
                if fija.is_some() {
                    ui.label(RichText::new("(no se usa: la venta está bloqueada)").weak());
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Venta bloqueada €/{unidad}")).strong());
                if let Some(n) = self.edicion.opcional(ui, &format!("venta_fija|{hijo}"), fija, 2, 80.0) {
                    acciones.push(Accion::VentaFija(hijo.to_owned(), n));
                }
                match fija {
                    Some(_) => {
                        ui.label(RichText::new("🔒 bloqueada").strong());
                        if ui.small_button("Desbloquear").clicked() {
                            acciones.push(Accion::VentaFija(hijo.to_owned(), None));
                        }
                    }
                    None => {
                        if ui
                            .small_button(format!("🔒 Bloquear en {} €", eur(v.venta)))
                            .on_hover_text("La partida se venderá siempre a este precio aunque cambie su coste")
                            .clicked()
                        {
                            acciones.push(Accion::VentaFija(hijo.to_owned(), Some(v.venta)));
                        }
                    }
                }
            });
            let (sc, mv) = sobrecoste_y_margen(imp(coste), imp(v.venta));
            let ganancia = imp(v.venta) - imp(coste);
            let texto = RichText::new(format!(
                "Sobrecoste {} %   ·   Margen sobre venta {} %   ·   {} {} € en esta partida",
                sc.map(|x| num(x, 2)).unwrap_or_else(|| "—".into()),
                mv.map(|x| num(x, 2)).unwrap_or_else(|| "—".into()),
                if ganancia < Decimal::ZERO { "Pierdes" } else { "Ganas" },
                eur(ganancia.abs())
            ))
            .strong();
            if ganancia < Decimal::ZERO {
                ui.label(texto.color(Color32::from_rgb(220, 80, 60)));
            } else {
                ui.label(texto);
            }
        });
        if r.header_response.clicked() {
            self.desplegable_coste.alternar();
            ui.ctx().request_repaint();
        }
    }

    /// Tabla de todas las partidas con su coste y su venta.
    pub(super) fn tabla_coste_venta(&mut self, ui: &mut Ui) {
        let d = self.p.decimales.importe;
        let mut ir: Option<(String, String)> = None;
        let (mut tc, mut tv) = (Decimal::ZERO, Decimal::ZERO);
        egui::ScrollArea::both()
            .max_height(420.0)
            .id_salt("tabla_cv")
            .show(ui, |ui| {
                egui::Grid::new("tabla_cv_grid")
                    .striped(true)
                    .num_columns(11)
                    .show(ui, |ui| {
                        for t in [
                            "Capítulo",
                            "Código",
                            "Resumen",
                            "Cantidad",
                            "Ud",
                            "Coste €/ud",
                            "Sobrecoste %",
                            "Venta €/ud",
                            "Margen s/venta %",
                            "Importe coste",
                            "Importe venta",
                        ] {
                            ui.label(RichText::new(t).strong());
                        }
                        ui.end_row();
                        for (cap, hijo) in self.orden_partidas() {
                            let Some(l) = self
                                .calc
                                .lineas
                                .get(&cap)
                                .and_then(|v| v.iter().find(|l| l.hijo == hijo))
                            else {
                                continue;
                            };
                            let Some(c) = self.p.conceptos.get(&hijo) else { continue };
                            let coste = self.calc.precios.get(&hijo).copied().unwrap_or_default();
                            let v = venta::venta_concepto(l.precio, c, self.gg, self.bi, d);
                            let ic = ppto_core::redondear(coste * l.cantidad, d);
                            let iv = ppto_core::redondear(v.venta * l.cantidad, d);
                            tc += ic;
                            tv += iv;
                            ui.label(&cap);
                            if ui
                                .link(&hijo)
                                .on_hover_text("Ver el desglose de esta partida")
                                .clicked()
                            {
                                ir = Some((cap.clone(), hijo.clone()));
                            }
                            ui.label(corto(&c.resumen, 48));
                            ui.label(cant(l.cantidad, self.p.decimales.medicion));
                            ui.label(&c.unidad);
                            ui.label(eur(coste));
                            let (sc, mv) = sobrecoste_y_margen(ic, iv);
                            let pct = |x: Option<Decimal>| x.map(|x| num(x, 2)).unwrap_or_else(|| "—".into());
                            if c.margen.is_some() {
                                ui.label(RichText::new(pct(sc)).strong())
                                    .on_hover_text("Sobrecoste propio de esta partida");
                            } else {
                                ui.label(RichText::new(pct(sc)).weak()).on_hover_text("El de la obra");
                            }
                            if v.bloqueada {
                                ui.label(RichText::new(format!("🔒 {}", eur(v.venta))).strong())
                                    .on_hover_text("Venta bloqueada");
                            } else {
                                ui.label(eur(v.venta));
                            }
                            if iv < ic {
                                ui.label(RichText::new(pct(mv)).color(Color32::from_rgb(220, 80, 60)));
                            } else {
                                ui.label(pct(mv));
                            }
                            ui.label(eur(ic));
                            ui.label(eur(iv));
                            ui.end_row();
                        }
                        let (sc, mv) = sobrecoste_y_margen(tc, tv);
                        let pct = |x: Option<Decimal>| x.map(|x| num(x, 2)).unwrap_or_else(|| "—".into());
                        ui.label("");
                        ui.label("");
                        ui.label(RichText::new("Total de la obra").strong());
                        for _ in 0..3 {
                            ui.label("");
                        }
                        ui.label(RichText::new(pct(sc)).strong());
                        ui.label("");
                        ui.label(RichText::new(pct(mv)).strong());
                        ui.label(RichText::new(eur(tc)).strong());
                        ui.label(RichText::new(eur(tv)).strong());
                        ui.end_row();
                    });
            });
        ui.label(
            RichText::new(
                "Sobrecoste = (venta − coste) / coste. Margen sobre venta = (venta − coste) / venta. Sobrecoste en negrita: propio de la partida; en gris: el de la obra.",
            )
            .weak(),
        );
        if let Some((cap, hijo)) = ir {
            self.sel = Some((cap, hijo));
            self.pestana = Pestana::Partida;
        }
    }

    pub(super) fn etiqueta_partida(&self, codigo: &str) -> String {
        match self.p.conceptos.get(codigo) {
            Some(c) => format!("{} — {}", c.codigo, corto(&c.resumen, 40)),
            None => codigo.to_owned(),
        }
    }

    /// Zona del descompuesto que recibe un concepto arrastrado desde la
    /// ventana Bases de precios: se copia a la obra (con su descompuesto y
    /// descuentos) y entra como línea con cantidad 1.
    fn soltar_de_base(&self, ui: &Ui, zona: egui::Rect, partida: &str, acciones: &mut Vec<Accion>) {
        use super::bases::ArrastreBase;
        let Some(a) = egui::DragAndDrop::payload::<ArrastreBase>(ui.ctx()) else {
            return;
        };
        let encima = ui.rect_contains_pointer(zona);
        let color = Color32::from_rgb(90, 150, 230);
        ui.painter().rect_stroke(
            zona.expand(2.0),
            4.0,
            egui::Stroke::new(if encima { 2.5 } else { 1.0 }, color),
            egui::StrokeKind::Outside,
        );
        if encima {
            ui.painter().text(
                zona.right_top() + egui::vec2(-6.0, 2.0),
                egui::Align2::RIGHT_TOP,
                format!("Soltar: añadir {} a {partida}", a.codigo),
                egui::FontId::proportional(13.0),
                color,
            );
            if ui.input(|i| i.pointer.any_released())
                && let Some(a) = egui::DragAndDrop::take_payload::<ArrastreBase>(ui.ctx())
            {
                acciones.push(Accion::CopiarDeBase {
                    origen: std::sync::Arc::clone(&a.origen),
                    nombre: a.nombre.clone(),
                    codigos: vec![a.codigo.clone()],
                    partida: Some(partida.to_owned()),
                    con_partidas: true,
                });
            }
        }
    }

    /// Ruta de lo abierto (Obra › Capítulo › Partida › Compuesto): cada nivel
    /// se abre con un clic; ⬆ sube uno (Alt+↑ o Retroceso).
    fn ruta_partida(&self, ui: &mut Ui, padre: &str, hijo: &str, acciones: &mut Vec<Accion>) {
        let mut ruta = self.p.ruta(padre);
        ruta.push(hijo.to_owned());
        ui.horizontal_wrapped(|ui| {
            if ui
                .small_button("⬆")
                .on_hover_text("Subir un nivel (Alt+↑ o Retroceso). Alt+↓ entra en la línea elegida.")
                .clicked()
            {
                acciones.push(Accion::Subir);
            }
            for (i, c) in ruta.iter().enumerate() {
                if i > 0 {
                    ui.label(RichText::new("›").weak());
                }
                let k = self.p.conceptos.get(c);
                let resumen = k.map(|k| k.resumen.clone()).unwrap_or_default();
                if i + 1 == ruta.len() {
                    ui.label(RichText::new(c).strong()).on_hover_text(&resumen);
                    continue;
                }
                if ui.link(RichText::new(c).small()).on_hover_text(&resumen).clicked() {
                    if k.is_some_and(|k| k.naturaleza == Naturaleza::Capitulo) {
                        acciones.push(Accion::IrCapitulo(c.clone()));
                    } else if i > 0 {
                        acciones.push(Accion::Seleccionar(ruta[i - 1].clone(), c.clone()));
                    }
                }
            }
        });
    }
}

/// Desplegable de naturaleza de una línea o del concepto abierto: recursos
/// (mano de obra, material…) y partida. Un compuesto se ve con su tipo.
fn combo_naturaleza(ui: &mut Ui, c: &ppto_core::Concepto, oscuro: bool, acciones: &mut Vec<Accion>) {
    let vista = c.clase.unwrap_or(c.naturaleza);
    let mut n = vista;
    let texto = if c.clase.is_some() {
        format!("{} ▸", nombre_naturaleza(vista))
    } else {
        nombre_naturaleza(vista).to_owned()
    };
    egui::ComboBox::from_id_salt(("tipo", &c.codigo))
        .selected_text(RichText::new(texto).color(color_naturaleza(vista, oscuro)))
        .width(110.0)
        .show_ui(ui, |ui| {
            for x in TIPOS_RECURSO.into_iter().chain([Naturaleza::Partida]) {
                ui.selectable_value(&mut n, x, nombre_naturaleza(x));
            }
        })
        .response
        .on_hover_text(
            "Naturaleza. Si está en otras partidas, cambia en todas. Un compuesto (▸) conserva su \
             descompuesto; una partida sin descompuesto pasa a recurso con su precio.",
        );
    if n != vista {
        acciones.push(Accion::Naturaleza(c.codigo.clone(), n));
    }
}

/// Id del campo del código de la partida abierta.
pub(super) fn id_campo_codigo(codigo: &str) -> egui::Id {
    egui::Id::new(("campo_codigo_partida", codigo))
}

/// El código se escribe aquí mismo: Intro (o salir del campo) lo cambia en
/// todo el presupuesto; Esc lo deja como estaba.
pub(super) fn campo_codigo(ui: &mut Ui, codigo: &str, acciones: &mut Vec<Accion>) {
    let id = id_campo_codigo(codigo);
    let id_txt = id.with("texto");
    let mut cod = ui
        .data_mut(|d| d.get_temp::<String>(id_txt))
        .unwrap_or_else(|| codigo.to_owned());
    let t = ui
        .add(
            egui::TextEdit::singleline(&mut cod)
                .id(id)
                .font(egui::FontId::proportional(16.0))
                .desired_width(110.0),
        )
        .on_hover_text(
            "Código: escriba el nuevo y pulse Intro. Cambia en todo el presupuesto (Ctrl+Z deshace); Esc lo deja como estaba.",
        );
    if t.lost_focus() {
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let nuevo = cod.trim();
        if !esc && !nuevo.is_empty() && nuevo != codigo {
            acciones.push(Accion::Renombrar(codigo.to_owned(), nuevo.to_owned()));
        }
        ui.data_mut(|d| d.remove::<String>(id_txt));
    } else if t.has_focus() {
        ui.data_mut(|d| d.insert_temp(id_txt, cod));
    }
}
