// SPDX-License-Identifier: GPL-3.0-or-later
//! Edición desde la interfaz (P-014): acciones y pintado sin ventana.
use super::*;
use eframe::egui::{Context, RawInput};
use rust_decimal_macros::dec;

/// Pinta árbol, pestaña Partida y ventana de alta; devuelve las acciones pedidas.
fn pintar(app: &mut Aplicacion) -> Vec<Accion> {
    let ctx = Context::default();
    let mut acciones = Vec::new();
    for _ in 0..2 {
        let mut salida = ctx.run_ui(RawInput::default(), |ui| {
            egui::Panel::left("a").show(ui, |ui| app.arbol(ui, &mut acciones));
            egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_partida(ui, &mut acciones));
            let c = ui.ctx().clone();
            app.ventana_alta(&c, &mut acciones);
        });
        salida.textures_delta.clear();
    }
    acciones
}

#[test]
fn presupuesto_nuevo_completo_desde_la_interfaz() {
    // Mismo caso que el motor: P1 = 0,5 × 20 + 2 × 3,10 + 3 % = 16,69; 12 m → 200,28 €
    let mut app = Aplicacion::sin_ventana();
    app.nuevo_presupuesto();
    assert_eq!(app.calc.pem, Decimal::ZERO);
    pintar(&mut app);
    app.aplicar(vec![Accion::NuevoCapitulo {
        padre: "OBRA".into(),
        codigo: "C01".into(),
        resumen: "Fontanería".into(),
    }]);
    app.aplicar(vec![Accion::NuevaPartida {
        capitulo: "C01".into(),
        codigo: "P1".into(),
        unidad: "m".into(),
        resumen: "Tubería".into(),
    }]);
    assert_eq!(app.sel, Some(("C01".into(), "P1".into())));
    pintar(&mut app);
    let recurso = |codigo: &str, n, precio, q| Accion::NuevoRecurso {
        codigo: codigo.into(),
        unidad: "u".into(),
        resumen: codigo.into(),
        naturaleza: n,
        precio,
        en: "P1".into(),
        cantidad: q,
    };
    app.aplicar(vec![
        recurso("MO1", Naturaleza::ManoObra, dec!(20), dec!(0.5)),
        recurso("MT1", Naturaleza::Material, dec!(3.10), dec!(2)),
        recurso("%MA", Naturaleza::Porcentaje, dec!(0), dec!(3)),
        Accion::Rendimiento("C01".into(), "P1".into(), dec!(12)),
    ]);
    assert_eq!(app.calc.error, None);
    assert_eq!(app.calc.pem, dec!(200.28));
    assert!(app.cambios);
    pintar(&mut app);

    // Un recurso con código ya usado no se cuelga por error en lugar del nuevo
    app.aplicar(vec![recurso("MO1", Naturaleza::Material, dec!(99), dec!(1))]);
    assert!(app.mensaje.as_ref().is_some_and(|(m, e)| *e && m.contains("duplicado")));
    assert_eq!(app.calc.pem, dec!(200.28));
    // Un recurso nuevo que no puede colgarse no se queda huérfano
    app.aplicar(vec![Accion::NuevoRecurso {
        codigo: "MO9".into(),
        unidad: "h".into(),
        resumen: "x".into(),
        naturaleza: Naturaleza::ManoObra,
        precio: dec!(1),
        en: "C01".into(),
        cantidad: dec!(1),
    }]);
    assert!(!app.p.conceptos.contains_key("MO9"));

    // Quitar la partida del árbol: se borra con todo lo que solo usaba ella
    app.aplicar(vec![Accion::QuitarLinea("C01".into(), "P1".into(), true)]);
    assert_eq!(app.calc.pem, Decimal::ZERO);
    assert_eq!(app.sel, None);
    assert!(!app.p.conceptos.contains_key("MO1"));
    pintar(&mut app);
}

#[test]
fn ventana_de_alta_y_lineas_del_descompuesto() {
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::Alta(TipoAlta::Linea { padre: "SR.M2".into() })]);
    assert!(app.alta.as_ref().is_some_and(|a| a.codigo == "R0001"));
    pintar(&mut app);
    assert!(app.alta.is_some(), "la ventana sigue abierta hasta confirmar");
    // Quitar y volver a poner el colector cambia el PEM y lo recupera
    app.aplicar(vec![Accion::QuitarLinea("C01".into(), "SR.COL8".into(), false)]);
    assert_eq!(app.calc.pem, dec!(6276.90));
    app.aplicar(vec![Accion::AnadirLinea("C01".into(), "SR.COL8".into(), dec!(3))]);
    assert_eq!(app.calc.pem, dec!(7005.15));
    // Mover y cambiar unidad
    let antes: Vec<_> = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    app.aplicar(vec![Accion::Mover("SR.M2".into(), antes[1].clone(), true)]);
    assert_eq!(app.p.conceptos["SR.M2"].descomposicion[0].hijo, antes[1]);
    app.aplicar(vec![Accion::Unidad("SR.M2".into(), " m² ".into())]);
    assert_eq!(app.p.conceptos["SR.M2"].unidad, "m²");
    pintar(&mut app);
}

#[test]
fn subpartidas_desde_la_interfaz() {
    // Mismo caso que el motor: AUX2 10,00 → AUX1 23,10 → P1 25,10; 10 m → 251,00 €
    let mut app = Aplicacion::sin_ventana();
    app.nuevo_presupuesto();
    app.aplicar(vec![
        Accion::NuevoCapitulo {
            padre: "OBRA".into(),
            codigo: "C01".into(),
            resumen: "Cap".into(),
        },
        Accion::NuevaPartida {
            capitulo: "C01".into(),
            codigo: "P1".into(),
            unidad: "m".into(),
            resumen: "Partida".into(),
        },
    ]);
    let nuevo = |codigo: &str, n, precio, en: &str, q| Accion::NuevoRecurso {
        codigo: codigo.into(),
        unidad: "ud".into(),
        resumen: codigo.into(),
        naturaleza: n,
        precio,
        en: en.into(),
        cantidad: q,
    };
    app.aplicar(vec![
        nuevo("AUX1", Naturaleza::Partida, dec!(0), "P1", dec!(1)),
        nuevo("MO", Naturaleza::ManoObra, dec!(20), "P1", dec!(0.1)),
    ]);
    // Entrar en la subpartida (clic en su código) y descomponerla
    app.aplicar(vec![Accion::Seleccionar("P1".into(), "AUX1".into())]);
    pintar(&mut app);
    app.aplicar(vec![
        nuevo("AUX2", Naturaleza::Partida, dec!(0), "AUX1", dec!(2)),
        nuevo("MT", Naturaleza::Material, dec!(3.10), "AUX1", dec!(1)),
        Accion::Seleccionar("AUX1".into(), "AUX2".into()),
        Accion::AnadirLinea("AUX2".into(), "MO".into(), dec!(0.5)),
        Accion::Rendimiento("C01".into(), "P1".into(), dec!(10)),
    ]);
    pintar(&mut app);
    assert_eq!(app.calc.error, None);
    assert_eq!(app.calc.precios["AUX1"], dec!(23.10));
    assert_eq!(app.calc.pem, dec!(251.00));
    assert_eq!(app.p.ruta("AUX2"), ["OBRA", "C01", "P1", "AUX1", "AUX2"]);
}

#[test]
fn arrastrar_partida_a_otro_capitulo() {
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::NuevoCapitulo {
        padre: app.p.raiz.clone(),
        codigo: "C02".into(),
        resumen: "Otro".into(),
    }]);
    app.aplicar(vec![Accion::Trasladar(
        "C01".into(),
        "SR.M2".into(),
        "C02".into(),
        None,
    )]);
    assert_eq!(app.calc.pem, dec!(7005.15));
    assert_eq!(
        app.sel,
        Some(("C02".into(), "SR.M2".into())),
        "la selección sigue a la partida"
    );
    assert_eq!(app.calc.lineas["C02"][0].importe, dec!(6276.90));
    pintar(&mut app);
}

#[test]
fn subcapitulos_con_codigo_bajo_su_padre() {
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::Alta(TipoAlta::Capitulo {
        padre: app.p.raiz.clone(),
    })]);
    assert_eq!(app.alta.as_ref().unwrap().codigo, "C02");
    app.aplicar(vec![Accion::Alta(TipoAlta::Capitulo { padre: "C01".into() })]);
    assert_eq!(app.alta.as_ref().unwrap().codigo, "C01.01");
    pintar(&mut app);
}

#[test]
fn precio_directo_de_partida_sin_descomponer() {
    // Como al valorar un ciego: 12 m a 15,50 €/m = 186,00
    let mut app = Aplicacion::sin_ventana();
    app.nuevo_presupuesto();
    app.aplicar(vec![
        Accion::NuevoCapitulo {
            padre: "OBRA".into(),
            codigo: "C01".into(),
            resumen: "Cap".into(),
        },
        Accion::NuevaPartida {
            capitulo: "C01".into(),
            codigo: "P1".into(),
            unidad: "m".into(),
            resumen: "Tubería".into(),
        },
        Accion::Rendimiento("C01".into(), "P1".into(), dec!(12)),
        Accion::Precio("P1".into(), dec!(15.50)),
    ]);
    assert_eq!(app.calc.pem, dec!(186.00));
    pintar(&mut app);
}

#[test]
fn navegar_entre_partidas() {
    // Ejemplo: SR.M2 y SR.COL8 en C01; se añade C02 con P9 sin precio
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![
        Accion::NuevoCapitulo {
            padre: app.p.raiz.clone(),
            codigo: "C02".into(),
            resumen: "Otro".into(),
        },
        Accion::NuevaPartida {
            capitulo: "C02".into(),
            codigo: "P9".into(),
            unidad: "u".into(),
            resumen: "Sin precio".into(),
        },
    ]);
    assert_eq!(
        app.orden_partidas(),
        [
            ("C01".to_owned(), "SR.M2".to_owned()),
            ("C01".into(), "SR.COL8".into()),
            ("C02".into(), "P9".into())
        ]
    );
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    app.aplicar(vec![Accion::Navegar(1)]);
    assert_eq!(app.sel, Some(("C01".into(), "SR.COL8".into())));
    app.aplicar(vec![Accion::Navegar(5)]);
    assert_eq!(app.sel, Some(("C02".into(), "P9".into())), "no se pasa del final");
    app.aplicar(vec![Accion::Navegar(-1)]);
    assert_eq!(app.sel, Some(("C01".into(), "SR.COL8".into())));
    app.aplicar(vec![Accion::SiguienteSinPrecio]);
    assert_eq!(app.sel, Some(("C02".into(), "P9".into())));
    assert!(app.desplazar_arbol);
    pintar(&mut app);
    app.buscar = "colector".into();
    pintar(&mut app);
}

/// Clic real con el ratón en una partida del árbol (regresión: el
/// arrastre no debe anular el clic).
#[test]
fn clic_en_partida_del_arbol() {
    use eframe::egui::{Event, PointerButton, Pos2};
    let mut elegidas = std::collections::BTreeSet::new();
    for y in (60..420).step_by(6) {
        let mut app = Aplicacion::sin_ventana();
        app.sel = None;
        let ctx = Context::default();
        let mut acciones = Vec::new();
        let pos = Pos2::new(90.0, y as f32);
        let boton = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        for e in [
            vec![],
            vec![Event::PointerMoved(pos)],
            vec![boton(true)],
            vec![boton(false)],
            vec![],
        ] {
            let entrada = RawInput {
                events: e,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(entrada, |ui| {
                egui::Panel::left("a")
                    .default_size(330.0)
                    .show(ui, |ui| app.arbol(ui, &mut acciones));
            });
            out.textures_delta.clear();
        }
        for a in acciones {
            if let Accion::Seleccionar(_, h) = a {
                elegidas.insert(h);
            }
        }
    }
    assert_eq!(elegidas.into_iter().collect::<Vec<_>>(), ["SR.COL8", "SR.M2"]);
}

/// Arrastrar con el ratón SR.COL8 encima de SR.M2 la coloca delante.
/// Arrastrar SR.COL8 desde `desde` hasta `hasta` en un árbol con un
/// subcapítulo vacío C01.01; devuelve las acciones.
fn arrastrar_a_subcapitulo(desde: f32, hasta: f32) -> Vec<Accion> {
    use eframe::egui::{Event, PointerButton, Pos2};
    let mut app = Aplicacion::sin_ventana();
    app.p.nuevo_capitulo("C01", "C01.01", "Planta baja").unwrap();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "C02", "Colectores").unwrap();
    app.recalcular();
    let ctx = Context::default();
    let mut acc = Vec::new();
    let boton = |y, pressed| Event::PointerButton {
        pos: Pos2::new(90.0, y),
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let mut eventos = vec![
        vec![],
        vec![Event::PointerMoved(Pos2::new(90.0, desde))],
        vec![boton(desde, true)],
    ];
    for k in 1..=10 {
        eventos.push(vec![Event::PointerMoved(Pos2::new(
            90.0,
            desde + (hasta - desde) * k as f32 / 10.0,
        ))]);
    }
    eventos.push(vec![boton(hasta, false)]);
    eventos.push(vec![]);
    for e in eventos {
        let entrada = RawInput {
            events: e,
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(entrada, |ui| {
            egui::Panel::left("a")
                .default_size(330.0)
                .show(ui, |ui| app.arbol(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
    acc
}

#[test]
fn cortar_y_copiar_a_un_subcapitulo() {
    let mut app = Aplicacion::sin_ventana();
    app.p.nuevo_capitulo("C01", "C01.01", "Planta baja").unwrap();
    app.recalcular();
    // Copiar SR.COL8 (3 ud × 242,75 = 728,25) a C01.01: el PEM pasa de 7.005,15 a 7.733,40
    app.aplicar(vec![
        Accion::Portapapeles(Some(("C01".into(), "SR.COL8".into(), false))),
        Accion::Copiar("C01".into(), "SR.COL8".into(), "C01.01".into()),
    ]);
    assert_eq!(app.p.pem().unwrap(), dec!(7733.40));
    assert!(app.portapapeles.is_some(), "copiar deja la partida para pegar otra vez");
    // Cortar SR.M2 y pegar en C01.01: el PEM no cambia y se vacía el portapapeles
    app.aplicar(vec![
        Accion::Portapapeles(Some(("C01".into(), "SR.M2".into(), true))),
        Accion::Trasladar("C01".into(), "SR.M2".into(), "C01.01".into(), None),
    ]);
    assert_eq!(app.p.pem().unwrap(), dec!(7733.40));
    assert!(app.p.mediciones.contains_key(&("C01.01".into(), "SR.M2".into())));
    assert!(app.portapapeles.is_none());
}

#[test]
fn arrastrar_partida_a_un_subcapitulo() {
    // Buscar la y de SR.COL8 (la que, al soltar sin moverse, no traslada nada)
    // y comprobar que alguna posición de soltar la lleva a C01.01.
    let ys: Vec<f32> = (40..500).step_by(4).map(|y| y as f32).collect();
    let desde = ys.iter().copied().find(|&y| {
        arrastrar_a_subcapitulo(y, y + 1.0)
            .iter()
            .any(|a| matches!(a, Accion::Seleccionar(_, h) if h == "SR.COL8"))
    });
    let desde = desde.expect("no se encontró SR.COL8 en el árbol");
    let llega = ys.iter().any(|&h| {
        arrastrar_a_subcapitulo(desde, h)
            .iter()
            .any(|a| matches!(a, Accion::Trasladar(o, x, d, _) if o == "C01" && x == "SR.COL8" && d == "C01.01"))
    });
    assert!(llega, "no se puede soltar una partida en un subcapítulo vacío");
}

/// Clics sucesivos en el árbol (x = 90) con la misma aplicación.
fn clics(ys: &[f32]) -> Vec<Accion> {
    use eframe::egui::{Event, PointerButton, Pos2};
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let mut acc = Vec::new();
    let mut eventos = vec![vec![]];
    for &y in ys {
        let p = Pos2::new(90.0, y);
        let b = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        eventos.extend([
            vec![Event::PointerMoved(p)],
            vec![b(true)],
            vec![b(false)],
            vec![],
            vec![],
        ]);
    }
    for e in eventos {
        let entrada = RawInput {
            events: e,
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(entrada, |ui| {
            egui::Panel::left("a")
                .default_size(330.0)
                .show(ui, |ui| app.arbol(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
    acc
}

#[test]
fn clic_en_el_titulo_contrae_el_capitulo() {
    let elige = |acc: &[Accion]| {
        acc.iter()
            .any(|a| matches!(a, Accion::Seleccionar(_, h) if h == "SR.COL8"))
    };
    let ys: Vec<f32> = (40..500).step_by(4).map(|y| y as f32).collect();
    let y_col8 = ys.iter().copied().find(|&y| elige(&clics(&[y]))).unwrap();
    // Algún clic por encima (el título de C01) oculta SR.COL8, y un segundo
    // clic en el mismo sitio la vuelve a mostrar.
    let titulo = ys
        .iter()
        .copied()
        .filter(|&y| y < y_col8 - 20.0)
        .find(|&y| !elige(&clics(&[y, y_col8])));
    let titulo = titulo.expect("el clic en el título no contrae el capítulo");
    assert!(
        elige(&clics(&[titulo, titulo, y_col8])),
        "un segundo clic debe volver a abrirlo"
    );
}

#[test]
fn poner_titulo_a_un_subcapitulo_pinchando_en_el_campo() {
    use eframe::egui::{Event, Key, PointerButton, Pos2};
    // Capítulo con título (el campo no recibe el foco solo): clic derecho,
    // clic en el campo, borrar, escribir y Enter.
    let mut hecho = false;
    for y in (40..200).step_by(4) {
        let mut app = Aplicacion::sin_ventana();
        app.p.nuevo_capitulo("C01", "C01.01", "Viejo").unwrap();
        app.recalcular();
        let ctx = Context::default();
        let mut acc = Vec::new();
        let frame = |e: Vec<Event>, app: &mut Aplicacion, acc: &mut Vec<Accion>| {
            let entrada = RawInput {
                events: e,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(entrada, |ui| {
                egui::Panel::left("a")
                    .default_size(330.0)
                    .show(ui, |ui| app.arbol(ui, acc));
            });
            out.textures_delta.clear();
        };
        let boton = |pos, button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Default::default(),
        };
        let p = Pos2::new(60.0, y as f32);
        frame(vec![], &mut app, &mut acc);
        frame(vec![Event::PointerMoved(p)], &mut app, &mut acc);
        frame(vec![boton(p, PointerButton::Secondary, true)], &mut app, &mut acc);
        frame(vec![boton(p, PointerButton::Secondary, false)], &mut app, &mut acc);
        frame(vec![], &mut app, &mut acc);
        let Some(r) = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(CAMPO_TITULO))) else {
            continue;
        };
        // Mover hasta el campo y pinchar (pulsar y soltar en fotogramas distintos)
        let q = r.center();
        for k in 1..=5 {
            frame(
                vec![Event::PointerMoved(p + (q - p) * k as f32 / 5.0)],
                &mut app,
                &mut acc,
            );
        }
        frame(vec![boton(q, PointerButton::Primary, true)], &mut app, &mut acc);
        frame(vec![], &mut app, &mut acc);
        frame(vec![boton(q, PointerButton::Primary, false)], &mut app, &mut acc);
        frame(vec![], &mut app, &mut acc);
        // ¿Sigue dibujándose el menú? (la marca se pone en cada fotograma)
        ctx.data_mut(|d| d.remove::<String>(egui::Id::new(CAMPO_TITULO).with("abierto")));
        frame(vec![], &mut app, &mut acc);
        let cap = ctx.data(|d| d.get_temp::<String>(egui::Id::new(CAMPO_TITULO).with("abierto")));
        let cap = cap.expect("el menú se cerró al pinchar en el título");
        let tecla = |key, pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        let mut borrar = Vec::new();
        for _ in 0..6 {
            borrar.extend([tecla(Key::Backspace, true), tecla(Key::Backspace, false)]);
        }
        eprintln!("foco={:?}", ctx.memory(|m| m.focused()));
        frame(borrar, &mut app, &mut acc);
        eprintln!(
            "abierto tras borrar={:?}",
            ctx.data(|d| d.get_temp::<String>(egui::Id::new(CAMPO_TITULO).with("abierto")))
        );
        frame(vec![Event::Text("Planta baja".into())], &mut app, &mut acc);
        frame(
            vec![tecla(Key::Enter, true), tecla(Key::Enter, false)],
            &mut app,
            &mut acc,
        );
        frame(vec![], &mut app, &mut acc);
        hecho = acc
            .iter()
            .any(|a| matches!(a, Accion::Resumen(c, t) if *c == cap && t.contains("Planta baja")));
        assert!(hecho, "no se guardó el título de {cap}");
        break;
    }
    assert!(hecho, "no se encontró ningún capítulo");
}

#[test]
fn soltar_en_el_espacio_libre_lleva_al_nivel_principal() {
    // El subcapítulo C01.01 arrastrado al hueco de debajo del árbol pasa a la raíz
    let raiz = Aplicacion::sin_ventana().p.raiz;
    let llega = (40..400).step_by(4).any(|y| {
        arrastrar_a_subcapitulo(y as f32, 760.0)
            .iter()
            .any(|a| matches!(a, Accion::Trasladar(o, h, d, None) if o == "C01" && h == "C01.01" && *d == raiz))
    });
    assert!(llega, "no se puede llevar un subcapítulo al nivel principal");
}

#[test]
fn arrastrar_un_capitulo_dentro_de_otro() {
    let ys: Vec<f32> = (40..500).step_by(4).map(|y| y as f32).collect();
    let a_sub = |acc: &[Accion], h: &str| {
        acc.iter()
            .any(|a| matches!(a, Accion::Trasladar(_, x, d, _) if x == h && d == "C01.01"))
    };
    let desde = ys
        .iter()
        .copied()
        .find(|&y| {
            arrastrar_a_subcapitulo(y, y + 1.0)
                .iter()
                .any(|a| matches!(a, Accion::Seleccionar(_, h) if h == "SR.COL8"))
        })
        .unwrap();
    let destino = ys
        .iter()
        .copied()
        .find(|&h| a_sub(&arrastrar_a_subcapitulo(desde, h), "SR.COL8"))
        .unwrap();
    // El título de C02 (capítulo de la raíz) arrastrado al de C01.01
    let llega = ys.iter().any(|&y| {
        let acc = arrastrar_a_subcapitulo(y, destino);
        acc.iter()
            .any(|a| matches!(a, Accion::Trasladar(o, x, d, _) if *o == Aplicacion::sin_ventana().p.raiz && x == "C02" && d == "C01.01"))
    });
    assert!(llega, "no se puede arrastrar un capítulo a otro");
}

#[test]
fn arrastre_con_raton() {
    use eframe::egui::{Event, PointerButton, Pos2};
    // Posiciones de las dos partidas (clic de prueba en cada y)
    let mut pos_de = std::collections::BTreeMap::new();
    for y in (60..420).step_by(6) {
        let mut app = Aplicacion::sin_ventana();
        let ctx = Context::default();
        let mut acc = Vec::new();
        let p = Pos2::new(90.0, y as f32);
        let b = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        for e in [vec![], vec![Event::PointerMoved(p)], vec![b(true)], vec![b(false)]] {
            let entrada = RawInput {
                events: e,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(entrada, |ui| {
                egui::Panel::left("a")
                    .default_size(330.0)
                    .show(ui, |ui| app.arbol(ui, &mut acc));
            });
            out.textures_delta.clear();
        }
        for a in acc {
            if let Accion::Seleccionar(_, h) = a {
                pos_de.entry(h).or_insert(y as f32);
            }
        }
    }
    let (desde, hasta) = (pos_de["SR.COL8"], pos_de["SR.M2"]);
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let mut acc = Vec::new();
    let p0 = Pos2::new(90.0, desde);
    let mut eventos = vec![
        vec![],
        vec![Event::PointerMoved(p0)],
        vec![Event::PointerButton {
            pos: p0,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    ];
    for k in 1..=10 {
        eventos.push(vec![Event::PointerMoved(Pos2::new(
            90.0,
            desde + (hasta - desde) * k as f32 / 10.0,
        ))]);
    }
    let p1 = Pos2::new(90.0, hasta);
    eventos.push(vec![Event::PointerButton {
        pos: p1,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    }]);
    for e in eventos {
        let entrada = RawInput {
            events: e,
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(entrada, |ui| {
            egui::Panel::left("a")
                .default_size(330.0)
                .show(ui, |ui| app.arbol(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
    assert!(
        acc.iter().any(|a| matches!(a, Accion::Trasladar(o, h, d, Some(antes)) if o == "C01" && h == "SR.COL8" && d == "C01" && antes == "SR.M2")),
        "no hubo traslado"
    );
    assert!(
        !acc.iter().any(|a| matches!(a, Accion::Seleccionar(..))),
        "arrastrar no debe contar como clic"
    );
}

#[test]
fn deshacer_y_rehacer() {
    // Ejemplo: PEM 7.005,15. Tubo 1,10 → 1,25: 7.229,85. Quitar SR.COL8: 6.501,60.
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::Precio("MT.TUBO16".into(), dec!(1.25))]);
    assert_eq!(app.calc.pem, dec!(7229.85));
    app.aplicar(vec![Accion::QuitarLinea("C01".into(), "SR.COL8".into(), true)]);
    assert_eq!(app.calc.pem, dec!(6501.60));
    app.deshacer();
    assert_eq!(app.calc.pem, dec!(7229.85));
    assert!(app.p.conceptos.contains_key("SR.COL8"), "vuelve con su descompuesto");
    app.deshacer();
    assert_eq!(app.calc.pem, dec!(7005.15));
    app.deshacer(); // nada más que deshacer
    assert_eq!(app.calc.pem, dec!(7005.15));
    app.rehacer();
    app.rehacer();
    assert_eq!(app.calc.pem, dec!(6501.60));
    // Un cambio nuevo borra lo que se podía rehacer
    app.deshacer();
    app.aplicar(vec![Accion::Ci(dec!(10))]);
    assert!(app.historial.rehacer.is_empty());
    // Escribir un resumen letra a letra se deshace de una vez
    let antes = app.p.conceptos["SR.M2"].resumen.clone();
    for t in ["S", "Su", "Sue"] {
        app.aplicar(vec![Accion::Resumen("SR.M2".into(), t.into())]);
    }
    app.deshacer();
    assert_eq!(app.p.conceptos["SR.M2"].resumen, antes);
    // Un error no deja copia en el historial
    let n = app.historial.deshacer.len();
    app.aplicar(vec![Accion::AnadirLinea("C01".into(), "SR.M2".into(), dec!(1))]);
    assert_eq!(app.historial.deshacer.len(), n);
    // Abrir otro presupuesto empieza un historial nuevo
    app.nuevo_presupuesto();
    assert!(app.historial.deshacer.is_empty());
}

#[test]
fn subcontrata_a_ratio_desde_la_interfaz() {
    // SR.M2 entera (salvo %MA) a 38 €/m² → 38,76; SR.COL8 sin tocar 242,75 × 3
    // PEM = 210 × 38,76 + 728,25 = 8.139,60 + 728,25 = 8.867,85
    let mut app = Aplicacion::sin_ventana();
    app.pestana = Pestana::Subcontratar;
    let todos: Vec<String> = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .filter(|h| h != "%MA")
        .collect();
    let paq = ppto_core::ratio::PaqueteRatio {
        codigo: "SUB.SR".into(),
        descripcion: "Suelo radiante".into(),
        unidad: "m2".into(),
        precio: dec!(38),
        medidor: vec!["SR.M2".into()],
        asignaciones: std::collections::BTreeMap::from([("SR.M2".into(), todos)]),
    };
    app.aplicar(vec![Accion::AplicarRatio(paq)]);
    assert_eq!(app.calc.pem, dec!(8867.85));
    app.deshacer();
    assert_eq!(app.calc.pem, dec!(7005.15));
    // La pestaña se pinta con el formulario vacío
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_subcontratar(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
}
#[test]
fn linea_de_tarifa_de_subcontrata() {
    // Tarifa sintética: detector 11,50 €/ud
    let mut app = Aplicacion::sin_ventana();
    app.tarifas.anadir(ppto_tarifas::Tarifa {
        proveedor: "Subco".into(),
        vigencia: "2031".into(),
        especialidad: "PCI".into(),
        notas: String::new(),
        lineas: vec![ppto_tarifas::LineaTarifa {
            referencia: "X010".into(),
            descripcion: "INSTALACION DETECTOR".into(),
            unidad: "ud".into(),
            precio: dec!(11.5),
            revisar_unidad: false,
        }],
    });
    let antes = app.calc.precios["SR.M2"];
    app.aplicar(vec![Accion::Alta(TipoAlta::Linea { padre: "SR.M2".into() })]);
    let e = app.tarifas.buscar("detector")[0];
    if let Some(a) = app.alta.as_mut() {
        a.de_tarifa = true;
        a.buscar = "detector".into();
        a.tarifa_elegida = Some(e);
    }
    pintar(&mut app);
    assert!(
        app.alta.is_some(),
        "la ventana sigue abierta hasta pulsar «Añadir línea»"
    );
    let acc = app.accion_tarifa("SR.M2", e, dec!(0.1)).unwrap();
    assert!(matches!(
        acc,
        Accion::NuevoRecurso {
            naturaleza: Naturaleza::Subcontrata,
            ..
        }
    ));
    app.aplicar(vec![acc]);
    let c = app.p.concepto("SUBCO.X010").unwrap();
    assert_eq!((c.naturaleza, c.precio), (Naturaleza::Subcontrata, dec!(11.5)));
    assert!(app.calc.precios["SR.M2"] > antes);
    // Ya existe: la segunda vez solo añade la línea (en otra partida)
    assert!(matches!(
        app.accion_tarifa("SR.COL8", e, dec!(1)),
        Some(Accion::AnadirLinea(..))
    ));
}
#[test]
fn coeficiente_de_dificultad() {
    let mut app = Aplicacion::sin_ventana();
    let pem = app.calc.pem;
    app.aplicar(vec![Accion::Dificultad {
        ambito: "OBRA".into(),
        coeficiente: dec!(1.2),
        motivo: "obra en altura".into(),
    }]);
    assert!(app.calc.pem > pem);
    let mo = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .find(|l| l.hijo == "MO.OF1F")
        .unwrap()
        .rendimiento;
    assert_eq!(mo, dec!(0.3), "0,25 × 1,20");
    assert_eq!(app.notas_revision, ["dificultad ×1,20 en OBRA (obra en altura)"]);
    app.deshacer();
    assert_eq!(app.calc.pem, pem);
    assert!(app.notas_revision.is_empty());
    app.rehacer();
    assert_eq!(app.notas_revision.len(), 1);
    // La pestaña Recursos se pinta con el formulario
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_recursos(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
}
#[test]
fn propuestas_de_la_ia() {
    use ppto_core::propuesta::{Confianza, Contenido, EstadoPropuesta as E, Propuesta};
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::NuevaPartida {
        capitulo: "C01".into(),
        codigo: "P.DIR".into(),
        unidad: "ud".into(),
        resumen: "Partida".into(),
    }]);
    let obra = ppto_propuestas::clave(&app.p);
    for (partida, precio, conf) in [
        ("P.DIR", dec!(57.30), Confianza::Alta),
        ("SR.M2", dec!(5), Confianza::Baja),
    ] {
        app.enlace.bandeja.anadir(
            &obra,
            Propuesta {
                id: 0,
                partida: partida.into(),
                contenido: Contenido::PrecioDirecto(precio),
                confianza: conf,
                justificacion: "prueba".into(),
                autor: "IA".into(),
                estado: E::Pendiente,
                descuentos: Default::default(),
                nueva: None,
            },
        );
    }
    assert_eq!(app.propuestas_pendientes().len(), 2);
    // La ventana se pinta (una de las dos no se puede aplicar: SR.M2 tiene descompuesto)
    app.enlace.ventana = true;
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            let c = ui.ctx().clone();
            app.ventana_propuestas(&c, &mut acc);
            assert!(acc.is_empty());
        });
        out.textures_delta.clear();
    }
    let pem = app.calc.pem;
    app.aplicar(vec![Accion::AceptarPropuesta(1)]);
    assert_eq!(app.calc.precios["P.DIR"], dec!(57.30));
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Aceptada);
    assert!(app.calc.pem > pem);
    // Deshacer: vuelve a pendiente; rehacer: aceptada
    app.deshacer();
    assert_eq!(app.calc.pem, pem);
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Pendiente);
    app.rehacer();
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Aceptada);
    // La imposible da error sin cambiar nada; se puede rechazar
    let p = app.p.clone();
    app.aplicar(vec![Accion::AceptarPropuesta(2)]);
    assert_eq!(app.p, p);
    app.aplicar(vec![Accion::RechazarPropuesta(2)]);
    assert!(app.propuestas_pendientes().is_empty());
}
#[test]
fn descuentos_por_fabricante_desde_recursos() {
    let mut app = Aplicacion::sin_ventana();
    app.p.fijar_tarifa("MT.PANEL", "acme", dec!(20)).unwrap();
    app.recalcular();
    app.aplicar(vec![Accion::Descuento("Acme".into(), vec![dec!(50)])]);
    assert_eq!(app.p.concepto("MT.PANEL").unwrap().precio, dec!(10));
    app.aplicar(vec![Accion::Pvp("MT.PANEL".into(), dec!(30))]);
    assert_eq!(app.p.concepto("MT.PANEL").unwrap().precio, dec!(15));
    app.deshacer();
    assert_eq!(app.p.concepto("MT.PANEL").unwrap().precio, dec!(10));
    // Tarifa nueva por referencia: el PVP sube y el descuento se mantiene
    app.aplicar(vec![Accion::ReferenciaTarifa("MT.PANEL".into(), "AC-20".into())]);
    app.aplicar(vec![Accion::TarifaNueva(
        "ACME".into(),
        "2027".into(),
        std::collections::BTreeMap::from([("AC-20".to_owned(), dec!(24))]),
    )]);
    assert_eq!(app.p.concepto("MT.PANEL").unwrap().precio, dec!(12));
    app.deshacer();
    assert_eq!(app.p.concepto("MT.PANEL").unwrap().precio, dec!(10));
    // La pestaña se pinta con la tabla de descuentos
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_recursos(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
}
/// Coste y venta partida a partida: el desglose de la partida y la
/// tabla de «Resumen y venta» se pintan y la venta sale de PEM + GG + BI.
#[test]
fn coste_y_venta_partida_a_partida() {
    let mut app = Aplicacion::sin_ventana();
    app.gg = dec!(13);
    app.bi = dec!(6);
    let (cap, hijo) = app.sel.clone().unwrap();
    let l = app.calc.lineas[&cap].iter().find(|l| l.hijo == hijo).unwrap().clone();
    let v = venta::venta_partida(l.precio, app.gg, app.bi, 2);
    assert_eq!(v.venta, l.precio + v.gastos_generales + v.beneficio_industrial);
    assert!(v.venta > l.precio);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| {
                app.pestana_partida(ui, &mut acc);
                app.pestana_resumen(ui, &mut acc);
            });
        });
        out.textures_delta.clear();
    }
    // Margen propio: la partida pasa a PEM × 1,30 y se puede deshacer
    app.aplicar(vec![Accion::Margen(hijo.clone(), Some(dec!(30)))]);
    let m = app.p.concepto(&hijo).unwrap().margen;
    assert_eq!(m, Some(dec!(30)));
    let v = venta::venta_con_margen(l.precio, m, app.gg, app.bi, 2);
    assert_eq!(v.venta, l.precio + ppto_core::redondear(l.precio * dec!(0.30), 2));
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| {
                app.pestana_partida(ui, &mut acc);
                app.pestana_resumen(ui, &mut acc);
            });
        });
        out.textures_delta.clear();
    }
    // Fancoil: coste 599,05 → venta 712,87: sobrecoste 19 %, margen 15,97 %
    let (sc, mv) = sobrecoste_y_margen(dec!(599.05), dec!(712.87));
    assert_eq!(sc.unwrap().round_dp(2), dec!(19.00));
    assert_eq!(mv.unwrap().round_dp(2), dec!(15.97));
    assert_eq!(sobrecoste_y_margen(dec!(0), dec!(0)), (None, None));
    app.deshacer();
    assert_eq!(app.p.concepto(&hijo).unwrap().margen, None);
    // Venta bloqueada: prevalece sobre el margen y se pinta
    app.aplicar(vec![
        Accion::Margen(hijo.clone(), Some(dec!(30))),
        Accion::VentaFija(hijo.clone(), Some(dec!(1))),
    ]);
    let c = app.p.concepto(&hijo).unwrap().clone();
    let b = venta::venta_concepto(l.precio, &c, app.gg, app.bi, 2);
    assert!(b.bloqueada && b.venta == dec!(1));
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            egui::CentralPanel::default_margins().show(ui, |ui| {
                app.pestana_partida(ui, &mut acc);
                app.pestana_resumen(ui, &mut acc);
            });
        });
        out.textures_delta.clear();
    }
    app.aplicar(vec![
        Accion::VentaFija(hijo.clone(), None),
        Accion::Margen(hijo.clone(), None),
    ]);
    assert_eq!(app.p.concepto(&hijo).unwrap().venta_fija, None);
    // Solo partidas
    app.aplicar(vec![Accion::Margen(cap.clone(), Some(dec!(10)))]);
    assert_eq!(app.p.concepto(&cap).unwrap().margen, None);
}

#[test]
fn reaplicar_propuestas_aceptadas_tras_reabrir() {
    use ppto_core::propuesta::{Confianza, Contenido, EstadoPropuesta as E, LineaPropuesta, Propuesta};
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::NuevaPartida {
        capitulo: "C01".into(),
        codigo: "P.X".into(),
        unidad: "ud".into(),
        resumen: "Partida".into(),
    }]);
    let vacio = app.p.clone();
    let obra = ppto_propuestas::clave(&app.p);
    app.enlace.bandeja.anadir(
        &obra,
        Propuesta {
            id: 0,
            partida: "P.X".into(),
            contenido: Contenido::Descompuesto(vec![LineaPropuesta {
                codigo: "MO.OF1F".into(),
                rendimiento: dec!(2),
                naturaleza: None,
                unidad: String::new(),
                resumen: String::new(),
                precio: None,
                pvp: None,
                fabricante: None,
                grupo: None,
            }]),
            confianza: Confianza::Alta,
            justificacion: "x".into(),
            autor: "IA".into(),
            estado: E::Pendiente,
            descuentos: Default::default(),
            nueva: None,
        },
    );
    app.aplicar(vec![Accion::AceptarPropuesta(1)]);
    assert_eq!(app.calc.precios["P.X"], dec!(49));
    assert!(app.reaplicables().is_empty(), "ya tiene precio");
    // Se vuelve a abrir la obra vacía (como al importar otra vez el ciego)
    app.cargar_presupuesto(vacio);
    assert_eq!(app.reaplicables().len(), 1);
    app.aplicar(vec![Accion::ReaplicarAceptadas]);
    assert_eq!(app.calc.precios["P.X"], dec!(49));
    assert!(app.reaplicables().is_empty());
    app.deshacer();
    assert_eq!(app.reaplicables().len(), 1, "se deshace en un paso");
}

#[test]
fn panel_del_asistente_en_modo_encargo() {
    use ppto_propuestas::conversacion::Autor;
    let mut app = Aplicacion::sin_ventana();
    app.asistente.abierto = true;
    app.asistente.entrada = "Valora la climatización con la oferta".into();
    app.asistente.adjuntos = vec!["C:/ofertas/koolair.pdf".into()];
    let p = app.p.clone();
    app.asistente.enviar(&p).unwrap();
    assert!(app.asistente.entrada.is_empty() && app.asistente.adjuntos.is_empty());
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| app.panel_asistente(ui));
        out.textures_delta.clear();
    }
    let obra = ppto_propuestas::clave(&app.p);
    let m = app.asistente.mensajes(&obra);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].autor, Autor::Usuario);
    assert!(!m[0].atendido);
    assert_eq!(m[0].adjuntos, ["C:/ofertas/koolair.pdf"]);
    // El presupuesto no cambia
    assert_eq!(app.p, p);
}

#[test]
fn panel_del_asistente_con_varias_ias() {
    let mut app = Aplicacion::sin_ventana();
    app.asistente.abierto = true;
    let a = app.asistente.con_dos_conexiones();
    assert_eq!(a.conexion, "ChatGPT");
    assert!(a.usar_conexion("Claude"));
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| app.panel_asistente(ui));
        out.textures_delta.clear();
    }
    let a = app.asistente.con_dos_conexiones();
    assert_eq!(a.conexiones.len(), 2);
}

#[test]
fn ventana_de_biblioteca_guarda_la_obra() {
    let dir = std::env::temp_dir().join(format!("gui-bib-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("biblioteca.json");
    // Biblioteca con una tarifa antigua (aviso en naranja)
    ppto_biblioteca::Biblioteca::modificar(&ruta, |b| {
        b.cargar_tarifa("KOOLAIR", "2020", 2020, Default::default());
        b.fijar_descuento("KOOLAIR", Some(dec!(45)));
    })
    .unwrap();
    let mut app = Aplicacion::sin_ventana();
    app.ventana_biblioteca = Some(biblioteca::VentanaBiblioteca::en(Some(ruta.clone())));
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_biblioteca(&c);
        });
        out.textures_delta.clear();
    }
    assert!(app.ventana_biblioteca.is_some());
    // Guardar la obra (lo mismo que el botón)
    let p = app.p.clone();
    ppto_biblioteca::Biblioteca::modificar(&ruta, |b| {
        b.guardar_obra(&p, "Ejemplo", ppto_biblioteca::Origen::Real, None)
    })
    .unwrap();
    assert_eq!(ppto_biblioteca::Biblioteca::cargar(&ruta).partidas.len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bases_de_precios_copiar_mano_de_obra() {
    // Base sintética (no es una base real): 2 manos de obra, 1 material y una partida
    let dir = std::env::temp_dir().join(format!("gui-bases-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let origen = dir.join("base_sintetica.bc3");
    std::fs::write(
        &origen,
        "~V|PRUEBA|FIEBDC-3/2002|prueba||ANSI|\r\n\
         ~K|\\2\\2\\3\\2\\2\\2\\2\\EUR\\|0|\r\n\
         ~C|BASE##||Base sintetica|0||0|\r\n\
         ~C|CAP#||Capitulo|0||0|\r\n\
         ~C|CRP|UD|COLOCACION REJILLA INTERIOR HASTA 0,5 M2|32.5|010126|1|\r\n\
         ~C|CDC|UD|COLOCACION DIFUSOR CIRCULAR|22.1|010126|1|\r\n\
         ~C|REJ|UD|REJILLA DE PRUEBA|40|010126|3|\r\n\
         ~C|P.REJ|UD|REJILLA COLOCADA|72.5|010126|0|\r\n\
         ~D|BASE##|CAP#\\1\\1\\|\r\n\
         ~D|CAP#|P.REJ\\1\\1\\|\r\n\
         ~D|P.REJ|REJ\\1\\1\\CRP\\1\\1\\|\r\n",
    )
    .unwrap();
    let mut v = bases::VentanaBases::en(Some(dir.join("bases")));
    assert!(v.base.is_none());
    v.anadir(&origen);
    assert!(
        dir.join("bases").join("base_sintetica.bc3").exists(),
        "se guarda una copia"
    );
    assert_eq!(v.base.as_ref().unwrap().filas.len(), 4);
    // Solo mano de obra, buscando «rejilla»
    v.filtro = Some(Naturaleza::ManoObra);
    assert_eq!(v.visibles().len(), 2);
    v.buscar = "rejilla".into();
    let vis: Vec<String> = v.visibles().iter().map(|f| f.codigo.clone()).collect();
    assert_eq!(vis, ["CRP"]);
    // La ventana se dibuja
    let mut app = Aplicacion::sin_ventana();
    let origen_p = std::sync::Arc::clone(&v.base.as_ref().unwrap().p);
    app.ventana_bases = Some(v);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_bases(&c, &mut acc);
        });
        out.textures_delta.clear();
    }
    assert!(app.ventana_bases.is_some());
    // Copiar y añadir CRP a SR.M2: entra al final, detrás del 2 % de medios
    // auxiliares (que solo afecta a lo anterior), 29,89 + 32,50 = 62,39 €/m2
    app.aplicar(vec![Accion::CopiarDeBase {
        origen: std::sync::Arc::clone(&origen_p),
        nombre: "base_sintetica.bc3".into(),
        codigos: vec!["CRP".into()],
        partida: Some("SR.M2".into()),
        con_partidas: false,
    }]);
    assert_eq!(app.p.precio("CRP").unwrap(), dec!(32.50));
    assert!(app.p.conceptos["SR.M2"].descomposicion.iter().any(|l| l.hijo == "CRP"));
    assert_eq!(app.p.precio("SR.M2").unwrap(), dec!(62.39));
    // Deshacer lo quita todo
    app.deshacer();
    assert!(!app.p.conceptos.contains_key("CRP"));
    // Copiar una partida sin colocarla: trae su descompuesto y el PEM no cambia
    let pem = app.p.pem().unwrap();
    app.aplicar(vec![Accion::CopiarDeBase {
        origen: std::sync::Arc::clone(&origen_p),
        nombre: "base_sintetica.bc3".into(),
        codigos: vec!["P.REJ".into()],
        partida: None,
        con_partidas: false,
    }]);
    assert_eq!(app.p.precio("P.REJ").unwrap(), dec!(72.50));
    assert_eq!(app.p.pem().unwrap(), pem);
    app.deshacer();
    // Arrastrada al descompuesto: también una partida entra como línea
    // (subpartida, cantidad 1); la partida no se añade a sí misma
    app.aplicar(vec![Accion::CopiarDeBase {
        origen: origen_p,
        nombre: "base_sintetica.bc3".into(),
        codigos: vec!["P.REJ".into()],
        partida: Some("SR.M2".into()),
        con_partidas: true,
    }]);
    assert!(
        app.p.conceptos["SR.M2"]
            .descomposicion
            .iter()
            .any(|l| l.hijo == "P.REJ")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn la_barra_de_menus_usa_simbolos_que_existen_en_la_fuente() {
    // Las flechas de deshacer/rehacer deben estar en la fuente de egui
    // (↩ y ↪ no están y saldrían como un cuadro).
    let ctx = Context::default();
    let mut out = ctx.run_ui(RawInput::default(), |_| {});
    out.textures_delta.clear();
    for c in ['⟲', '⟳', '⏵', '⏷', '⏶', '🖹', '≠'] {
        assert!(
            ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), c)),
            "falta el símbolo {c}"
        );
    }
}

#[test]
fn resumen_de_un_recurso_creado_sin_texto() {
    // Recurso creado sin resumen ni precio (como R0001): se le pone texto
    // y unidad después, con deshacer.
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::NuevoRecurso {
        codigo: "R0001".into(),
        unidad: String::new(),
        resumen: String::new(),
        naturaleza: Naturaleza::ManoObra,
        precio: dec!(0),
        en: "SR.M2".into(),
        cantidad: dec!(1),
    }]);
    app.sel = Some(("C01".into(), "SR.M2".into()));
    // La tabla del descompuesto y la de recursos se dibujan con campos editables
    let ctx = Context::default();
    for pestana in [Pestana::Partida, Pestana::Recursos] {
        app.pestana = pestana;
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                if app.pestana == Pestana::Partida {
                    app.pestana_partida(ui, &mut acc);
                } else {
                    app.pestana_recursos(ui, &mut acc);
                }
            });
        });
        out.textures_delta.clear();
    }
    app.aplicar(vec![
        Accion::Resumen("R0001".into(), "Oficial 1ª calefactor".into()),
        Accion::Unidad("R0001".into(), "h".into()),
    ]);
    assert_eq!(app.p.conceptos["R0001"].resumen, "Oficial 1ª calefactor");
    assert_eq!(app.p.conceptos["R0001"].unidad, "h");
}

#[test]
fn vistas_presupuesto_y_precios() {
    let mut app = Aplicacion::sin_ventana();
    // Precios y márgenes: SR.M2 cuesta 29,89 y se vende a 35,57 (GG 13 % + BI 6 %);
    // margen sobre venta (35,57 − 29,89) / 35,57 = 15,97 %
    let f = app.filas_precios();
    assert_eq!(f.len(), 2);
    let m2 = f.iter().find(|x| x.codigo == "SR.M2").unwrap();
    assert_eq!(
        (m2.coste, m2.venta, m2.margen),
        (dec!(29.89), dec!(35.57), Some(dec!(15.97)))
    );
    // 210 m² × 35,57 = 7.469,70
    assert_eq!(m2.importe_venta, dec!(7469.70));
    // Ordenar por importe (de mayor a menor) y filtrar por texto
    app.filtro_precios.orden = vistas::Orden::Importe;
    app.filtro_precios.descendente = true;
    assert_eq!(app.filas_precios_filtradas()[0].codigo, "SR.M2");
    app.filtro_precios.texto = "colector".into();
    let v = app.filas_precios_filtradas();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].codigo, "SR.COL8");
    app.filtro_precios.texto.clear();
    // Margen por debajo del 10 %: ninguna (las dos rondan el 16 %)
    app.filtro_precios.margen_bajo = Some(dec!(10));
    assert!(app.filas_precios_filtradas().is_empty());
    app.filtro_precios.margen_bajo = None;
    // Sobrecoste propio del 30 % en SR.COL8 desde la vista: 242,75 × 1,30 = 315,58
    app.aplicar(vec![Accion::Margen("SR.COL8".into(), Some(dec!(30)))]);
    let c = app.filas_precios().into_iter().find(|x| x.codigo == "SR.COL8").unwrap();
    assert_eq!(c.venta, dec!(315.58));
    // Las dos vistas se dibujan; plegar un capítulo en «Presupuesto»
    app.plegados.insert("C01".into());
    let ctx = Context::default();
    for p in [Pestana::Presupuesto, Pestana::Precios] {
        app.pestana = p;
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                if p == Pestana::Presupuesto {
                    app.pestana_presupuesto(ui, &mut acc);
                } else {
                    app.pestana_precios(ui, &mut acc);
                }
            });
        });
        out.textures_delta.clear();
    }
}

#[test]
fn vista_de_mediciones() {
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    app.pestana = Pestana::Mediciones;
    for filtro in ["", "planta primera"] {
        app.filtro_mediciones = filtro.into();
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| app.pestana_mediciones(ui, &mut acc));
        });
        out.textures_delta.clear();
        assert!(acc.is_empty(), "dibujar no cambia nada");
    }
    // Lo que hace la celda «Uds» al cambiar Planta baja de 2 a 4 colectores:
    // 5 ud × 242,75 = 1.213,75 (antes 728,25) → PEM 7.005,15 + 485,50 = 7.490,65
    let mut m = app.p.mediciones[&("C01".to_owned(), "SR.COL8".to_owned())].clone();
    m.lineas[0].unidades = Some(dec!(4));
    app.aplicar(vec![Accion::Medicion("C01".into(), "SR.COL8".into(), m)]);
    assert_eq!(app.p.pem().unwrap(), dec!(7490.65));
}

#[test]
fn recursos_horas_por_oficio_y_por_fabricante() {
    let mut app = Aplicacion::sin_ventana();
    // Oficial: 210 m² × 0,25 h + 3 ud × 1,5 h = 57 h; ayudante: 52,5 + 3 = 55,5 h
    let h = app.horas_por_oficio();
    let of = h.iter().find(|x| x.0 == "MO.OF1F").unwrap();
    let ay = h.iter().find(|x| x.0 == "MO.AYUF").unwrap();
    assert_eq!((of.2, ay.2), (dec!(57.00), dec!(55.50)));
    // Colector de tarifa: PVP 300 con 40 % → neto 180; 3 ud → 900 a PVP, 540 neto
    app.p.conceptos.get_mut("MT.COL8").unwrap().tarifa = Some(ppto_core::PrecioTarifa {
        fabricante: "COLEC".into(),
        grupo: None,
        pvp: dec!(300),
        referencia: None,
    });
    app.p.fijar_descuento("COLEC", dec!(40)).unwrap();
    app.recalcular();
    let f = app.por_fabricante();
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].referencias, f[0].pvp, f[0].neto), (1, dec!(900.00), dec!(540.00)));
    // La vista se dibuja con los dos resúmenes
    let ctx = Context::default();
    let mut acc = Vec::new();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| app.pestana_recursos(ui, &mut acc));
    });
    out.textures_delta.clear();
}

#[test]
fn comparar_y_plantillas_en_la_interfaz() {
    // Comparar la obra (con 4 colectores) con la versión original: +242,75 €
    let mut app = Aplicacion::sin_ventana();
    let original = app.p.clone();
    app.aplicar(vec![Accion::Rendimiento("C01".into(), "SR.COL8".into(), dec!(4))]);
    app.abrir_comparacion(&original, "revisión R1".into());
    let v = app.ventana_comparar.as_ref().unwrap();
    assert_eq!(v.resultado.diferencia(), dec!(242.75));
    assert_eq!(v.resultado.cambios.len(), 1);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_comparar(&c, &mut acc);
        });
        out.textures_delta.clear();
    }
    assert!(app.ventana_comparar.is_some());
    // Nuevo desde plantilla: PCI con observaciones, legalización y contradictorios, sin precios
    app.nuevo_desde_plantilla(ppto_core::plantillas::Plantilla::Pci);
    assert!(app.p.conceptos.contains_key("C00") && app.p.conceptos.contains_key("C99"));
    assert!(app.p.conceptos.contains_key("P01.02"), "detector óptico");
    assert_eq!(app.calc.pem, dec!(0));
    assert!(!app.cambios || app.fichero.is_none());
}

#[test]
fn ctrl_c_en_una_ventana_y_ctrl_v_en_otra() {
    use eframe::egui::Event;
    let pulsar = |app: &mut Aplicacion, ctx: &Context, ev: Event| {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(
            RawInput {
                events: vec![ev],
                ..Default::default()
            },
            |ui| app.copiar_pegar_teclado(&ui.ctx().clone(), &mut acc),
        );
        out.textures_delta.clear();
        app.aplicar(acc);
    };
    // Ventana A (ejemplo): SR.M2 elegida, Ctrl+C
    let mut a = Aplicacion::sin_ventana();
    a.sel = Some(("C01".into(), "SR.M2".into()));
    pulsar(&mut a, &Context::default(), Event::Copy);
    let texto = a.copiar_al_sistema.take().expect("va al portapapeles del sistema");
    // Ventana B (obra vacía con un capítulo elegido): Ctrl+V → 210 m² × 29,89 = 6.276,90
    let mut b = Aplicacion::sin_ventana();
    b.nuevo_presupuesto();
    b.p.nuevo_capitulo("OBRA", "X1", "Calefacción").unwrap();
    b.recalcular();
    b.aplicar(vec![Accion::CapituloActivo("X1".into())]);
    pulsar(&mut b, &Context::default(), Event::Paste(texto));
    assert_eq!(b.calc.pem, dec!(6276.90));
    assert_eq!(b.sel, Some(("X1".into(), "SR.M2".into())));
    // Se puede deshacer
    b.deshacer();
    assert_eq!(b.calc.pem, dec!(0));
    // Texto cualquiera: no pega nada
    pulsar(&mut b, &Context::default(), Event::Paste("hola".into()));
    assert_eq!(b.calc.pem, dec!(0));
}

#[test]
fn la_barra_de_menus_se_dibuja() {
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    for _ in 0..2 {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            egui::Panel::top("barra").show(ui, |ui| app.barra_superior(ui, &mut acc));
        });
        out.textures_delta.clear();
    }
}

#[test]
fn precio_vinculado_a_oferta_y_documento_en_cualquier_carpeta() {
    // Oferta sintética; el documento está en una carpeta cualquiera
    let dir = std::env::temp_dir().join(format!("gui-origen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Obra X").join("ofertas")).unwrap();
    let pdf = dir.join("Obra X").join("ofertas").join("of-77.pdf");
    std::fs::write(&pdf, b"%PDF-1.4 sintetico").unwrap();
    let mut bib = ppto_biblioteca::Biblioteca::default();
    bib.anadir_oferta(
        "ACME",
        ppto_biblioteca::Oferta {
            numero: "OF-77".into(),
            fecha: "2026-10-01".into(),
            validez: Some("2026-10-15".into()),
            obra: String::new(),
            lineas: vec![ppto_biblioteca::LineaOferta {
                referencia: "T16".into(),
                descripcion: "Tubo 16".into(),
                unidad: "m".into(),
                neto: dec!(0.95),
                cantidad: None,
            }],
            documento: Some(pdf.display().to_string()),
        },
    );
    let mut app = Aplicacion::sin_ventana();
    let precio = app.p.concepto("MT.TUBO16").unwrap().precio;
    let mut f = ofertas::FormOrigen::con_biblioteca("MT.TUBO16", "Tubo", precio, None, bib);
    f.desde_biblioteca("ACME", "OF-77", Some("T16"));
    let o = f.origen().unwrap();
    assert_eq!(o.neto, Some(dec!(0.95)));
    assert_eq!(o.documento.as_deref(), Some(pdf.display().to_string().as_str()));
    app.aplicar(vec![Accion::Origen("MT.TUBO16".into(), Some(Box::new(o)), true)]);
    assert_eq!(app.p.concepto("MT.TUBO16").unwrap().precio, dec!(0.95));
    // Otro recurso con un documento que ya no está (se marca para volver a vincular)
    let mut perdido = app.p.concepto("MT.TUBO16").unwrap().origen.clone().unwrap();
    perdido.documento = Some(dir.join("movido.pdf").display().to_string());
    app.aplicar(vec![Accion::Origen("MT.PANEL".into(), Some(Box::new(perdido)), false)]);
    assert!(app.docs.existe(&pdf.display().to_string(), 0.0));
    assert!(!app.docs.existe(&dir.join("movido.pdf").display().to_string(), 0.0));
    // Se pintan la tabla de recursos y el formulario
    app.abrir_origen("MT.PANEL");
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            app.pestana_recursos(ui, &mut acc);
            let c = ui.ctx().clone();
            app.ventana_origen(&c, &mut acc);
            assert!(acc.is_empty());
        });
        out.textures_delta.clear();
    }
    assert!(app.form_origen.is_some());
    // Deshacer devuelve el precio anterior
    app.aplicar(vec![Accion::Origen("MT.PANEL".into(), None, false)]);
    assert!(app.p.concepto("MT.PANEL").unwrap().origen.is_none());
    app.deshacer();
    assert!(app.p.concepto("MT.PANEL").unwrap().origen.is_some());
    app.deshacer();
    app.deshacer();
    assert_eq!(app.p.concepto("MT.TUBO16").unwrap().precio, precio);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn aviso_de_version_nueva() {
    let mut app = Aplicacion::sin_ventana();
    app.actualizacion.estado = actualizar::Estado::Disponible(ppto_actualizar::Version {
        numero: "9.9.9".into(),
        notas: "Novedades".into(),
        pagina: "https://example.invalid".into(),
        zip: Some("https://example.invalid/x.zip".into()),
        tamano: 70 * 1024 * 1024,
    });
    app.actualizacion.ventana = true;
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.boton_actualizar(ui);
            app.ventana_actualizar(&c);
        });
        out.textures_delta.clear();
    }
    assert!(app.actualizacion.ventana);
    assert!(matches!(app.actualizacion.estado, actualizar::Estado::Disponible(_)));
}

#[test]
fn importar_modelo_bim() {
    let mut app = Aplicacion::sin_ventana();
    let ruta = std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ppto-modelo/tests/datos/instalacion-sintetica.ifc"
    ));
    app.abrir_modelo(ruta);
    let ctx = Context::default();
    for _ in 0..200 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_modelo(&c);
        });
        out.textures_delta.clear();
        if app.ventana_modelo.as_ref().is_some_and(|v| v.modelo.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let m = match &app.ventana_modelo.as_ref().unwrap().modelo {
        Some(Ok(m)) => m.clone(),
        otro => panic!("{otro:?}"),
    };
    assert_eq!(m.elementos.len(), 9);
    // Añadir a la obra de ejemplo: se puede deshacer
    let pem = app.p.pem().unwrap();
    let antes = app.p.concepto(&app.p.raiz).unwrap().descomposicion.len();
    let pm = ppto_modelo::a_presupuesto(&m, app.ventana_modelo.as_ref().unwrap().opciones).unwrap();
    let hijos: Vec<String> = pm
        .concepto("OBRA")
        .unwrap()
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    let f = ppto_core::fragmento::copiar(&pm, "OBRA", &hijos).unwrap();
    let raiz = app.p.raiz.clone();
    app.aplicar(vec![Accion::PegarFragmento(Box::new(f), raiz)]);
    assert_eq!(app.p.concepto(&app.p.raiz).unwrap().descomposicion.len(), antes + 3);
    assert_eq!(app.p.pem().unwrap(), pem, "sin precios");
    app.deshacer();
    assert_eq!(app.p.concepto(&app.p.raiz).unwrap().descomposicion.len(), antes);
}

#[test]
fn contradictorios_y_certificaciones() {
    use obra::{OpObra, PestanaObra};
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let pinta = |app: &mut Aplicacion| {
        for _ in 0..2 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                app.ventana_obra(&c);
            });
            out.textures_delta.clear();
        }
    };
    app.abrir_obra(PestanaObra::Contradictorios);
    pinta(&mut app);
    app.aplicar(vec![Accion::Obra(OpObra::NuevoContradictorio {
        resumen: "Extra".into(),
        fecha: "01/11/2026".into(),
        nota: "DF".into(),
    })]);
    assert!(app.p.seguimiento.contradictorios.contains_key("CTR-01"));
    app.aplicar(vec![Accion::AnadirLinea("CTR-01".into(), "SR.M2".into(), dec!(10))]);
    app.aplicar(vec![Accion::Obra(OpObra::Estado(
        "CTR-01".into(),
        ppto_core::seguimiento::EstadoContradictorio::Aprobado,
    ))]);
    pinta(&mut app);
    let r = app.p.resumen_contrato().unwrap();
    assert_eq!(r.contratado, dec!(7005.15));
    assert!(r.aprobados > Decimal::ZERO);
    // Sustituye a: anula 5 m² de C01/SR.M2 (la partida elegida en el árbol)
    app.sel = Some(("C01".into(), "SR.M2".into()));
    pinta(&mut app);
    let neto_antes = app.p.resumen_contrato().unwrap().aprobados;
    app.aplicar(vec![Accion::Obra(OpObra::Anular(
        "CTR-01".into(),
        "C01".into(),
        "SR.M2".into(),
        dec!(5),
    ))]);
    pinta(&mut app);
    assert!(
        app.p.resumen_contrato().unwrap().aprobados < neto_antes,
        "neto: nuevo − anulado"
    );
    app.deshacer();
    assert!(app.p.seguimiento.contradictorios["CTR-01"].sustituye.is_empty());
    // PDF del contradictorio con la firma
    let c = app.p.seguimiento.contradictorios["CTR-01"].clone();
    assert!(app.pdf_contradictorio("CTR-01", &c).unwrap().starts_with(b"%PDF"));
    // Certificación: del mes, 100 %, cerrar; deshacer
    app.abrir_obra(PestanaObra::Certificaciones);
    pinta(&mut app);
    app.aplicar(vec![Accion::Obra(OpObra::NuevaCertificacion("30/11/2026".into()))]);
    app.aplicar(vec![
        Accion::Obra(OpObra::Mes(1, "C01".into(), "SR.M2".into(), dec!(50))),
        Accion::Obra(OpObra::Completa(1, "C01".into(), "SR.COL8".into())),
    ]);
    pinta(&mut app);
    assert!(app.ventana_obra.as_ref().unwrap().numero == Some(1));
    app.aplicar(vec![Accion::Obra(OpObra::Cerrar(1, app.gg, app.bi))]);
    assert!(app.p.seguimiento.certificaciones[0].cerrada);
    // Error del motor: no queda en el historial
    let antes = app.historial.deshacer.len();
    app.aplicar(vec![Accion::Obra(OpObra::Mes(
        1,
        "C01".into(),
        "SR.M2".into(),
        dec!(1),
    ))]);
    assert_eq!(app.historial.deshacer.len(), antes);
    app.deshacer();
    assert!(!app.p.seguimiento.certificaciones[0].cerrada);
    pinta(&mut app);
    // Se guarda con la obra (y la retención con sus datos)
    app.retencion = dec!(5);
    let d = app.datos_obra();
    let mut otra = Aplicacion::sin_ventana();
    otra.aplicar_datos_obra(&d);
    assert_eq!(otra.retencion, dec!(5));
}

#[test]
fn excesos_de_medicion_en_la_ventana_de_obra() {
    use obra::{OpObra, PestanaObra};
    use ppto_core::seguimiento::{EstadoExceso, Precios};
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let pinta = |app: &mut Aplicacion| {
        for _ in 0..2 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                app.ventana_obra(&c);
            });
            out.textures_delta.clear();
        }
    };
    app.abrir_obra(PestanaObra::Certificaciones);
    app.aplicar(vec![Accion::Obra(OpObra::NuevaCertificacion("30/11/2026".into()))]);
    let pr = Precios::Venta { gg: app.gg, bi: app.bi };
    let med = app
        .p
        .relacion_valorada(1, pr)
        .unwrap()
        .partidas()
        .find(|x| x.capitulo == "C01" && x.codigo == "SR.M2")
        .unwrap()
        .medicion;
    app.aplicar(vec![Accion::Obra(OpObra::Origen(
        1,
        "C01".into(),
        "SR.M2".into(),
        med * dec!(1.5),
    ))]);
    pinta(&mut app);
    let r = app.p.relacion_valorada(1, pr).unwrap();
    assert_eq!(r.excesos_sin_aprobar().len(), 1);
    let antes = r.total.origen;
    app.aplicar(vec![Accion::Obra(OpObra::Exceso(
        "C01".into(),
        "SR.M2".into(),
        EstadoExceso::Aprobado,
        "acta 1".into(),
        "más superficie".into(),
    ))]);
    app.aplicar(vec![Accion::Obra(OpObra::Umbral(dec!(60)))]);
    pinta(&mut app);
    let r = app.p.relacion_valorada(1, pr).unwrap();
    assert!(r.total.origen > antes);
    let (_, i) = r.filas_exceso().next().unwrap();
    assert_eq!((i.estado, i.supera_umbral), (EstadoExceso::Aprobado, false));
    // PDF y Excel con la fila de exceso
    let s = app.p.resumen_certificacion(&r, pr, app.iva, app.retencion);
    assert!(ppto_informes::excel_certificacion(&app.p, &r, &s, true).is_ok());
    app.deshacer();
    app.deshacer();
    assert!(app.p.seguimiento.excesos.is_empty());
    assert!(app.p.seguimiento.umbral_exceso.is_none());
    pinta(&mut app);
}

#[test]
fn informes_de_pedidos_mano_de_obra_y_coste() {
    let mut app = Aplicacion::sin_ventana();
    app.p.fijar_descuento("SCHAKO", dec!(40)).unwrap();
    app.p.fijar_tarifa("MT.PANEL", "schako", dec!(20)).unwrap();
    app.recalcular();
    let ctx = Context::default();
    for t in informes::TipoInforme::TODOS {
        app.abrir_informe(t);
        for _ in 0..2 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                app.ventana_informes(&c);
            });
            out.textures_delta.clear();
        }
        assert_eq!(app.ventana_informes.as_ref().unwrap().tipo, t);
    }
}

#[test]
fn arbol_en_rojo_y_naranja_lo_que_falta() {
    use ppto_core::valoracion::Estado;
    let mut app = Aplicacion::sin_ventana();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "C9", "Pruebas").unwrap();
    app.p.nueva_partida("C9", "P.VACIA", "ud", "Sin valorar").unwrap();
    app.recalcular();
    assert_eq!(app.calc.estados["P.VACIA"], Estado::SinPrecio);
    assert_eq!(app.calc.estados["C9"], Estado::SinPrecio);
    assert_eq!(app.calc.estados["C01"], Estado::Valorada);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            app.arbol(ui, &mut acc);
        });
        out.textures_delta.clear();
    }
    assert!(ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), '■')));
}

#[test]
fn f5_abre_renglon_encima() {
    let mut app = Aplicacion::sin_ventana();
    let orden = |app: &Aplicacion, c: &str| -> Vec<String> {
        app.p.conceptos[c]
            .descomposicion
            .iter()
            .map(|l| l.hijo.clone())
            .collect()
    };
    let antes = orden(&app, "C01");
    let segunda = antes[1].clone();
    // F5 sin nada bajo el ratón: encima de la partida elegida
    app.sel = Some(("C01".into(), segunda.clone()));
    let ctx = Context::default();
    let mut entrada = RawInput::default();
    entrada.events.push(egui::Event::Key {
        key: egui::Key::F5,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let mut acc = Vec::new();
    let mut out = ctx.run_ui(entrada, |ui| app.tecla_f5(ui.ctx(), &mut acc));
    out.textures_delta.clear();
    assert_eq!(acc.len(), 1);
    app.aplicar(acc);
    let a = app.alta.as_ref().unwrap();
    assert_eq!(a.antes.as_deref(), Some(segunda.as_str()));
    // Lo que haría «Crear partida» en la ventana de alta
    app.aplicar(vec![
        Accion::NuevaPartida {
            capitulo: "C01".into(),
            codigo: "P.NUEVA".into(),
            unidad: "ud".into(),
            resumen: "Nueva".into(),
        },
        Accion::Colocar("C01".into(), "P.NUEVA".into(), segunda.clone()),
    ]);
    let ahora = orden(&app, "C01");
    assert_eq!(ahora[1], "P.NUEVA");
    assert_eq!(ahora[2], segunda);
    // Un solo «Deshacer» la quita
    app.deshacer();
    assert_eq!(orden(&app, "C01"), antes);
    // Línea nueva encima en un descompuesto
    let d = orden(&app, "SR.M2");
    app.aplicar(vec![Accion::Insertar(
        TipoAlta::Linea { padre: "SR.M2".into() },
        d[0].clone(),
    )]);
    assert_eq!(app.alta.as_ref().unwrap().antes.as_deref(), Some(d[0].as_str()));
}

#[test]
fn gg_bi_iva_y_ciego_se_guardan_con_la_obra() {
    let dir = std::env::temp_dir().join(format!("gui-datos-obra-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("obra.sqlite");
    let mut app = Aplicacion::sin_ventana();
    app.gg = dec!(15);
    app.bi = dec!(7.5);
    app.iva = dec!(10);
    app.fichero = Some(ruta.clone());
    app.guardar(false);
    assert!(!app.cambios);
    // Datos de la obra guardados con la revisión
    let a = Almacen::abrir(&ruta).unwrap();
    let rev = a.listar_revisiones().unwrap().last().unwrap().id;
    let d = a.datos_obra(rev).unwrap();
    assert_eq!(d["gg"], "15");
    assert!(!d.contains_key("ciego"));
    drop(a);
    // Al abrir en otra sesión vuelven GG, BI e IVA (no los de por defecto)
    let mut otra = Aplicacion::sin_ventana();
    otra.abrir(ruta.clone());
    assert_eq!((otra.gg, otra.bi, otra.iva), (dec!(15), dec!(7.5), dec!(10)));
    // Un ciego que ya no está en su sitio no impide abrir
    let mut d = d.clone();
    d.insert("ciego".into(), dir.join("no-existe.xlsx").display().to_string());
    otra.aplicar_datos_obra(&d);
    assert!(otra.ciego.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn se_pintan_las_ventanas_sin_pruebas() {
    // Legalización, tarifas de subcontratas, Subcontratar (ratio) y
    // Recursos (dificultad y descuentos): que se abran y se pinten sin
    // romperse con el ejemplo.
    let mut app = Aplicacion::sin_ventana();
    app.ventana_legalizacion = Some(legalizacion::VentanaLegalizacion::abrir(&app.p));
    app.abrir_tarifas();
    let ctx = Context::default();
    for _ in 0..3 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_legalizacion(&c);
            app.ventana_tarifas(&c);
            let mut acc = Vec::new();
            app.pestana_subcontratar(ui, &mut acc);
            app.pestana_recursos(ui, &mut acc);
            app.pestana_resumen(ui, &mut acc);
            assert!(acc.is_empty());
        });
        out.textures_delta.clear();
    }
    assert!(app.ventana_legalizacion.is_some());
    assert!(app.ventana_tarifas.is_some());
}

#[test]
fn autoguardado_y_recuperacion() {
    let dir = std::env::temp_dir().join(format!("gui-autoguardado-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let propia = dir.join(format!("obra-{}.json", std::process::id()));
    let mut app = Aplicacion::sin_ventana();
    app.recuperacion = recuperacion::Recuperacion::en(&dir, 0);
    app.gg = dec!(16);
    app.aplicar(vec![Accion::Precio("MT.TUBO16".into(), dec!(1.30))]);
    assert!(app.cambios);
    let pem = app.calc.pem;
    let ctx = Context::default();
    let fotograma = |app: &mut Aplicacion, t: f64| {
        let entrada = RawInput {
            time: Some(t),
            ..RawInput::default()
        };
        let mut out = ctx.run_ui(entrada, |ui| app.autoguardar(ui.ctx()));
        out.textures_delta.clear();
    };
    // Cerrar la ventana a los pocos segundos de un cambio: copia en el acto
    let mut cierre = RawInput {
        time: Some(0.5),
        ..RawInput::default()
    };
    cierre
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    let mut out = ctx.run_ui(cierre, |ui| app.autoguardar(ui.ctx()));
    out.textures_delta.clear();
    assert!(propia.exists(), "copia al cerrar");
    std::fs::remove_file(&propia).unwrap();
    app.recuperacion = recuperacion::Recuperacion::en(&dir, 0);
    fotograma(&mut app, 1.0);
    assert!(!propia.exists(), "la primera copia, al cabo de un minuto");
    fotograma(&mut app, 30.0);
    assert!(!propia.exists());
    fotograma(&mut app, 62.0);
    assert!(propia.exists(), "copia de recuperación escrita");
    // «Se cierra de golpe»: otra sesión la encuentra y la recupera
    std::fs::rename(&propia, dir.join("obra-1.json")).unwrap();
    let mut otra = Aplicacion::sin_ventana();
    otra.recuperacion = recuperacion::Recuperacion::en(&dir, 0);
    assert_eq!(otra.recuperacion.pendientes.len(), 1);
    let (_, c) = otra.recuperacion.pendientes.remove(0);
    otra.recuperar(c);
    assert!(otra.cambios);
    assert_eq!(otra.calc.pem, pem);
    assert_eq!(otra.gg, dec!(16));
    // Al guardar ya no hay cambios y la copia se borra
    app.fichero = Some(dir.join("obra.sqlite"));
    app.guardar(false);
    std::fs::write(&propia, "x").unwrap();
    fotograma(&mut app, 130.0);
    assert!(!propia.exists(), "sin cambios, la copia sobra");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn avisa_si_otro_tiene_la_obra_abierta() {
    let dir = std::env::temp_dir().join(format!("gui-abierta-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("obra.sqlite");
    let mut app = Aplicacion::sin_ventana();
    app.fichero = Some(ruta.clone());
    app.guardar(false);
    // Al pintar se deja el aviso propio
    let ctx = Context::default();
    let pinta = |app: &mut Aplicacion| {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.aviso_obra_abierta(&c);
            app.ventana_confirmar_abrir(&c);
        });
        out.textures_delta.clear();
    };
    pinta(&mut app);
    let aviso = ppto_db::bloqueo::ruta_aviso(&ruta);
    assert!(aviso.is_file());
    // Otra persona: se pregunta antes de abrir
    let ahora = ppto_db::bloqueo::ahora();
    std::fs::write(
        &aviso,
        format!(r#"{{"usuario":"ana","equipo":"PC-OFICINA","pid":1,"desde":{ahora},"latido":{ahora}}}"#),
    )
    .unwrap();
    let mut otra = Aplicacion::sin_ventana();
    otra.abrir(ruta.clone());
    assert!(otra.fichero.is_none(), "no se abre sin preguntar");
    assert_eq!(otra.confirmar_abrir.as_ref().unwrap().1.usuario, "ana");
    pinta(&mut otra);
    otra.confirmar_abrir = None;
    otra.abrir_sin_preguntar(ruta.clone());
    assert_eq!(otra.fichero.as_ref(), Some(&ruta));
    // Al cerrar la obra (ejemplo nuevo) se quita el aviso propio
    pinta(&mut otra);
    otra.cargar_ejemplo();
    pinta(&mut otra);
    assert!(!aviso.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn se_pinta_toda_la_ventana_en_cada_vista() {
    // Ejemplo y presupuestos aleatorios grandes, en todas las vistas, con
    // una partida, un capítulo o nada seleccionado: sin romperse.
    let ctx = Context::default();
    let mut obras = vec![suelo_radiante()];
    obras.extend((0..6).map(|s| ppto_core::ejemplos::aleatorio(s, true)));
    for p in obras {
        let mut app = Aplicacion::sin_ventana();
        app.cargar_presupuesto(p);
        let primera = app.primera_partida(&app.p.raiz.clone());
        let capitulo = app
            .p
            .concepto(&app.p.raiz)
            .unwrap()
            .descomposicion
            .first()
            .map(|l| (app.p.raiz.clone(), l.hijo.clone()));
        for sel in [primera, capitulo, None] {
            for (vista, _, _) in vistas::VISTAS {
                app.sel = sel.clone();
                app.pestana = vista;
                for _ in 0..2 {
                    let mut out = ctx.run_ui(RawInput::default(), |ui| app.pantalla(ui));
                    out.textures_delta.clear();
                }
            }
        }
    }
}

#[test]
fn registrar_pedido_y_control_de_compras() {
    use obra::{OpObra, PestanaObra};
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    // Desde Informes: «Registrar en la obra»
    app.abrir_informe(informes::TipoInforme::PedidoFabricante);
    let x = ppto_core::pedidos::pedidos(&app.p)
        .unwrap()
        .into_iter()
        .find(|x| x.tipo == ppto_core::pedidos::TipoPedido::Material)
        .unwrap();
    app.registrar
        .borrow_mut()
        .replace((x.clone(), "01/11/2026".into(), "OBRA".into()));
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_informes(&c);
    });
    out.textures_delta.clear();
    assert_eq!(app.p.seguimiento.pedidos.len(), 1);
    let codigo = app.p.seguimiento.pedidos[0].lineas[0].codigo.clone();
    // Obra → Pedidos y Control de compras
    for t in [PestanaObra::Pedidos, PestanaObra::Compras] {
        app.abrir_obra(t);
        for _ in 0..2 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                app.ventana_obra(&c);
            });
            out.textures_delta.clear();
        }
    }
    app.aplicar(vec![
        Accion::Obra(OpObra::EstadoPedido(1, ppto_core::compras::EstadoPedido::Enviado)),
        Accion::Obra(OpObra::Recibido(1, codigo.clone(), dec!(1))),
    ]);
    assert_eq!(app.p.seguimiento.pedidos[0].situacion(), "Recibido en parte");
    let c = app.p.control_compras().unwrap();
    assert_eq!(c.iter().find(|r| r.codigo == codigo).unwrap().recibido, dec!(1));
    // Se deshace
    app.deshacer();
    assert_eq!(app.p.seguimiento.pedidos[0].situacion(), "Enviado");
    app.abrir_obra(PestanaObra::Pedidos);
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_obra(&c);
    });
    out.textures_delta.clear();
}

#[test]
fn coste_real_desde_la_obra() {
    use obra::{OpObra, PestanaObra};
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let g = ppto_core::coste_real::Gasto {
        numero: 0,
        fecha: "01/11/2026".into(),
        tipo: ppto_core::coste_real::TipoGasto::Material,
        proveedor: "Almacén".into(),
        documento: "F-12".into(),
        concepto: "Tubo".into(),
        capitulo: Some("C01".into()),
        horas: None,
        importe: dec!(500),
        pedido: None,
    };
    app.aplicar(vec![Accion::Obra(OpObra::AnotarGasto(Box::new(g)))]);
    assert_eq!(app.p.seguimiento.gastos.len(), 1);
    app.abrir_obra(PestanaObra::CosteReal);
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_obra(&c);
        });
        out.textures_delta.clear();
    }
    let c = app.p.coste_real(app.gg, app.bi).unwrap();
    assert_eq!(c.total.real.material, dec!(500));
    app.aplicar(vec![Accion::Obra(OpObra::BorrarGasto(1))]);
    assert!(app.p.seguimiento.gastos.is_empty());
    app.deshacer();
    assert_eq!(app.p.seguimiento.gastos.len(), 1);
}

#[test]
fn descuento_comercial_y_contratar() {
    use obra::OpObra;
    let dir = std::env::temp_dir().join(format!("gui-contrato-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Aplicacion::sin_ventana();
    app.fichero = Some(dir.join("obra.sqlite"));
    let (venta, _) = app.p.venta_y_descuento(app.gg, app.bi).unwrap();
    let d = ppto_core::venta::DescuentoComercial::cerrar_en(venta, ppto_core::redondear(venta - dec!(100), 0)).unwrap();
    app.aplicar(vec![Accion::Obra(OpObra::Descuento(Some(d)))]);
    let (v2, desc) = app.p.venta_y_descuento(app.gg, app.bi).unwrap();
    assert_eq!(v2, venta, "los precios no cambian");
    assert!(desc > dec!(99) && desc < dec!(101));
    // Se pinta el resumen y la ventana de contratar
    let ctx = Context::default();
    app.ver_contratar = true;
    app.pestana = Pestana::Resumen;
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| app.pantalla(ui));
        out.textures_delta.clear();
    }
    // Contratar: bloquea ventas
    app.aplicar(vec![Accion::Obra(OpObra::Contratar(
        "01/11/2026".into(),
        app.gg,
        app.bi,
    ))]);
    let k = app.p.seguimiento.contrato.clone().unwrap();
    assert_eq!(k.importe, venta - desc);
    assert!(
        app.p
            .conceptos
            .values()
            .filter(|c| c.naturaleza == Naturaleza::Partida)
            .all(|c| c.venta_fija.is_some())
    );
    app.guardar(false);
    app.bloquear_revision_actual();
    assert!(app.revisiones.last().unwrap().bloqueada);
    // PDF de la oferta con la línea de descuento
    let o = app.opciones_pdf_obra();
    let datos = ppto_pdf::datos(&app.p, &o, None).unwrap();
    assert!(
        datos["descuento"]["concepto"]
            .as_str()
            .unwrap()
            .starts_with("Descuento comercial")
    );
    app.aplicar(vec![Accion::Obra(OpObra::AnularContrato)]);
    assert!(app.p.conceptos.values().all(|c| c.venta_fija.is_none()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Pinta las ventanas «Nuevo presupuesto» y «Bases de precios».
fn pintar_ventanas(app: &mut Aplicacion) {
    let ctx = Context::default();
    for _ in 0..2 {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_nuevo(&c);
            app.ventana_bases(&c, &mut acc);
        });
        out.textures_delta.clear();
    }
}

/// «Nuevo…» pregunta qué se presupuesta: elegir la especialidad y «desde
/// cero» crea la obra con su plantilla y la deja orientada a esa especialidad,
/// que se guarda con la obra y se recupera al abrirla.
#[test]
fn nuevo_por_especialidad() {
    use ppto_core::especialidad::Especialidad;
    let mut app = Aplicacion::sin_ventana();
    app.pedir_nuevo();
    pintar_ventanas(&mut app); // primer paso: lista de especialidades
    assert!(app.asistente_nuevo.is_some());
    let mut a = nuevo::AsistenteNuevo::default();
    a.elegir(vec![Especialidad::VentilacionGaraje]);
    app.asistente_nuevo = Some(a);
    pintar_ventanas(&mut app); // segundo paso: ¿de dónde partes?
    assert!(app.asistente_nuevo.is_some(), "sigue abierta hasta elegir");
    app.empezar(nuevo::Inicio::plantilla(Especialidad::VentilacionGaraje));
    assert_eq!(app.especialidades, [Especialidad::VentilacionGaraje]);
    assert!(
        app.p.conceptos.contains_key("P01.01"),
        "ventilador F400 de la plantilla"
    );
    let d = app.datos_obra();
    assert_eq!(d.get("especialidad").map(String::as_str), Some("ventilacion_garaje"));
    // Sin plantilla: obra vacía, pero con su especialidad
    app.empezar(nuevo::Inicio::plantilla(Especialidad::Fontaneria));
    assert_eq!(app.especialidades, [Especialidad::Fontaneria]);
    // En blanco: sin especialidad
    app.empezar(nuevo::Inicio::EnBlanco);
    assert!(app.especialidades.is_empty());
    // Se recupera de los datos de la obra
    app.aplicar_datos_obra(&d);
    assert_eq!(app.especialidades, [Especialidad::VentilacionGaraje]);
    // Abrir un BC3 o un ciego empieza sin especialidad hasta que se elija
    app.cargar_presupuesto(ppto_core::ejemplos::suelo_radiante());
    assert!(app.especialidades.is_empty());
}

/// Oferta de clima y PCI: se marcan las dos, se eligen capítulos y la obra
/// junta las dos plantillas con sus prefijos; las especialidades se guardan
/// con la obra.
#[test]
fn nuevo_con_varias_especialidades() {
    use ppto_core::especialidad::Especialidad;
    let es = vec![Especialidad::Pci, Especialidad::Climatizacion];
    let mut a = nuevo::AsistenteNuevo::default();
    a.elegir(es.clone());
    let todos = a.capitulos.len();
    // Fuera el primer capítulo de clima
    let quitado = a
        .capitulos
        .iter()
        .find(|(e, _)| *e == Especialidad::Climatizacion)
        .copied()
        .unwrap();
    a.capitulos.retain(|c| *c != quitado);
    let mut app = Aplicacion::sin_ventana();
    app.asistente_nuevo = Some(a.clone());
    pintar_ventanas(&mut app); // segundo paso con la lista de capítulos
    app.empezar(nuevo::Inicio::Plantilla(es.clone(), a.capitulos.clone()));
    assert_eq!(app.especialidades, es);
    let caps = &app.p.conceptos["OBRA"].descomposicion;
    assert_eq!(caps.len(), todos - 1 + 2, "C00 y C99 además de los elegidos");
    assert!(!app.p.conceptos.contains_key(&format!("CCL{}", quitado.1)));
    assert!(app.ver_ficha);
    let d = app.datos_obra();
    assert_eq!(d.get("especialidad").map(String::as_str), Some("pci,climatizacion"));
    app.empezar(nuevo::Inicio::EnBlanco);
    app.aplicar_datos_obra(&d);
    assert_eq!(app.especialidades, es);
}

/// Las bases de precios se asignan a una especialidad; en una obra de esa
/// especialidad solo se ofrecen las suyas y las generales.
#[test]
fn bases_por_especialidad() {
    use ppto_core::especialidad::Especialidad;
    let dir = std::env::temp_dir().join(format!("ppto-bases-esp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let carpeta = dir.join("bases");
    std::fs::create_dir_all(&carpeta).unwrap();
    let bc3 = "~V|SOFT|FIEBDC-3/2002|BASE|\r\n~C|BASE##||Base|0|010126|0|\r\n~C|MO1|h|Oficial|30|010126|1|\r\n~D|BASE##|MO1\\1\\1\\|\r\n";
    for n in ["general.bc3", "garaje.bc3", "pci.bc3"] {
        std::fs::write(carpeta.join(n), bc3).unwrap();
    }
    let mut v = bases::VentanaBases::en(Some(carpeta.clone()));
    assert_eq!(v.ficheros_visibles().len(), 3);
    v.fijar_especialidad(&carpeta.join("garaje.bc3"), Some(Especialidad::VentilacionGaraje));
    v.fijar_especialidad(&carpeta.join("pci.bc3"), Some(Especialidad::Pci));
    // Obra de garaje: su base (elegida de entrada) y la general, no la de PCI
    let v = bases::VentanaBases::en_para(Some(carpeta.clone()), &[Especialidad::VentilacionGaraje]);
    let nombres: Vec<String> = v
        .ficheros_visibles()
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(nombres, ["garaje.bc3", "general.bc3"]);
    assert_eq!(v.elegido.as_deref(), Some(carpeta.join("garaje.bc3").as_path()));
    // Sin especialidad, todas
    let mut v = bases::VentanaBases::en_para(Some(carpeta.clone()), &[]);
    assert_eq!(v.ficheros_visibles().len(), 3);
    // La ventana se dibuja con la obra de PCI
    v.obra = vec![Especialidad::Pci];
    v.solo_especialidad = true;
    assert_eq!(v.ficheros_visibles().len(), 2);
    // Obra de garaje y PCI: las bases de las dos y la general
    v.obra = vec![Especialidad::VentilacionGaraje, Especialidad::Pci];
    assert_eq!(v.ficheros_visibles().len(), 3);
    // y se abren todas a la vez, como una sola
    let w = bases::VentanaBases::en_para(
        Some(carpeta.clone()),
        &[Especialidad::VentilacionGaraje, Especialidad::Pci],
    );
    assert!(w.todas);
    let b = w.base.as_ref().unwrap();
    assert_eq!(b.varias, 3);
    assert_eq!(b.nombre(), "3 bases");
    assert_eq!(b.filas.iter().filter(|f| f.codigo == "MO1").count(), 1, "sin repetir");
    // La de la especialidad va antes que la general
    assert_ne!(b.filas.iter().find(|f| f.codigo == "MO1").unwrap().base, "general.bc3");
    v.obra = vec![Especialidad::Pci];
    let mut app = Aplicacion::sin_ventana();
    app.especialidades = vec![Especialidad::Pci];
    app.ventana_bases = Some(v);
    pintar_ventanas(&mut app);
    assert!(app.ventana_bases.is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

/// La ficha de datos del edificio se abre al crear una obra con
/// especialidad, pide los campos de esa especialidad y se guarda con la obra.
#[test]
fn ficha_del_edificio() {
    use ppto_core::especialidad::Especialidad;
    let mut app = Aplicacion::sin_ventana();
    app.empezar(nuevo::Inicio::plantilla(Especialidad::VentilacionGaraje));
    assert!(app.ver_ficha, "paso 3: datos del edificio");
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_ficha(&c);
        });
        out.textures_delta.clear();
    }
    assert!(app.ver_ficha);
    app.ficha.insert("garaje_plazas".into(), dec!(60));
    app.ficha.insert("garaje_superficie_planta".into(), dec!(1200));
    let d = app.datos_obra();
    assert_eq!(d.get("ficha.garaje_plazas").map(String::as_str), Some("60"));
    app.empezar(nuevo::Inicio::EnBlanco);
    assert!(app.ficha.is_empty() && !app.ver_ficha, "en blanco: sin ficha");
    app.aplicar_datos_obra(&d);
    assert_eq!(app.ficha.get("garaje_superficie_planta"), Some(&dec!(1200)));
    assert_eq!(app.especialidades, [Especialidad::VentilacionGaraje]);
}

#[test]
fn emparejar_ciego_con_base_y_recordar() {
    use super::emparejar::VentanaEmparejar;
    use ppto_core::emparejar::Nivel;
    let dir = std::env::temp_dir().join(format!("gui-emparejar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bib = dir.join("biblioteca.json");
    // Base con una rejilla descompuesta (material con tarifa y descuento)
    let mut base = Presupuesto::new("t", "BASE", "Base");
    base.nuevo_capitulo("BASE", "C1", "Rejillas").unwrap();
    base.nueva_partida("C1", "REJ.400", "ud", "Rejilla de retorno Acme 20-H 400x300 instalada")
        .unwrap();
    base.nueva_partida("C1", "REJ.600", "ud", "Rejilla de retorno Acme 20-H 600x300 instalada")
        .unwrap();
    base.nuevo_recurso("MT.R400", "ud", "Rejilla 400x300", Naturaleza::Material, dec!(0))
        .unwrap();
    base.fijar_tarifa_grupo("MT.R400", "Acme", Some("F1"), dec!(100))
        .unwrap();
    base.fijar_descuento_texto("Acme/F1", "40+8").unwrap();
    base.anadir_linea("REJ.400", "MT.R400", dec!(1)).unwrap();
    let base = std::sync::Arc::new(base);
    // Obra (ciego): dos partidas sin precio
    let mut app = Aplicacion::sin_ventana();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "CV", "Ventilación").unwrap();
    app.p
        .nueva_partida("CV", "01.01", "Ud", "REJILLA RETORNO 400 x 300 mm")
        .unwrap();
    app.p.nueva_partida("CV", "01.02", "ud", "Extintor de polvo").unwrap();
    let mut v = VentanaEmparejar::en(
        &app.p,
        std::sync::Arc::clone(&base),
        "base.bc3".into(),
        Some(bib.clone()),
    );
    let f = v.filas.iter().find(|f| f.codigo == "01.01").unwrap();
    assert_eq!((f.candidatos[0].codigo.as_str(), f.nivel()), ("REJ.400", Nivel::Seguro));
    assert_eq!(
        v.filas.iter().find(|f| f.codigo == "01.02").unwrap().nivel(),
        Nivel::Ninguno
    );
    // Asignar las seguras: la partida conserva código y resumen, el neto y el descuento encadenado vienen de la base
    let mut acc = Vec::new();
    // La ventana se pinta
    app.ventana_emparejar = Some(VentanaEmparejar::en(
        &app.p,
        std::sync::Arc::clone(&base),
        "base.bc3".into(),
        None,
    ));
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_emparejar(&c, &mut acc);
        });
        out.textures_delta.clear();
    }
    assert!(acc.is_empty() && app.ventana_emparejar.is_some());
    v.filas.retain(|f| f.codigo == "01.01");
    let parejas = v.sacar(Nivel::Seguro, None);
    assert_eq!(
        parejas,
        vec![("01.01".to_owned(), vec![("REJ.400".to_owned(), dec!(1))])]
    );
    acc.push(Accion::AsignarDeBase {
        origen: std::sync::Arc::clone(&base),
        nombre: "base.bc3".into(),
        parejas,
    });
    app.aplicar(acc);
    let c = app.p.concepto("01.01").unwrap();
    assert_eq!(c.resumen, "REJILLA RETORNO 400 x 300 mm");
    assert_eq!(app.p.precio("01.01").unwrap(), dec!(55.20));
    assert_eq!(app.p.texto_descuento("Acme/F1"), "40+8");
    // Se recuerda: con otra redacción equivalente sale ★ en verde
    let _ = ppto_biblioteca::Biblioteca::modificar(&bib, |b| {
        b.recordar_equivalencia(
            &ppto_core::emparejar::clave("Rejilla de retorno 400x300", "ud"),
            "base.bc3",
            "REJ.600",
            "x",
            &[("REJ.400".into(), dec!(2))],
        )
    });
    let mut obra = Presupuesto::new("t", "O", "O");
    obra.nuevo_capitulo("O", "C", "C").unwrap();
    obra.nueva_partida("C", "P1", "ud", "rejilla de retorno 400 x 300")
        .unwrap();
    let v = VentanaEmparejar::en(&obra, base, "base.bc3".into(), Some(bib));
    let c = &v.filas[0].candidatos[0];
    assert!(c.recordado);
    assert_eq!(c.codigo, "REJ.600");
    // La combinación recordada vuelve compuesta
    assert_eq!(
        v.filas[0].partes(),
        vec![("REJ.600".to_owned(), dec!(1)), ("REJ.400".to_owned(), dec!(2))]
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn atajos_a_la_base_de_precios() {
    assert_eq!(
        super::bases::texto_busqueda("REJILLA RETORNO 400 x 300 mm"),
        "rejilla 400x300"
    );
    assert_eq!(super::bases::texto_busqueda("Tubería de cobre Ø25"), "tuberia");
    let dir = std::env::temp_dir().join(format!("gui-ctrlb-{}", std::process::id()));
    let mut app = Aplicacion::sin_ventana();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "CV", "Ventilación").unwrap();
    app.p
        .nueva_partida("CV", "01.01", "ud", "Rejilla retorno 400x300")
        .unwrap();
    app.sel = Some(("CV".into(), "01.01".into()));
    // Sin bases: Ctrl+B abre la ventana con la búsqueda puesta; «Buscar en la base» avisa
    app.ventana_bases = Some(super::bases::VentanaBases::en(Some(dir.clone())));
    app.bases_con_partida();
    let v = app.ventana_bases.as_ref().unwrap();
    assert_eq!(
        (v.buscar.as_str(), v.filtro),
        ("rejilla 400x300", Some(Naturaleza::Partida))
    );
    app.aplicar(vec![Accion::BuscarEnBase("01.01".into())]);
    assert!(app.ventana_emparejar.is_none());
    // Con una base cargada: emparejar solo esa partida
    let mut base = Presupuesto::new("t", "B", "B");
    base.nuevo_capitulo("B", "C", "C").unwrap();
    base.nueva_partida("C", "REJ.400", "ud", "Rejilla de retorno 400x300")
        .unwrap();
    app.p.nueva_partida("CV", "01.02", "ud", "Otra sin precio").unwrap();
    let w = super::emparejar::VentanaEmparejar::en(&app.p, std::sync::Arc::new(base), "b.bc3".into(), None);
    assert_eq!(w.filas.len(), 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn ventana_clientes_se_pinta() {
    let dir = std::env::temp_dir().join(format!("gui-clientes-{}", std::process::id()));
    let mut app = Aplicacion::sin_ventana();
    let mut v = super::clientes::VentanaClientes::en(Some(dir.join("clientes.json")));
    v.edicion.nombre = "Faba Obras".into();
    v.guardar_edicion();
    app.ventana_clientes = Some(v);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_clientes(&c);
        });
        out.textures_delta.clear();
    }
    assert_eq!(app.ventana_clientes.as_ref().unwrap().clientes.lista.len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn base_sqlite_conserva_tarifa_y_permite_actualizar_la_oferta() {
    use super::emparejar::VentanaEmparejar;
    use ppto_core::emparejar::Nivel;
    let dir = std::env::temp_dir().join(format!("gui-base-sqlite-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Base sintética guardada como .sqlite: material con PVP, familia, 40+8 % y referencia
    let mut b = Presupuesto::new("t", "BASE", "Base sintética");
    b.nuevo_capitulo("BASE", "C", "Rejillas").unwrap();
    b.nueva_partida("C", "REJ.400", "ud", "Rejilla de retorno Acme 400x300")
        .unwrap();
    b.nuevo_recurso("MT.R400", "ud", "Rejilla 400x300", Naturaleza::Material, dec!(0))
        .unwrap();
    b.fijar_tarifa_grupo("MT.R400", "Acme", Some("F1"), dec!(100)).unwrap();
    b.fijar_referencia_tarifa("MT.R400", Some("AC-400")).unwrap();
    b.fijar_descuento_texto("Acme/F1", "40+8").unwrap();
    b.anadir_linea("REJ.400", "MT.R400", dec!(1)).unwrap();
    let origen = dir.join("Base sintetica.sqlite");
    {
        let mut a = Almacen::abrir(&origen).unwrap();
        let id = a.crear_presupuesto("Base sintética").unwrap();
        a.guardar_revision(id, "R1", "prueba", &b).unwrap();
    }
    let mut v = bases::VentanaBases::en(Some(dir.join("bases")));
    v.anadir(&origen);
    assert!(v.ficheros.iter().any(|f| f.ends_with("Base sintetica.sqlite")));
    let base = std::sync::Arc::clone(&v.base.as_ref().unwrap().p);
    assert_eq!(base.precio("REJ.400").unwrap(), dec!(55.20));
    // Ciego emparejado con la base .sqlite
    let mut app = Aplicacion::sin_ventana();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "CV", "Ventilación").unwrap();
    app.p
        .nueva_partida("CV", "01", "ud", "REJILLA RETORNO 400 x 300")
        .unwrap();
    let mut w = VentanaEmparejar::en(
        &app.p,
        std::sync::Arc::clone(&base),
        "Base sintetica.sqlite".into(),
        None,
    );
    let parejas = w.sacar(Nivel::Dudoso, None);
    app.aplicar(vec![Accion::AsignarDeBase {
        origen: base,
        nombre: "Base sintetica.sqlite".into(),
        parejas,
    }]);
    let t = app.p.concepto("MT.R400").unwrap().tarifa.clone().unwrap();
    assert_eq!(
        (t.grupo.as_deref(), t.referencia.as_deref()),
        (Some("F1"), Some("AC-400"))
    );
    assert_eq!(app.p.texto_descuento("Acme/F1"), "40+8");
    // Meses después: tarifa nueva, mismo descuento → la oferta se actualiza sola
    app.aplicar(vec![Accion::TarifaNueva(
        "ACME".into(),
        "2027".into(),
        std::collections::BTreeMap::from([("AC-400".to_owned(), dec!(110))]),
    )]);
    assert_eq!(app.p.precio("01").unwrap(), dec!(60.72));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn ciego_que_no_se_lee_no_deja_la_obra_cambiada() {
    let dir = std::env::temp_dir().join(format!("gui-ciego-mal-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mal = dir.join("no_es_un_excel.xlsx");
    std::fs::write(&mal, b"no es un excel").unwrap();
    let mut app = Aplicacion::sin_ventana();
    let antes = app.p.clone();
    assert!(!app.importar_ciego(mal));
    assert_eq!(app.p, antes);
    assert!(app.ciego.is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// Al guardar, la obra pregunta si pasa sus precios a la biblioteca; al
/// abrir, avisa de los precios distintos de la biblioteca y la obra se
/// actualiza solo si se acepta.
#[test]
fn obra_y_biblioteca_al_guardar_y_al_abrir() {
    use ppto_core::concepto::Naturaleza;
    let dir = std::env::temp_dir().join(format!("gui-sincro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bib = dir.join("biblioteca.ana.json");
    let mut app = Aplicacion::sin_ventana();
    app.ruta_biblioteca = Some(bib.clone());
    app.p
        .nuevo_recurso("M.SINT", "ud", "Artículo sintético", Naturaleza::Material, dec!(0))
        .unwrap();
    app.p.fijar_tarifa_grupo("M.SINT", "FABS", None, dec!(100)).unwrap();
    app.p.fijar_referencia_tarifa("M.SINT", Some("REF1")).unwrap();
    app.p.fijar_descuento("FABS", dec!(40)).unwrap();
    app.fichero = Some(dir.join("obra.sqlite"));
    app.guardar(false);
    // La biblioteca no tiene ni el PVP ni el descuento: pregunta subirlos
    let Some(sincronizar::Sincro::Subir(d)) = &app.sincro else {
        panic!("sin pregunta al guardar")
    };
    assert_eq!(d.len(), 2);
    let p = app.p.clone();
    ppto_biblioteca::Biblioteca::modificar(&bib, |b| b.actualizar_con(&p, "Obra sintética", 2026)).unwrap();
    // Un compañero (otro fichero de la carpeta) sube el PVP más tarde
    std::thread::sleep(std::time::Duration::from_millis(5));
    let otro = dir.join("biblioteca.beto.json");
    ppto_biblioteca::Biblioteca::modificar(&otro, |b| {
        b.cargar_tarifa(
            "FABS",
            "2026",
            2026,
            BTreeMap::from([(
                "REF1".into(),
                ppto_biblioteca::LineaPvp {
                    descripcion: "Artículo sintético".into(),
                    unidad: "ud".into(),
                    pvp: dec!(120),
                    grupo: None,
                    ..Default::default()
                },
            )]),
        )
    })
    .unwrap();
    app.sincro = None;
    app.tras_abrir();
    let Some(sincronizar::Sincro::Bajar(d)) = &app.sincro else {
        panic!("sin aviso al abrir")
    };
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].biblioteca, Some(dec!(120)));
    // La ventana se dibuja y, aceptando, la obra pasa a 120 € de PVP
    let ctx = Context::default();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_sincro(&c);
    });
    out.textures_delta.clear();
    assert!(app.sincro.is_some(), "sigue abierta hasta que se contesta");
    let d = match app.sincro.take() {
        Some(sincronizar::Sincro::Bajar(d)) => d,
        _ => unreachable!(),
    };
    let acciones = Aplicacion::bajar_de_biblioteca(&d);
    app.aplicar(acciones);
    assert_eq!(app.p.conceptos["M.SINT"].tarifa.as_ref().unwrap().pvp, dec!(120));
    assert_eq!(app.p.precio("M.SINT").unwrap(), dec!(72));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Los colores del árbol explican qué significan al pasar el ratón.
#[test]
fn colores_del_arbol_con_explicacion() {
    use ppto_core::concepto::Naturaleza;
    let mut app = Aplicacion::sin_ventana();
    let raiz = app.p.raiz.clone();
    app.p.nuevo_capitulo(&raiz, "CX", "Capítulo sintético").unwrap();
    app.p.nueva_partida("CX", "PX", "ud", "Partida sintética").unwrap();
    app.p
        .nuevo_recurso("M.X", "ud", "Material", Naturaleza::Material, dec!(10))
        .unwrap();
    app.p.anadir_linea("PX", "M.X", dec!(1)).unwrap();
    app.p.nueva_partida("CX", "PV", "ud", "Partida vacía").unwrap();
    app.recalcular();
    assert!(app.explicar_estado("PX").unwrap().starts_with("Naranja"));
    assert!(app.explicar_estado("PV").unwrap().starts_with("Rojo"));
    assert!(app.explicar_estado("CX").unwrap().contains("dentro hay partidas"));
    app.p.fijar_excluida("PV", true).unwrap();
    app.recalcular();
    assert!(app.explicar_estado("PV").unwrap().contains("EXCLUIDA"));
    // Incluida: también tachada, con su rótulo; excluye a «excluida».
    app.p.fijar_incluida("PV", true).unwrap();
    app.recalcular();
    assert!(app.explicar_estado("PV").unwrap().contains("INCLUIDA"));
    assert!(!app.p.conceptos["PV"].excluida);
}

/// Valorar a mano: el buscador encuentra en la obra y en las tarifas de la
/// biblioteca; un artículo de tarifa entra con PVP, grupo, referencia y
/// descuento; Ctrl+D copia el descompuesto anterior; Ctrl+Mayús+↑ va a la
/// anterior sin precio.
#[test]
fn valorar_a_mano_buscador_y_atajos() {
    use std::collections::BTreeMap;
    let mut app = Aplicacion::sin_ventana();
    let mut b = ppto_biblioteca::Biblioteca::default();
    b.cargar_tarifa(
        "FABSINT",
        "2026",
        2026,
        BTreeMap::from([(
            "VFC250".into(),
            ppto_biblioteca::LineaPvp {
                descripcion: "Regulador de caudal circular VFC 250".into(),
                unidad: "ud".into(),
                pvp: dec!(128),
                grupo: Some("REG".into()),
                ..Default::default()
            },
        )]),
    );
    b.fijar_descuento("FABSINT/REG", Some(dec!(50)));
    // Buscador: palabras sueltas, sin tildes
    let r = app.buscar_todo("regulador 250", "SR.M2", Some(&b), false);
    assert_eq!(r.len(), 1, "{r:?}");
    let valorar::Hallazgo::Tarifa(a) = &r[0].0 else {
        panic!()
    };
    assert_eq!(a.neto(), dec!(64));
    assert!(r[0].2.contains("64,00"), "{}", r[0].2);
    assert!(
        !app.buscar_todo("colector", "SR.M2", Some(&b), false).is_empty(),
        "y en la obra"
    );
    // Añadirlo: material con su tarifa y el descuento de la biblioteca
    let acc = app.accion_hallazgo(&r[0].0, "SR.COL8", dec!(2)).unwrap();
    app.aplicar(vec![acc]);
    let m = &app.p.conceptos["M.VFC250"];
    assert_eq!(m.tarifa.as_ref().unwrap().pvp, dec!(128));
    assert_eq!(app.p.precio("M.VFC250").unwrap(), dec!(64));
    assert!(
        app.p.conceptos["SR.COL8"]
            .descomposicion
            .iter()
            .any(|l| l.hijo == "M.VFC250")
    );
    // Ya en la obra: el buscador no lo repite como tarifa
    assert!(
        app.buscar_todo("vfc", "SR.M2", Some(&b), false)
            .iter()
            .all(|(h, _, _)| !matches!(h, valorar::Hallazgo::Tarifa(_)))
    );
    // Ctrl+D: partida nueva sin precio toma el descompuesto de la anterior
    app.aplicar(vec![Accion::NuevaPartida {
        capitulo: "C01".into(),
        codigo: "P9".into(),
        unidad: "ud".into(),
        resumen: "Sin precio".into(),
    }]);
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "P9".into())]);
    app.aplicar(vec![Accion::CopiarDescompuestoAnterior]);
    assert_eq!(
        app.p.conceptos["P9"].descomposicion.len(),
        app.p.conceptos["SR.COL8"].descomposicion.len()
    );
    app.deshacer();
    assert!(app.p.conceptos["P9"].descomposicion.is_empty(), "con deshacer");
    // Anterior sin precio desde la primera: da la vuelta hasta P9
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    app.aplicar(vec![Accion::AnteriorSinPrecio]);
    assert_eq!(app.sel, Some(("C01".into(), "P9".into())));
    // La ventana de alta con el buscador se dibuja
    app.abrir_alta(TipoAlta::Linea { padre: "P9".into() });
    if let Some(x) = app.alta.as_mut() {
        x.bib = Some(std::sync::Arc::new(b));
        x.buscar = "vfc".into();
    }
    let ctx = Context::default();
    let mut acc = Vec::new();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_alta(&c, &mut acc);
    });
    out.textures_delta.clear();
    assert!(app.alta.is_some());
}

#[test]
fn seleccion_y_copia_de_lineas() {
    use ppto_core::fragmento::{Fragmento, SiYaEsta};
    let mut app = Aplicacion::sin_ventana();
    // Dos partidas con descompuesto de la obra de ejemplo
    let orden = app.orden_partidas();
    let con: Vec<String> = orden
        .iter()
        .map(|(_, h)| h.clone())
        .filter(|h| app.p.conceptos[h].descomposicion.len() >= 2)
        .collect();
    assert!(con.len() >= 2);
    let (a, b) = (con[0].clone(), con[1].clone());
    let la: Vec<String> = app.p.conceptos[&a]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    // Clic en la primera y Mayús+clic en la segunda: un bloque de dos
    app.clic_linea(&a, &la[0], egui::Modifiers::NONE);
    app.clic_linea(&a, &la[1], egui::Modifiers::SHIFT);
    assert_eq!(app.lineas_elegidas(&a), la[..2].to_vec());
    // Ctrl+clic quita una
    app.clic_linea(&a, &la[0], egui::Modifiers::CTRL);
    assert_eq!(app.lineas_elegidas(&a), vec![la[1].clone()]);
    assert!(app.lineas_elegidas(&b).is_empty(), "la selección es de una partida");
    app.clic_linea(&a, &la[1], egui::Modifiers::NONE);
    app.clic_linea(&a, &la[0], egui::Modifiers::SHIFT);
    assert!(app.copiar_lineas(&a));
    let f = Fragmento::de_texto(app.copiar_al_sistema.as_deref().unwrap()).unwrap();
    assert!(f.de_partida);
    let antes = app.p.conceptos[&b].descomposicion.len();
    let ya = la[..2]
        .iter()
        .filter(|x| app.p.conceptos[&b].descomposicion.iter().any(|l| &l.hijo == *x))
        .count();
    let mut acciones = Vec::new();
    app.pegar_lineas(f.clone(), vec![b.clone()], &mut acciones);
    if ya > 0 {
        assert!(app.pegado_pendiente.is_some(), "pregunta si ya estaban");
        app.pegado_pendiente = None;
        acciones.push(Accion::PegarLineas(
            Box::new(f.clone()),
            vec![b.clone()],
            SiYaEsta::Dejar,
        ));
    }
    app.aplicar(acciones);
    assert_eq!(app.p.conceptos[&b].descomposicion.len(), antes + 2 - ya);
    app.deshacer();
    assert_eq!(
        app.p.conceptos[&b].descomposicion.len(),
        antes,
        "un solo paso de deshacer"
    );
    // «Copiar a varias partidas»: se pinta y pega en todas las marcadas
    app.abrir_copiar_a(&a);
    let ctx = Context::default();
    let mut acc = Vec::new();
    for _ in 0..2 {
        let mut o = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_copiar_a(&c, &mut acc);
        });
        o.textures_delta.clear();
    }
    assert!(app.copiar_a.is_some());
    // Quitar con el menú (Supr): las dos líneas elegidas
    let n = app.p.conceptos[&a].descomposicion.len();
    let quitar: Vec<Accion> = app
        .lineas_elegidas(&a)
        .into_iter()
        .map(|x| Accion::QuitarLinea(a.clone(), x, false))
        .collect();
    app.aplicar(quitar);
    assert_eq!(app.p.conceptos[&a].descomposicion.len(), n - 2);
    // Se pinta la pestaña con selección sin fallar
    app.sel = Some((String::new(), a.clone()));
    pintar(&mut app);
}

#[test]
fn kits_guardar_buscar_e_insertar() {
    let mut app = Aplicacion::sin_ventana();
    let dir = std::env::temp_dir().join(format!("kits-gui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    app.ruta_biblioteca = Some(dir.join("biblioteca.prueba.json"));
    // Guardar 2 líneas de SR.M2 como kit (datos sintéticos de la obra de ejemplo)
    let la: Vec<String> = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    app.clic_linea("SR.M2", &la[0], egui::Modifiers::NONE);
    app.clic_linea("SR.M2", &la[1], egui::Modifiers::SHIFT);
    app.abrir_guardar_kit("SR.M2");
    let mut v = app.guardar_kit.take().unwrap();
    v.nombre = "Kit sintético".into();
    let k = ppto_biblioteca::Kit {
        nombre: v.nombre,
        unidad: "ud".into(),
        lineas: v.f,
    };
    app.guardar_kit(k);
    let b = ppto_biblioteca::Biblioteca::cargar(app.ruta_biblioteca.as_ref().unwrap());
    assert!(b.kits.contains_key("Kit sintético"));
    // El buscador lo ofrece de las dos formas
    let r = app.buscar_todo("kit sintetico", "SR.COL8", Some(&b), false);
    let kits: Vec<_> = r
        .iter()
        .filter(|(h, ..)| matches!(h, valorar::Hallazgo::Kit(..)))
        .collect();
    assert_eq!(kits.len(), 2);
    // Como líneas sueltas × 3
    let n = app.p.conceptos["SR.COL8"].descomposicion.len();
    let acc = app.accion_hallazgo(&kits[0].0, "SR.COL8", dec!(3)).unwrap();
    app.aplicar(vec![acc]);
    let lin = &app.p.conceptos["SR.COL8"].descomposicion;
    let ya = la[..2]
        .iter()
        .filter(|x| app.p.conceptos["SR.COL8"].descomposicion.iter().any(|l| &l.hijo == *x))
        .count();
    assert_eq!(ya, 2);
    assert!(lin.len() >= n);
    app.deshacer();
    assert_eq!(app.p.conceptos["SR.COL8"].descomposicion.len(), n);
    // Como subpartida ×2, y otra vez: reutiliza la misma subpartida
    let acc = app.accion_hallazgo(&kits[1].0, "SR.COL8", dec!(2)).unwrap();
    app.aplicar(vec![acc]);
    assert_eq!(app.p.conceptos["KIT001"].descomposicion.len(), 2);
    assert_eq!(app.p.conceptos["KIT001"].resumen, "Kit sintético");
    let acc = app.accion_hallazgo(&kits[1].0, "SR.M2", dec!(1)).unwrap();
    app.aplicar(vec![acc]);
    assert!(!app.p.conceptos.contains_key("KIT002"));
    assert!(
        app.p.conceptos["SR.M2"]
            .descomposicion
            .iter()
            .any(|l| l.hijo == "KIT001")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Lo que entra en la obra desde una base trae el PVP de la biblioteca y,
/// si la obra no lo tiene, su descuento; lo que ya estaba no cambia.
#[test]
fn lo_que_viene_de_una_base_se_pone_al_dia_con_la_biblioteca() {
    use ppto_core::concepto::Naturaleza;
    let dir = std::env::temp_dir().join(format!("gui-aldia-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bib = dir.join("biblioteca.ana.json");
    ppto_biblioteca::Biblioteca::modificar(&bib, |b| {
        b.cargar_tarifa(
            "FABS",
            "2026",
            2026,
            BTreeMap::from([(
                "REF1".into(),
                ppto_biblioteca::LineaPvp {
                    descripcion: "Artículo sintético".into(),
                    unidad: "ud".into(),
                    pvp: dec!(120),
                    grupo: None,
                    ..Default::default()
                },
            )]),
        );
        b.fijar_descuento("FABS", Some(dec!(25)));
    })
    .unwrap();
    // Base sintética con el artículo a un PVP viejo
    let mut base = Presupuesto::new("base", "B", "Base sintética");
    base.nuevo_recurso("M.SINT", "ud", "Artículo sintético", Naturaleza::Material, dec!(0))
        .unwrap();
    base.fijar_tarifa_grupo("M.SINT", "FABS", None, dec!(100)).unwrap();
    base.fijar_referencia_tarifa("M.SINT", Some("REF1")).unwrap();
    let mut app = Aplicacion::sin_ventana();
    app.ruta_biblioteca = Some(bib.clone());
    app.aplicar(vec![Accion::CopiarDeBase {
        origen: std::sync::Arc::new(base.clone()),
        nombre: "base_sintetica.bc3".into(),
        codigos: vec!["M.SINT".into()],
        partida: Some("SR.M2".into()),
        con_partidas: false,
    }]);
    let t = app.p.conceptos["M.SINT"].tarifa.clone().unwrap();
    assert_eq!(t.pvp, dec!(120), "PVP de la biblioteca");
    assert_eq!(
        app.p.descuentos.get("FABS"),
        Some(&dec!(25)),
        "descuento de la biblioteca"
    );
    assert_eq!(app.p.precio("M.SINT").unwrap(), dec!(90));
    assert!(app.mensaje.as_ref().unwrap().0.contains("Al día con la biblioteca"));
    // Un solo deshacer quita la copia y la puesta al día
    app.deshacer();
    assert!(!app.p.conceptos.contains_key("M.SINT"));
    assert!(!app.p.descuentos.contains_key("FABS"));
    // Si la obra ya tiene su descuento, se respeta
    app.p.fijar_descuento("FABS", dec!(40)).unwrap();
    app.aplicar(vec![Accion::CopiarDeBase {
        origen: std::sync::Arc::new(base),
        nombre: "base_sintetica.bc3".into(),
        codigos: vec!["M.SINT".into()],
        partida: Some("SR.M2".into()),
        con_partidas: false,
    }]);
    assert_eq!(app.p.descuentos.get("FABS"), Some(&dec!(40)));
    assert_eq!(app.p.precio("M.SINT").unwrap(), dec!(72));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn comprobar_antes_de_valorar_se_pinta() {
    let mut app = Aplicacion::sin_ventana();
    app.abrir_comprobar();
    assert!(app.comprobacion.as_ref().is_some_and(|c| c.partidas > 0));
    let ctx = Context::default();
    for _ in 0..2 {
        let mut o = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_comprobar(&c);
        });
        o.textures_delta.clear();
    }
    assert!(app.comprobacion.is_some());
}

#[test]
fn la_ayuda_se_pinta_en_cada_apartado_y_busca() {
    let mut app = Aplicacion::sin_ventana();
    let ctx = Context::default();
    let n = ayuda::apartados().len();
    for i in 0..n {
        app.abrir_ayuda(None);
        app.ayuda.elegido = i;
        let mut o = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_ayuda(&c);
        });
        o.textures_delta.clear();
    }
    app.abrir_ayuda(Some("carpeta de tarifas"));
    assert!(
        ayuda::apartados()[app.ayuda.elegido]
            .titulo
            .contains("Carpeta de tarifas")
    );
    // Buscar salta al primer apartado que lo nombra
    app.ayuda.elegido = 0;
    app.ayuda.buscar = "kit".into();
    let mut o = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_ayuda(&c);
    });
    o.textures_delta.clear();
    assert!(
        ayuda::apartados()[app.ayuda.elegido]
            .texto
            .to_lowercase()
            .contains("kit")
    );
}

#[test]
fn datos_de_la_obra_con_lo_que_propone_claude() {
    let dir = std::env::temp_dir().join(format!("gui-ficha-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Aplicacion::sin_ventana();
    let r = dir.join("ficha_propuesta.json");
    app.enlace.ruta_ficha = Some(r.clone());
    let obra = ppto_propuestas::clave(&app.p);
    let d = |k: &str, v: &str| ppto_propuestas::DatoPropuesto {
        clave: k.into(),
        valor: v.into(),
        fuente: "Memoria sintética, pág. 1".into(),
        cuando: 0,
    };
    ppto_propuestas::FichaPropuesta::modificar(&r, |f| {
        f.proponer(
            &obra,
            vec![
                d("plantas_bajo", "2"),
                d("direccion", "C/ Sintética 1"),
                d("garaje_plazas", "60"),
            ],
        );
    })
    .unwrap();
    app.ver_ficha = true;
    app.obra_textos.insert("documentos".into(), dir.display().to_string());
    assert!(
        app.revision_documentos()
            .is_some_and(|r| r.subcarpetas.iter().all(|c| !c.existe))
    );
    let ctx = Context::default();
    let mut o = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        app.ventana_ficha(&c);
    });
    o.textures_delta.clear();
    assert_eq!(app.ficha_propuesta.len(), 3);
    // Aceptar dos: entran en la obra y salen de lo propuesto
    let dos: Vec<_> = app
        .ficha_propuesta
        .iter()
        .filter(|x| x.clave != "garaje_plazas")
        .cloned()
        .collect();
    assert_eq!(app.aceptar_ficha(&dos), 2);
    assert_eq!(app.ficha["plantas_bajo"], dec!(2));
    assert_eq!(app.obra_textos["direccion"], "C/ Sintética 1");
    let f = ppto_propuestas::FichaPropuesta::cargar(&r);
    assert_eq!(f.obras[&obra].len(), 1);
    // Se guardan con la obra
    let datos = app.datos_obra();
    assert_eq!(datos["obra.direccion"], "C/ Sintética 1");
    assert_eq!(datos["ficha.plantas_bajo"], "2");
    let mut otra = Aplicacion::sin_ventana();
    otra.aplicar_datos_obra(&datos);
    assert_eq!(otra.obra_textos["direccion"], "C/ Sintética 1");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn comparar_con_obras_parecidas() {
    use ppto_biblioteca::huellas::Estado;
    let dir = std::env::temp_dir().join(format!("gui-parecidas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = Aplicacion::sin_ventana();
    app.ruta_biblioteca = Some(dir.join("biblioteca.prueba.json"));
    app.especialidades = vec![ppto_core::especialidad::Especialidad::Climatizacion];
    // Sin datos de la obra no se guarda huella
    app.guardar_huella();
    assert!(
        ppto_biblioteca::Biblioteca::cargar(app.ruta_biblioteca.as_ref().unwrap())
            .huellas
            .is_empty()
    );
    // Tres obras sintéticas del mismo tipo, de tamaño parecido
    let base = app.p.clone();
    for (i, viv) in [10, 12, 14].into_iter().enumerate() {
        let mut otra = Aplicacion::sin_ventana();
        otra.ruta_biblioteca = app.ruta_biblioteca.clone();
        otra.p = base.clone();
        otra.p.nombre = format!("Sintética {i}");
        otra.especialidades = app.especialidades.clone();
        otra.ficha.insert("viviendas".into(), Decimal::from(viv));
        otra.obra_textos.insert("estado".into(), "Adjudicada".into());
        assert_eq!(otra.estado_oferta(), Estado::Adjudicada);
        otra.guardar_huella();
    }
    let b = ppto_biblioteca::Biblioteca::cargar(app.ruta_biblioteca.as_ref().unwrap());
    assert_eq!(b.huellas.len(), 3);
    app.ficha.insert("viviendas".into(), dec!(12));
    app.abrir_parecidas();
    let c = app.parecidas.clone().unwrap();
    assert_eq!(c.parecidas.len(), 3);
    assert!(c.solo_adjudicadas);
    let r = c.ratios.iter().find(|r| r.nombre == "PEM €/vivienda").unwrap();
    assert!(r.esta.is_some() && r.mediana.is_some());
    // Se pinta
    let ctx = Context::default();
    let mut acc = Vec::new();
    let mut o = ctx.run_ui(RawInput::default(), |ui| {
        let cx = ui.ctx().clone();
        app.ventana_parecidas(&cx, &mut acc);
    });
    o.textures_delta.clear();
    assert!(app.parecidas.is_some());
    // Al guardar la obra se añade su huella
    app.guardar_huella();
    let b = ppto_biblioteca::Biblioteca::cargar(app.ruta_biblioteca.as_ref().unwrap());
    assert_eq!(b.huellas.len(), 4);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn aceptar_propuesta_de_cambios_y_deshacer() {
    use ppto_core::propuesta::{Cambio, Confianza, Contenido, EstadoPropuesta as E, Propuesta};
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::NuevaPartida {
        capitulo: "C01".into(),
        codigo: "P.SOBRA".into(),
        unidad: "ud".into(),
        resumen: "Partida que no procede".into(),
    }]);
    let obra = ppto_propuestas::clave(&app.p);
    app.enlace.bandeja.anadir(
        &obra,
        Propuesta {
            id: 0,
            partida: "cambios: P.SOBRA, SR.COL8".into(),
            contenido: Contenido::Cambios(vec![
                Cambio::Borrar {
                    capitulo: String::new(),
                    partida: "P.SOBRA".into(),
                },
                Cambio::Texto {
                    partida: "SR.COL8".into(),
                    resumen: Some("Colector de 8 vías".into()),
                    texto: None,
                    unidad: None,
                },
            ]),
            confianza: Confianza::Alta,
            justificacion: "no procede".into(),
            autor: "IA".into(),
            estado: E::Pendiente,
            descuentos: Default::default(),
            nueva: None,
        },
    );
    // La tarjeta se pinta sin acciones
    app.enlace.ventana = true;
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let mut acc = Vec::new();
            let c = ui.ctx().clone();
            app.ventana_propuestas(&c, &mut acc);
            assert!(acc.is_empty());
        });
        out.textures_delta.clear();
    }
    app.aplicar(vec![Accion::AceptarPropuesta(1)]);
    assert!(!app.p.conceptos.contains_key("P.SOBRA"));
    assert_eq!(app.p.concepto("SR.COL8").unwrap().resumen, "Colector de 8 vías");
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Aceptada);
    assert!(app.reaplicables().is_empty(), "los cambios no se reaplican");
    app.deshacer();
    assert!(app.p.conceptos.contains_key("P.SOBRA"));
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Pendiente);
}

#[test]
fn escribir_comentario_en_la_hoja_de_medicion() {
    use eframe::egui::{Event, Key, Modifiers};
    let mut app = Aplicacion::sin_ventana();
    let m = app.p.mediciones[&("C01".to_owned(), "SR.M2".to_owned())].clone();
    let ctx = Context::default();
    let mut acciones = Vec::new();
    let pasos: Vec<(Vec<Event>, bool)> = vec![
        (vec![], false),
        // Tab lleva el foco al primer campo: el comentario de la primera línea
        (
            vec![Event::Key {
                key: Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            false,
        ),
        (
            vec![Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }],
            false,
        ),
        (vec![Event::Text("Cubierta".into())], false),
        (vec![Event::Text(" bajo bandeja".into())], false),
        (
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            false,
        ),
        (vec![], false),
    ];
    for (eventos, enfocar) in pasos {
        let entrada = RawInput {
            events: eventos,
            ..Default::default()
        };
        let mut out = ctx.run_ui(entrada, |ui| {
            let _ = enfocar;
            app.hoja_medicion(ui, "C01", "SR.M2", "m2", m.clone(), &mut acciones);
        });
        out.textures_delta.clear();
    }
    let nueva = acciones
        .iter()
        .find_map(|a| match a {
            Accion::Medicion(_, h, m) if h == "SR.M2" => Some(m.clone()),
            _ => None,
        })
        .expect("se confirma el comentario");
    assert_eq!(nueva.lineas[0].comentario, "Cubierta bajo bandeja");
}

#[test]
fn cambiar_codigo_y_renumerar_capitulos() {
    let mut app = Aplicacion::sin_ventana();
    let pem = app.calc.pem;
    // La partida elegida sigue elegida con su código nuevo
    app.aplicar(vec![Accion::Renombrar("SR.M2".into(), "SR-M2".into())]);
    assert!(app.p.conceptos.contains_key("SR-M2"));
    assert_eq!(app.sel.as_ref().map(|s| s.1.as_str()), Some("SR-M2"));
    assert_eq!(app.calc.pem, pem);
    app.deshacer();
    assert!(app.p.conceptos.contains_key("SR.M2"));
    // Un código ocupado no se acepta
    app.aplicar(vec![Accion::Renombrar("SR.M2".into(), "C01".into())]);
    assert!(app.p.conceptos.contains_key("SR.M2"));
    // Renumerar con otro prefijo y deshacer
    app.aplicar(vec![Accion::RenumerarCapitulos("CAP".into())]);
    assert!(app.p.conceptos.contains_key("CAP01"));
    assert_eq!(app.calc.pem, pem);
    app.deshacer();
    assert!(app.p.conceptos.contains_key("C01"));
}

#[test]
fn elegir_varias_partidas_y_moverlas_de_una_vez() {
    let mut app = Aplicacion::sin_ventana();
    let pem = app.calc.pem;
    app.aplicar(vec![Accion::NuevoCapitulo {
        padre: "OBRA".into(),
        codigo: "C02".into(),
        resumen: "Destino".into(),
    }]);
    // Clic en la primera y Mayús + clic en la segunda: el bloque
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    app.aplicar(vec![Accion::ElegirArbol("C01".into(), "SR.COL8".into(), true)]);
    assert_eq!(app.arbol_sel.len(), 2);
    // Ctrl + clic quita una y la vuelve a poner
    app.aplicar(vec![Accion::ElegirArbol("C01".into(), "SR.COL8".into(), false)]);
    assert_eq!(app.arbol_sel.len(), 1);
    app.aplicar(vec![Accion::ElegirArbol("C01".into(), "SR.COL8".into(), false)]);
    let n = app.historial.deshacer.len();
    let v = app
        .arbol_sel
        .iter()
        .map(|(c, h)| Accion::Trasladar(c.clone(), h.clone(), "C02".into(), None))
        .collect();
    app.aplicar(vec![Accion::Lote("mover".into(), v)]);
    assert!(app.p.conceptos["C01"].descomposicion.is_empty());
    assert_eq!(app.p.conceptos["C02"].descomposicion.len(), 2);
    assert_eq!(app.calc.pem, pem);
    assert!(app.arbol_sel.is_empty());
    // Un solo deshacer para todo el lote
    assert_eq!(app.historial.deshacer.len(), n + 1);
    app.deshacer();
    assert_eq!(app.p.conceptos["C01"].descomposicion.len(), 2);
    // Si una falla, no se hace ninguna
    let antes = app.p.clone();
    app.aplicar(vec![Accion::Lote(
        "mover".into(),
        vec![
            Accion::Trasladar("C01".into(), "SR.M2".into(), "C02".into(), None),
            Accion::Trasladar("C01".into(), "NO-EXISTE".into(), "C02".into(), None),
        ],
    )]);
    assert_eq!(app.p, antes);
    assert_eq!(app.historial.deshacer.len(), n);
}

#[test]
fn sustituir_un_recurso_desde_la_interfaz() {
    let mut app = Aplicacion::sin_ventana();
    let de = app.p.conceptos["SR.M2"].descomposicion[0].hijo.clone();
    let por = app
        .p
        .conceptos
        .values()
        .find(|c| {
            c.codigo != de
                && c.naturaleza == app.p.conceptos[&de].naturaleza
                && !app.p.conceptos["SR.M2"]
                    .descomposicion
                    .iter()
                    .any(|l| l.hijo == c.codigo)
        })
        .map(|c| c.codigo.clone())
        .unwrap();
    app.aplicar(vec![Accion::Sustituir(de.clone(), por.clone())]);
    assert!(app.p.padres(&de).is_empty());
    assert!(app.p.conceptos["SR.M2"].descomposicion.iter().any(|l| l.hijo == por));
    app.deshacer();
    assert!(!app.p.padres(&de).is_empty());
}

#[test]
fn certificaciones_del_cliente_con_deshacer() {
    use ppto_core::pedido_cliente::{LineaPedido, PedidoCliente};
    let mut app = Aplicacion::sin_ventana();
    let mut p = PedidoCliente {
        numero: "PED-1".into(),
        lineas: vec![LineaPedido {
            linea: "10".into(),
            descripcion: "Unidad".into(),
            cantidad: Decimal::from(4),
            precio: Decimal::from(100),
            ..Default::default()
        }],
        ..Default::default()
    };
    p.nueva_certificacion("2026-10");
    p.certificaciones[0].origen.insert("10".into(), Decimal::from(2));
    app.aplicar(vec![Accion::PedidosCliente(vec![p])]);
    assert_eq!(
        app.p.seguimiento.pedidos_cliente[0].mes(1).unwrap().total,
        Decimal::from(200)
    );
    assert!(!app.p.seguimiento.esta_vacio());
    app.deshacer();
    assert!(app.p.seguimiento.pedidos_cliente.is_empty());
    app.abrir_pedidos();
    assert!(app.ventana_pedidos.is_some());
    // La ventana se pinta con un pedido y una línea negativa
    app.rehacer();
    assert_eq!(app.p.seguimiento.pedidos_cliente.len(), 1);
    app.ventana_pedidos.as_mut().unwrap().cert = Some(1);
    let ctx = Context::default();
    let mut acciones = Vec::new();
    for _ in 0..2 {
        let mut salida = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_pedidos(&c, &mut acciones);
        });
        salida.textures_delta.clear();
    }
    assert!(app.ventana_pedidos.is_some());
}

#[test]
fn propuestas_de_dos_agentes_en_la_ventana() {
    use ppto_core::propuesta::{Confianza, Contenido, EstadoPropuesta as E, LineaPropuesta, Propuesta};
    let mut app = Aplicacion::sin_ventana();
    let obra = ppto_propuestas::clave(&app.p);
    let prop = |autor: &str, precio| Propuesta {
        id: 0,
        partida: "SR.M2".into(),
        contenido: Contenido::Descompuesto(vec![LineaPropuesta {
            codigo: "MO.OF1F".into(),
            rendimiento: precio,
            naturaleza: None,
            unidad: String::new(),
            resumen: String::new(),
            precio: None,
            pvp: None,
            fabricante: None,
            grupo: None,
        }]),
        confianza: Confianza::Alta,
        justificacion: "x".into(),
        autor: autor.into(),
        estado: E::Pendiente,
        descuentos: Default::default(),
        nueva: None,
    };
    app.enlace.bandeja.anadir(&obra, prop("Claude", dec!(1)));
    let g = app.enlace.bandeja.anadir(&obra, prop("ChatGPT", dec!(2)));
    app.enlace
        .bandeja
        .comentar(g, "Claude", "La tarifa da 30 €.", Some(false));
    assert_eq!(app.enlace.bandeja.desacuerdos(&obra).len(), 1);
    app.enlace.ventana = true;
    let ctx = Context::default();
    let mut acciones = Vec::new();
    for _ in 0..2 {
        let mut salida = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_propuestas(&c, &mut acciones);
        });
        salida.textures_delta.clear();
    }
    // Aceptar una deja la otra rechazada
    app.aplicar(vec![Accion::AceptarPropuesta(g)]);
    assert_eq!(app.enlace.bandeja.buscar(1).unwrap().estado, E::Rechazada);
    assert!(app.enlace.bandeja.desacuerdos(&obra).is_empty());
}

#[test]
fn arranca_sin_el_ejemplo_y_el_ejemplo_va_marcado() {
    let ctx = Context::default();
    let pinta = |app: &mut Aplicacion| {
        for _ in 0..2 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| app.pantalla(ui));
            out.textures_delta.clear();
        }
    };
    let mut app = Aplicacion::sin_ventana();
    app.recientes.anotar_con(
        std::path::Path::new("/no/existe/garaje.sqlite"),
        Some(recientes::InfoReciente {
            nombre: "Garaje 40 plazas".into(),
            cliente: "Constructora".into(),
            estado: "Ofertada".into(),
            fecha: "26/11/2026".into(),
        }),
    );
    // Arranque sin obra: vacío, pantalla de inicio, sin marca de ejemplo
    app.arrancar_vacio();
    assert!(app.inicio && !app.es_ejemplo);
    assert!(!app.p.conceptos.values().any(|c| c.naturaleza == Naturaleza::Partida));
    assert!(!app.datos_obra().contains_key(ppto_propuestas::DATO_EJEMPLO));
    pinta(&mut app);
    // El ejemplo, a propósito: franja y marca para Claude
    app.cargar_ejemplo();
    assert!(app.es_ejemplo && !app.inicio);
    assert!(app.datos_obra().contains_key(ppto_propuestas::DATO_EJEMPLO));
    pinta(&mut app);
    // La marca viaja con los datos de la obra (se guarda y se recupera)
    let d = app.datos_obra();
    let mut otra = Aplicacion::sin_ventana();
    otra.es_ejemplo = false;
    otra.aplicar_datos_obra(&d);
    assert!(otra.es_ejemplo);
    // Presupuesto nuevo: ya no es el ejemplo
    app.nuevo_presupuesto();
    assert!(!app.es_ejemplo && !app.inicio);
}

#[test]
fn peticion_de_precios_por_proveedor_tipo_y_variantes() {
    let mut app = Aplicacion::sin_ventana();
    let dir = std::env::temp_dir().join(format!("ppto-peticion-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    app.obra_textos.insert("documentos".into(), dir.display().to_string());
    app.p.fijar_precio("MT.PANEL", Decimal::ZERO).unwrap();
    app.abrir_peticion();
    let v = app.ventana_peticion.as_ref().unwrap();
    let sin = v.peticiones.iter().find(|x| x.proveedor.is_empty()).unwrap();
    assert!(sin.lineas.iter().any(|l| l.codigo == "MT.PANEL"));
    // Asignar el proveedor (como el botón «Asignar»), con un solo deshacer
    let mut o = app.p.conceptos["MT.PANEL"].origen.clone().unwrap_or_default();
    o.fabricante = "Uponor".into();
    app.aplicar(vec![Accion::Lote(
        "asignar".into(),
        vec![Accion::Origen("MT.PANEL".into(), Some(Box::new(o)), false)],
    )]);
    app.ventana_peticion.as_mut().unwrap().recalcular = true;
    let ctx = Context::default();
    let mut acciones = Vec::new();
    for vista in [false, true] {
        if vista {
            app.ventana_peticion.as_mut().unwrap().vista = super::peticion::Vista::Tipo;
        }
        for _ in 0..2 {
            let mut salida = ctx.run_ui(RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                app.ventana_peticion(&c, &mut acciones);
            });
            salida.textures_delta.clear();
        }
    }
    let v = app.ventana_peticion.as_ref().unwrap();
    let up = v.peticiones.iter().find(|x| x.proveedor == "UPONOR").unwrap();
    assert_eq!(up.lineas.len(), 1);
    // El Excel y el borrador salen solo con su alcance y la variante
    let mut ls = up.lineas.clone();
    ls.push(ppto_core::peticion::variante(&app.p, "SR.M2").unwrap());
    let mut v = app.ventana_peticion.take().unwrap();
    app.enviar_peticiones(&mut v, vec![("UPONOR".into(), ls, String::new())]);
    let r = v.envio.take().unwrap().recv().unwrap();
    assert!(r.is_ok(), "{r:?}");
    let carpeta = dir.join("04 Ofertas").join("Peticiones de precio");
    let nombres: Vec<String> = std::fs::read_dir(&carpeta)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        nombres
            .iter()
            .any(|n| n.starts_with("Petición de precios UPONOR") && n.ends_with(".xlsx"))
    );
    assert!(nombres.iter().any(|n| n.ends_with(".eml")));
    app.deshacer();
    assert!(app.p.conceptos["MT.PANEL"].origen.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn entrar_en_un_material_descomponerlo_y_subir_por_la_ruta() {
    let mut app = Aplicacion::sin_ventana();
    app.sel = Some(("C01".into(), "SR.M2".into()));
    app.pestana = Pestana::Partida;
    pintar(&mut app);
    // Doble clic en la línea del material: se abre como cualquier concepto
    app.aplicar(vec![Accion::Seleccionar("SR.M2".into(), "MT.PANEL".into())]);
    assert_eq!(app.sel, Some(("SR.M2".into(), "MT.PANEL".into())));
    pintar(&mut app);
    // Añadirle una línea lo convierte en compuesto de material (un solo deshacer)
    app.aplicar(vec![Accion::NuevoRecurso {
        codigo: "MT.CLIP".into(),
        unidad: "ud".into(),
        resumen: "Grapa".into(),
        naturaleza: Naturaleza::Material,
        precio: dec!(0.10),
        en: "MT.PANEL".into(),
        cantidad: dec!(4),
    }]);
    let c = &app.p.conceptos["MT.PANEL"];
    assert_eq!(c.clase, Some(Naturaleza::Material));
    assert_eq!(app.calc.precios["MT.PANEL"], dec!(0.40));
    pintar(&mut app);
    // Cambiar la naturaleza desde el desplegable
    app.aplicar(vec![Accion::Naturaleza("MT.PANEL".into(), Naturaleza::Maquinaria)]);
    assert_eq!(app.p.conceptos["MT.PANEL"].clase, Some(Naturaleza::Maquinaria));
    // Subir: a la partida y luego al capítulo (pestaña Presupuesto)
    app.aplicar(vec![Accion::Subir]);
    assert_eq!(app.sel, Some(("C01".into(), "SR.M2".into())));
    app.aplicar(vec![Accion::Subir]);
    assert!(app.pestana == Pestana::Presupuesto);
    assert_eq!(app.capitulo_activo.as_deref(), Some("C01"));
    // Deshacer la naturaleza y el alta: vuelve a ser un material sin líneas
    app.deshacer();
    app.deshacer();
    let c = &app.p.conceptos["MT.PANEL"];
    assert_eq!((c.naturaleza, c.clase), (Naturaleza::Material, None));
    assert!(c.descomposicion.is_empty());
}

#[test]
fn arrastrar_varias_partidas_y_lineas_del_descompuesto() {
    let mut app = Aplicacion::sin_ventana();
    let pem = app.calc.pem;
    app.aplicar(vec![Accion::NuevoCapitulo {
        padre: "OBRA".into(),
        codigo: "C02".into(),
        resumen: "Destino".into(),
    }]);
    // Árbol: dos partidas elegidas; arrastrar una mueve las dos, en orden
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    app.aplicar(vec![Accion::ElegirArbol("C01".into(), "SR.COL8".into(), true)]);
    let a = Arrastre {
        origen: "C01".into(),
        hijo: "SR.COL8".into(),
    };
    let x = app.mover_arrastre(&a, "C02", None).unwrap();
    let n = app.historial.deshacer.len();
    app.aplicar(vec![x]);
    let orden: Vec<_> = app.p.conceptos["C02"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    assert_eq!(orden, ["SR.M2", "SR.COL8"]);
    assert_eq!(app.calc.pem, pem);
    assert_eq!(app.historial.deshacer.len(), n + 1);
    app.deshacer();
    // Descompuesto: la 2.ª y la 3.ª línea, delante de la primera (el % sigue
    // al final, así que el precio no cambia)
    let antes: Vec<String> = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    let movidas = vec![antes[1].clone(), antes[2].clone()];
    let x = trasladar_lineas("SR.M2", &movidas, "SR.M2", Some(&antes[0])).unwrap();
    app.aplicar(vec![x]);
    let ahora: Vec<String> = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    assert_eq!(&ahora[..2], &movidas[..]);
    assert_eq!(&ahora[2], &antes[0]);
    assert_eq!(app.calc.pem, pem);
    // Soltar en otra partida (del árbol): al final de ella; un solo deshacer
    app.deshacer();
    let x = trasladar_lineas("SR.M2", &movidas[..1], "SR.COL8", None).unwrap();
    app.aplicar(vec![x]);
    assert_eq!(
        app.p.conceptos["SR.COL8"]
            .descomposicion
            .last()
            .map(|l| l.hijo.as_str()),
        Some(movidas[0].as_str())
    );
    app.deshacer();
    assert_eq!(
        app.p.conceptos["SR.M2"]
            .descomposicion
            .iter()
            .map(|l| l.hijo.clone())
            .collect::<Vec<_>>(),
        antes
    );
    // Pintar con un arrastre en curso no falla
    app.sel = Some(("C01".into(), "SR.M2".into()));
    pintar(&mut app);
}

/// Fichero soltado en las pruebas (el programa real lo recibe de la ventana).
#[derive(Debug)]
struct FicheroSoltado(std::path::PathBuf);

impl egui::DroppedFile for FicheroSoltado {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

#[test]
fn abrir_obra_bc3_o_ciego_soltando_el_fichero() {
    use super::soltar::{Soltado, tipo_soltado};
    use std::path::Path;
    assert_eq!(tipo_soltado(Path::new("C:/obras/Torre.SQLITE")), Some(Soltado::Obra));
    assert_eq!(tipo_soltado(Path::new("oferta.bc3")), Some(Soltado::Bc3));
    assert_eq!(tipo_soltado(Path::new("ciego.xlsx")), Some(Soltado::Ciego));
    assert_eq!(tipo_soltado(Path::new("plano.dwg")), None);
    // Un BC3 soltado (sin cambios pendientes) se abre como obra nueva
    let dir = std::env::temp_dir().join(format!("ppto-soltar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bc3 = dir.join("soltado.bc3");
    let ex = ppto_bc3::exportar(&ppto_core::ejemplos::suelo_radiante(), &Default::default()).unwrap();
    std::fs::write(&bc3, ex.bytes).unwrap();
    let mut app = Aplicacion::sin_ventana();
    app.nuevo_presupuesto();
    app.cambios = false;
    let ctx = Context::default();
    let entrada = RawInput {
        dropped_files: vec![std::sync::Arc::new(FicheroSoltado(bc3.clone()))],
        ..Default::default()
    };
    let mut s = ctx.run_ui(entrada, |ui| {
        let c = ui.ctx().clone();
        app.recoger_soltados(&c);
    });
    s.textures_delta.clear();
    assert!(app.p.conceptos.contains_key("SR.M2"));
    // Con cambios sin guardar, antes pregunta (no se abre todavía)
    app.cambios = true;
    app.p.nombre = "cambiada".into();
    let entrada = RawInput {
        dropped_files: vec![std::sync::Arc::new(FicheroSoltado(bc3))],
        ..Default::default()
    };
    let mut s = ctx.run_ui(entrada, |ui| {
        let c = ui.ctx().clone();
        app.recoger_soltados(&c);
        app.ventana_soltado(&c);
    });
    s.textures_delta.clear();
    // La obra abierta ya tiene contenido: primero pregunta si añadir o abrir
    assert!(app.soltado_elegir.is_some());
    assert_eq!(app.p.nombre, "cambiada");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn memoria_propone_la_partida_parecida_y_al_usarla_la_recuerda() {
    let mut app = Aplicacion::sin_ventana();
    let dir = std::env::temp_dir().join(format!("memoria-gui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("biblioteca.prueba.json");
    // La obra de ejemplo (datos sintéticos) se guarda en la biblioteca
    let p = app.p.clone();
    ppto_biblioteca::Biblioteca::modificar(&ruta, |b| {
        b.guardar_obra(&p, "Obra sintética", ppto_biblioteca::Origen::Revisado, None)
    })
    .unwrap();
    app.ruta_biblioteca = Some(ruta.clone());
    // Partida nueva sin descomponer con el mismo texto que SR.M2
    let m = app.p.conceptos["SR.M2"].clone();
    app.p
        .insertar(ppto_core::Concepto::partida(
            "NUEVA",
            m.unidad.clone(),
            m.resumen.clone(),
            vec![],
        ))
        .unwrap();
    app.p.colgar("C01", "NUEVA", None).unwrap();
    app.recalcular();
    app.sel = Some(("C01".into(), "NUEVA".into()));
    pintar(&mut app);
    let primera = app.memoria.as_ref().expect("el panel se abre solo").v[0].clone();
    assert_eq!(primera.codigo, "SR.M2");
    assert!(primera.puntos >= 70, "{primera:?}");
    // «Usar» pega su descompuesto y lo recuerda
    let c = app.p.conceptos["NUEVA"].clone();
    let bib = ppto_biblioteca::Biblioteca::cargar(&ruta);
    let mut acc = Vec::new();
    app.usar_memoria(&bib, "SR.M2", &c, &mut acc);
    app.aplicar(acc);
    assert_eq!(app.p.conceptos["NUEVA"].descomposicion.len(), m.descomposicion.len());
    let s = ppto_biblioteca::Biblioteca::cargar(&ruta).memoria(&m.resumen, "", &m.unidad, 3);
    assert!(s[0].recordada && s[0].codigo == "SR.M2");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn memoria_por_significado_con_modelo_cargado() {
    use ppto_biblioteca::memoria::Significado;
    let mut app = Aplicacion::sin_ventana();
    let dir = std::env::temp_dir().join(format!("memoria-sig-gui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("biblioteca.prueba.json");
    let p = app.p.clone();
    ppto_biblioteca::Biblioteca::modificar(&ruta, |b| {
        b.guardar_obra(&p, "Obra sintética", ppto_biblioteca::Origen::Revisado, None)
    })
    .unwrap();
    app.ruta_biblioteca = Some(ruta.clone());
    let m = app.p.conceptos["SR.M2"].clone();
    app.p
        .insertar(ppto_core::Concepto::partida(
            "NUEVA",
            m.unidad.clone(),
            "Climatización bajo pavimento",
            vec![],
        ))
        .unwrap();
    app.p.colgar("C01", "NUEVA", None).unwrap();
    app.recalcular();
    app.sel = Some(("C01".into(), "NUEVA".into()));
    // Sin modelo: por palabras no la encuentra, y ofrece descargarlo
    pintar(&mut app);
    assert!(app.memoria.as_ref().unwrap().v.iter().all(|s| s.codigo != "SR.M2"));
    assert!(app.significado.listo.is_none());
    // Con un modelo (sintético) cargado: la encuentra por significado
    let v = |x: [f32; 2]| x.to_vec();
    let modelo = ppto_semantica::Modelo::de_vocabulario(&[
        ("[UNK]", v([0.0, 0.0])),
        ("suelo", v([1.0, 0.1])),
        ("radiante", v([0.9, 0.2])),
        ("calefaccion", v([0.95, 0.15])),
        ("climatizacion", v([0.9, 0.1])),
        ("pavimento", v([1.0, 0.15])),
        ("colector", v([0.0, 1.0])),
    ])
    .unwrap();
    let b = ppto_biblioteca::Biblioteca::cargar(&ruta);
    app.significado.listo = Some(std::sync::Arc::new(Significado::preparar(
        std::sync::Arc::new(modelo),
        &b,
        None,
    )));
    pintar(&mut app);
    let s = &app.memoria.as_ref().unwrap().v;
    let sr = s.iter().find(|x| x.codigo == "SR.M2").expect("por significado");
    assert!(sr.significado.unwrap() >= 90, "{sr:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn legalizacion_en_modo_sencillo_decide_el_documento() {
    let mut app = Aplicacion::sin_ventana();
    let mut v = legalizacion::VentanaLegalizacion::abrir(&app.p);
    v.modo_sencillo_de_prueba();
    app.ventana_legalizacion = Some(v);
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            app.ventana_legalizacion(&c);
        });
        out.textures_delta.clear();
    }
    // Colegio de 5.000 m² con BIE: el programa pasa solo a proyecto
    assert_eq!(
        app.ventana_legalizacion.as_ref().unwrap().documento(),
        ppto_legalizacion::Documento::Proyecto
    );
}

#[test]
fn legalizacion_sin_baremo_aplica_las_tasas_publicas() {
    let app = Aplicacion::sin_ventana();
    let mut v = legalizacion::VentanaLegalizacion::abrir(&app.p);
    // Memoria RITE de otro uso en Madrid, 2026: 6,24 €
    if ppto_biblioteca::anio(&ppto_biblioteca::hoy()) == 2026 {
        assert_eq!(v.tasa_rite_sin_baremo(), Some(rust_decimal::Decimal::new(624, 2)));
    } else {
        assert!(v.tasa_rite_sin_baremo().is_some());
    }
}

/// Pinta la pestaña Partida con unos eventos de teclado; con `enfocar`, antes
/// pone el foco en el campo del código.
fn teclear_en_codigo(
    app: &mut Aplicacion,
    ctx: &Context,
    enfocar: Option<&str>,
    eventos: Vec<egui::Event>,
) -> Vec<Accion> {
    if let Some(c) = enfocar {
        let id = partida::id_campo_codigo(c);
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let mut acciones = Vec::new();
    let entrada = RawInput {
        events: eventos,
        ..Default::default()
    };
    let mut out = ctx.run_ui(entrada, |ui| {
        egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_partida(ui, &mut acciones));
    });
    out.textures_delta.clear();
    acciones
}

fn tecla(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn cambiar_el_codigo_escribiendo_en_la_ficha_de_la_partida() {
    use egui::{Key, Modifiers};
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    let pem = app.calc.pem;
    let ctx = Context::default();
    assert!(teclear_en_codigo(&mut app, &ctx, None, vec![]).is_empty());
    assert!(teclear_en_codigo(&mut app, &ctx, Some("SR.M2"), vec![]).is_empty());
    assert!(
        ctx.memory(|m| m.has_focus(partida::id_campo_codigo("SR.M2"))),
        "el código es un campo"
    );
    // Escribir el nuevo y pulsar Intro
    let mut acciones = teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![tecla(Key::A, Modifiers::COMMAND), egui::Event::Text("12.02".into())],
    );
    assert!(acciones.is_empty(), "no cambia hasta Intro");
    acciones.extend(teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    ));
    assert!(
        acciones
            .iter()
            .any(|a| matches!(a, Accion::Renombrar(v, n) if v == "SR.M2" && n == "12.02")),
        "Intro cambia el código"
    );
    app.aplicar(acciones);
    assert!(app.p.conceptos.contains_key("12.02"));
    assert!(!app.p.conceptos.contains_key("SR.M2"));
    assert_eq!(app.sel.as_ref().map(|s| s.1.as_str()), Some("12.02"));
    assert_eq!(app.calc.pem, pem);
    // El campo enseña ya el código nuevo y se puede volver a cambiar
    assert!(teclear_en_codigo(&mut app, &ctx, None, vec![]).is_empty());
    app.deshacer();
    assert!(app.p.conceptos.contains_key("SR.M2"));
}

#[test]
fn esc_en_el_codigo_de_la_partida_no_cambia_nada() {
    use egui::{Key, Modifiers};
    let mut app = Aplicacion::sin_ventana();
    app.aplicar(vec![Accion::Seleccionar("C01".into(), "SR.M2".into())]);
    let ctx = Context::default();
    teclear_en_codigo(&mut app, &ctx, None, vec![]);
    teclear_en_codigo(&mut app, &ctx, Some("SR.M2"), vec![]);
    let mut acciones = teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![tecla(Key::A, Modifiers::COMMAND), egui::Event::Text("OTRO".into())],
    );
    acciones.extend(teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    ));
    acciones.extend(teclear_en_codigo(&mut app, &ctx, None, vec![]));
    assert!(
        !acciones.iter().any(|a| matches!(a, Accion::Renombrar(..))),
        "Esc no cambia"
    );
    // Vacío o igual tampoco
    teclear_en_codigo(&mut app, &ctx, Some("SR.M2"), vec![]);
    let mut acciones = teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![
            tecla(Key::A, Modifiers::COMMAND),
            tecla(Key::Backspace, Modifiers::NONE),
        ],
    );
    acciones.extend(teclear_en_codigo(
        &mut app,
        &ctx,
        None,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    ));
    assert!(!acciones.iter().any(|a| matches!(a, Accion::Renombrar(..))));
    assert!(app.p.conceptos.contains_key("SR.M2"));
}

#[test]
fn codigo_no_valido_u_ocupado_avisa_y_no_cambia() {
    let mut app = Aplicacion::sin_ventana();
    let antes = app.p.conceptos.len();
    // Carácter reservado del BC3, código ocupado y espacios
    for nuevo in ["12|01", "C01", "SR.COL8"] {
        app.aplicar(vec![Accion::Renombrar("SR.M2".into(), nuevo.into())]);
        assert!(app.p.conceptos.contains_key("SR.M2"), "{nuevo} no debe aceptarse");
    }
    assert_eq!(app.p.conceptos.len(), antes);
    // Con espacios alrededor se recorta
    app.aplicar(vec![Accion::Renombrar("SR.M2".into(), "  12.01 ".into())]);
    assert!(app.p.conceptos.contains_key("12.01"));
}

#[test]
fn el_menu_de_una_partida_en_el_arbol_trae_codigo() {
    let ctx = Context::default();
    let mut acciones = Vec::new();
    let mut textos = Vec::new();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            menu_linea(ui, "C01", "SR.M2", false, &mut acciones);
        });
        out.textures_delta.clear();
        for s in &out.shapes {
            if let egui::epaint::Shape::Text(t) = &s.shape {
                textos.push(t.galley.text().to_owned());
            }
        }
    }
    assert!(textos.iter().any(|t| t == "Código:"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "Cambiar"), "{textos:?}");
    assert!(acciones.is_empty());
}

#[test]
fn cabecera_con_pem_y_venta() {
    use obra::OpObra;
    let mut app = Aplicacion::sin_ventana();
    let (venta, _) = app.p.venta_y_descuento(app.gg, app.bi).unwrap();
    assert!(venta > app.calc.pem, "con GG y BI la venta pasa del PEM");
    assert_eq!(app.venta_obra(), venta);
    // Cambiar los GG en Resumen se ve sin recalcular la obra
    app.gg += dec!(5);
    let (v2, _) = app.p.venta_y_descuento(app.gg, app.bi).unwrap();
    assert!(v2 > venta);
    assert_eq!(app.venta_obra(), v2);
    // El descuento comercial se resta
    app.aplicar(vec![Accion::Obra(OpObra::Descuento(Some(
        ppto_core::venta::DescuentoComercial::porcentaje(dec!(10)),
    )))]);
    let (v3, desc) = app.p.venta_y_descuento(app.gg, app.bi).unwrap();
    assert!(desc > Decimal::ZERO);
    assert_eq!(app.venta_obra(), v3 - desc);
    // Se pinta la barra superior
    let ctx = Context::default();
    for _ in 0..2 {
        let mut out = ctx.run_ui(RawInput::default(), |ui| app.pantalla(ui));
        out.textures_delta.clear();
    }
}

#[test]
fn juntar_varias_fuentes_en_una_obra_soltando_bc3_y_obras() {
    use std::path::Path;
    let dir = std::env::temp_dir().join(format!("ppto-anadir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Fuente 1: un BC3 de otra obra (sintética)
    let otra = ppto_core::ejemplos::aleatorio(7, false);
    let pem_otra = Calculo::de(&otra).pem;
    let bc3 = dir.join("fuente1.bc3");
    std::fs::write(&bc3, ppto_bc3::exportar(&otra, &Default::default()).unwrap().bytes).unwrap();
    // Fuente 2: una obra .sqlite (sintética)
    let tercera = ppto_core::ejemplos::aleatorio(11, false);
    let pem_tercera = Calculo::de(&tercera).pem;
    let sqlite = dir.join("fuente2.sqlite");
    {
        let mut a = Almacen::abrir(&sqlite).unwrap();
        let id = a.crear_presupuesto("Fuente 2").unwrap();
        a.guardar_revision(id, "R1", "prueba", &tercera).unwrap();
    }
    // Obra propia abierta con contenido
    let mut app = Aplicacion::sin_ventana();
    app.es_ejemplo = false;
    assert!(app.obra_con_contenido());
    let pem = app.calc.pem;
    let caps = app.p.conceptos[&app.p.raiz].descomposicion.len();
    let n_otra = otra.conceptos[&otra.raiz].descomposicion.len();
    let n_tercera = tercera.conceptos[&tercera.raiz].descomposicion.len();
    // Soltar el BC3 pregunta; «Añadir» lo junta sin cerrar la obra
    let ctx = Context::default();
    let entrada = RawInput {
        dropped_files: vec![std::sync::Arc::new(FicheroSoltado(bc3.clone()))],
        ..Default::default()
    };
    let mut s = ctx.run_ui(entrada, |ui| {
        let c = ui.ctx().clone();
        app.recoger_soltados(&c);
    });
    s.textures_delta.clear();
    assert_eq!(app.soltado_elegir.as_deref(), Some(bc3.as_path()));
    assert!(app.soltado_pendiente.is_none());
    app.soltado_elegir = None;
    assert!(app.anadir_obra(&bc3));
    assert_eq!(app.p.conceptos[&app.p.raiz].descomposicion.len(), caps + n_otra);
    let pem1 = app.calc.pem;
    assert!(pem1 > pem, "suma la otra obra");
    // Y la obra .sqlite encima: tres fuentes en una
    assert!(app.anadir_obra(&sqlite));
    assert_eq!(
        app.p.conceptos[&app.p.raiz].descomposicion.len(),
        caps + n_otra + n_tercera
    );
    assert!(app.calc.pem > pem1);
    // Con códigos distintos el PEM es la suma exacta
    let mut sin_choques = true;
    for c in otra.conceptos.keys().chain(tercera.conceptos.keys()) {
        if ppto_core::ejemplos::suelo_radiante().conceptos.contains_key(c) && c != &otra.raiz {
            sin_choques = false;
        }
    }
    if sin_choques {
        assert_eq!(app.calc.pem, pem + pem_otra + pem_tercera);
    }
    // Cada añadido se deshace de una vez
    app.deshacer();
    assert_eq!(app.calc.pem, pem1);
    app.deshacer();
    assert_eq!(app.calc.pem, pem);
    // Un fichero que no es obra ni BC3 no se añade
    assert!(!app.anadir_obra(Path::new("plano.dwg")));
    let _ = std::fs::remove_dir_all(&dir);
}

fn textos_pintados(out: &egui::FullOutput) -> Vec<String> {
    out.shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn la_ficha_de_un_material_de_tarifa_ensena_pvp_y_descuento() {
    let mut app = Aplicacion::sin_ventana();
    let mat = app.p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .find(|h| app.p.conceptos[h].naturaleza == Naturaleza::Material)
        .expect("un material en SR.M2");
    app.p.fijar_tarifa_grupo(&mat, "Acme", None, dec!(100)).unwrap();
    app.p.fijar_descuento("Acme", dec!(50)).unwrap();
    app.recalcular();
    app.aplicar(vec![Accion::Seleccionar("SR.M2".into(), mat.clone())]);
    let ctx = Context::default();
    let mut textos = Vec::new();
    for _ in 0..2 {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_partida(ui, &mut acc));
        });
        out.textures_delta.clear();
        textos = textos_pintados(&out);
        assert!(acc.is_empty());
    }
    assert!(textos.iter().any(|t| t == "PVP 100,00 € −"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "50"), "descuento editable");
    assert!(textos.iter().any(|t| t == "% ACME ="), "clave del descuento a la vista");
    assert_eq!(app.p.conceptos[&mat].precio, dec!(50));
    // Cambiarlo (lo que manda la celda) recalcula el neto
    app.aplicar(vec![Accion::Descuento("Acme".into(), vec![dec!(40), dec!(10)])]);
    assert_eq!(app.p.conceptos[&mat].precio, dec!(54));
}

#[test]
fn menu_de_clic_derecho_en_los_textos_copia_pega_y_selecciona() {
    use super::menu_texto::{Orden, aplicar};
    let ctx = Context::default();
    let id = egui::Id::new("campo");
    let mut texto = String::from("Suministro y colocación");
    let pinta = |ev: Vec<egui::Event>, o: Option<Orden>, texto: &mut String| {
        let mut out = ctx.run_ui(
            RawInput {
                events: ev,
                ..Default::default()
            },
            |ui| {
                ui.add(egui::TextEdit::multiline(texto).id(id));
                if let Some(o) = o {
                    aplicar(ui.ctx(), id, texto.chars().count(), o);
                }
            },
        );
        out.textures_delta.clear();
        out
    };
    pinta(vec![], None, &mut texto);
    // Seleccionar todo + Copiar: el campo recupera el foco y pide copiar al sistema
    pinta(vec![], Some(Orden::Todo), &mut texto);
    let out = pinta(vec![], Some(Orden::Copiar), &mut texto);
    assert!(ctx.memory(|m| m.has_focus(id)));
    let pide = |out: &egui::FullOutput, c: egui::ViewportCommand| {
        out.viewport_output.values().any(|v| v.commands.contains(&c))
    };
    assert!(pide(&out, egui::ViewportCommand::RequestCopy));
    // Lo que el sistema devuelve (Ctrl+C) copia la selección entera
    let out = pinta(vec![egui::Event::Copy], None, &mut texto);
    assert!(
        out.platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText("Suministro y colocación".into()))
    );
    // Pegar: pide pegar y lo pegado sustituye a la selección
    let out = pinta(vec![], Some(Orden::Pegar), &mut texto);
    assert!(pide(&out, egui::ViewportCommand::RequestPaste));
    pinta(vec![egui::Event::Paste("Válvula".into())], None, &mut texto);
    assert_eq!(texto, "Válvula");
}

#[test]
fn las_persianas_de_la_ficha_se_recuerdan_al_cambiar_de_partida() {
    let mut app = Aplicacion::sin_ventana();
    let partidas: Vec<(String, String)> = app.orden_partidas().into_iter().take(2).collect();
    assert_eq!(partidas.len(), 2);
    let ctx = Context::default();
    let pinta = |app: &mut Aplicacion, ev: Vec<egui::Event>| {
        let mut acc = Vec::new();
        let mut out = ctx.run_ui(
            RawInput {
                events: ev,
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default_margins().show(ui, |ui| app.pestana_partida(ui, &mut acc));
            },
        );
        out.textures_delta.clear();
        out
    };
    let pos = |out: &egui::FullOutput, empieza: &str| {
        out.shapes.iter().find_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) if t.galley.text().starts_with(empieza) => {
                Some(t.pos + t.galley.rect.center().to_vec2())
            }
            _ => None,
        })
    };
    let clic = |p: egui::Pos2| {
        vec![
            egui::Event::PointerMoved(p),
            egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ]
    };
    app.aplicar(vec![Accion::Seleccionar(partidas[0].0.clone(), partidas[0].1.clone())]);
    pinta(&mut app, vec![]);
    let out = pinta(&mut app, vec![]);
    assert!(pos(&out, "Coste directo").is_some(), "abierta al principio");
    assert!(pos(&out, "Precio descompuesto").is_some());
    // Cerrar «Coste → Venta» y «Texto descriptivo»
    let p = pos(&out, "Coste ").unwrap();
    pinta(&mut app, clic(p));
    for _ in 0..30 {
        pinta(&mut app, vec![]); // animación
    }
    let out = pinta(&mut app, vec![]);
    let p = pos(&out, "Texto descriptivo").unwrap();
    pinta(&mut app, clic(p));
    for _ in 0..30 {
        pinta(&mut app, vec![]); // animación
    }
    // Otra partida: siguen cerradas
    app.aplicar(vec![Accion::Seleccionar(partidas[1].0.clone(), partidas[1].1.clone())]);
    for _ in 0..5 {
        pinta(&mut app, vec![]);
    }
    let out = pinta(&mut app, vec![]);
    assert!(pos(&out, "Coste directo").is_none(), "coste y venta sigue recogida");
    let texto = app.p.conceptos[&partidas[1].1].texto.clone().unwrap_or_default();
    let hay_texto = |out: &egui::FullOutput| {
        out.shapes.iter().any(|s| {
            matches!(&s.shape,
            egui::epaint::Shape::Text(t) if !texto.is_empty() && t.galley.text() == texto)
        })
    };
    assert!(!hay_texto(&out), "texto sigue recogido");
    assert!(pos(&out, "Texto descriptivo").is_some());
    // Al abrirla de nuevo se ve el texto
    let p = pos(&out, "Texto descriptivo").unwrap();
    pinta(&mut app, clic(p));
    for _ in 0..30 {
        pinta(&mut app, vec![]);
    }
    let out = pinta(&mut app, vec![]);
    assert!(hay_texto(&out), "abierta enseña el texto");
}

#[test]
fn dos_tecnicos_en_la_misma_obra_se_juntan_al_guardar() {
    let dir = std::env::temp_dir().join(format!("ppto-equipo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("obra.sqlite");
    {
        let mut a = Almacen::abrir(&ruta).unwrap();
        let id = a.crear_presupuesto("Obra de equipo").unwrap();
        a.guardar_revision(id, "R1", "jefe", &ppto_core::ejemplos::suelo_radiante())
            .unwrap();
    }
    let mut ana = Aplicacion::sin_ventana();
    let mut luis = Aplicacion::sin_ventana();
    ana.abrir_sin_preguntar(ruta.clone());
    luis.abrir_sin_preguntar(ruta.clone());
    let mat = ana
        .p
        .conceptos
        .values()
        .find(|c| c.naturaleza == Naturaleza::Material && c.descomposicion.is_empty())
        .unwrap()
        .codigo
        .clone();
    let partida = "SR.M2".to_owned();
    // Ana cambia un precio y guarda primero
    ana.aplicar(vec![Accion::Precio(mat.clone(), dec!(77))]);
    ana.guardar(false);
    assert!(ana.juntado.is_none(), "nadie había guardado antes");
    // Luis cambia el texto de una partida y guarda después: se junta
    luis.aplicar(vec![Accion::Texto(partida.clone(), "Texto de Luis".into())]);
    luis.guardar(false);
    let j = luis.juntado.clone().expect("se juntan los cambios de Ana");
    assert!(j.conflictos.is_empty());
    assert_eq!(luis.p.conceptos[&mat].precio, dec!(77), "Luis ve el precio de Ana");
    assert_eq!(luis.p.conceptos[&partida].texto.as_deref(), Some("Texto de Luis"));
    // Lo guardado (R3) lleva las dos cosas
    let a = Almacen::abrir(&ruta).unwrap();
    let revs = a.listar_revisiones().unwrap();
    assert_eq!(revs.len(), 3);
    let r3 = a.cargar_revision(revs.last().unwrap().id).unwrap();
    assert_eq!(r3.conceptos[&mat].precio, dec!(77));
    assert_eq!(r3.conceptos[&partida].texto.as_deref(), Some("Texto de Luis"));
    drop(a);
    // Ana, que no sabe de R3, cambia el mismo precio que... nadie: sin conflicto.
    // Ahora los dos cambian el mismo precio distinto
    luis.juntado = None;
    ana.aplicar(vec![Accion::Precio(mat.clone(), dec!(80))]);
    luis.aplicar(vec![Accion::Precio(mat.clone(), dec!(81))]);
    luis.guardar(false);
    assert!(luis.juntado.is_none(), "Luis tenía la última");
    ana.guardar(false);
    let j = ana.juntado.clone().expect("Ana junta lo de Luis");
    assert_eq!(j.conflictos.len(), 1);
    assert_eq!(ana.p.conceptos[&mat].precio, dec!(80), "se queda lo de Ana");
    assert_eq!(
        ana.p.conceptos[&partida].texto.as_deref(),
        Some("Texto de Luis"),
        "y recibe el texto de Luis"
    );
    // Ana elige el de Luis en la ventana
    let ctx = Context::default();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let c = ui.ctx().clone();
        ana.ventana_juntado(&c);
    });
    out.textures_delta.clear();
    let c = j.conflictos[0].clone();
    ana.p = ppto_core::fusion::usar_suyo(&ana.p, &c).unwrap();
    assert_eq!(ana.p.conceptos[&mat].precio, dec!(81));
    let _ = std::fs::remove_dir_all(&dir);
}
