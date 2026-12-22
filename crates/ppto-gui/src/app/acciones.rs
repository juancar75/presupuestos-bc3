// SPDX-License-Identifier: GPL-3.0-or-later
//! Aplicar los cambios pedidos desde la interfaz (con deshacer y rehacer).

use super::*;

impl Aplicacion {
    pub(super) fn aplicar(&mut self, acciones: Vec<Accion>) {
        for a in acciones {
            let guardado = match describir(&a) {
                Some(_) if self.en_lote => false,
                Some((que, grupo)) => self.historial.antes(&self.p, que, grupo),
                None => {
                    if !matches!(
                        a,
                        Accion::Seleccionar(..)
                            | Accion::Subir
                            | Accion::IrCapitulo(_)
                            | Accion::Navegar(_)
                            | Accion::SiguienteSinPrecio
                            | Accion::AnteriorSinPrecio
                            | Accion::CapituloActivo(_)
                            | Accion::ElegirArbol(..)
                            | Accion::DejarDeElegir
                            | Accion::PedirSustituir(_)
                            | Accion::PedirPropuesta(_)
                    ) {
                        self.historial.grupo = None;
                    }
                    false
                }
            };
            // Lo que trae recursos de fuera: se ponen al día con la biblioteca
            let antes: Option<std::collections::BTreeSet<String>> = matches!(
                a,
                Accion::CopiarDeBase { .. }
                    | Accion::AsignarDeBase { .. }
                    | Accion::PegarFragmento(..)
                    | Accion::PegarLineas(..)
                    | Accion::InsertarKit(..)
            )
            .then(|| self.p.conceptos.keys().cloned().collect());
            let r = match a {
                Accion::ElegirArbol(padre, hijo, bloque) => {
                    self.elegir_arbol(padre, hijo, bloque);
                    continue;
                }
                Accion::DejarDeElegir => {
                    self.arbol_sel.clear();
                    continue;
                }
                Accion::PedirSustituir(c) => {
                    self.sustituir = Some(sustituir::FormSustituir::new(c));
                    continue;
                }
                Accion::PedirPropuesta(v) => {
                    self.pedir_propuesta(&v);
                    continue;
                }
                Accion::Lote(_, v) => {
                    let copia = self.p.clone();
                    let errores = self.errores_lote;
                    let n = v.len();
                    self.en_lote = true;
                    self.aplicar(v);
                    self.en_lote = false;
                    if self.errores_lote > errores {
                        self.p = copia;
                        let m = self.mensaje.as_ref().map(|(t, _)| t.clone()).unwrap_or_default();
                        Err(ppto_core::ErrorMotor::ValorInvalido(format!("{m} No se ha cambiado nada.")))
                    } else {
                        self.arbol_sel.clear();
                        self.info(format!("Hecho en {n} partidas."));
                        Ok(())
                    }
                }
                Accion::PedidosCliente(v) => {
                    self.p.seguimiento.pedidos_cliente = v;
                    Ok(())
                }
                Accion::Sustituir(viejo, nuevo) => self.p.sustituir(&viejo, &nuevo).map(|n| {
                    self.info(format!(
                        "{viejo} sustituido por {nuevo} en {n} conceptos. {viejo} queda en la obra sin usar."
                    ));
                }),
                Accion::Subir => {
                    if let Some((padre, _)) = self.sel.clone() {
                        let es_cap = self
                            .p
                            .conceptos
                            .get(&padre)
                            .is_some_and(|c| c.naturaleza == Naturaleza::Capitulo);
                        if es_cap {
                            self.capitulo_activo = Some(padre);
                            self.pestana = Pestana::Presupuesto;
                        } else if let Some(abuelo) = self.p.padres(&padre).into_iter().next() {
                            self.arbol_sel.clear();
                            self.sel = Some((abuelo, padre));
                            self.avisos.clear();
                        }
                    }
                    continue;
                }
                Accion::IrCapitulo(c) => {
                    self.capitulo_activo = Some(c);
                    self.pestana = Pestana::Presupuesto;
                    continue;
                }
                Accion::Seleccionar(padre, hijo) => {
                    self.arbol_sel.clear();
                    self.capitulo_activo = Some(padre.clone());
                    self.sel = Some((padre, hijo));
                    self.pestana = Pestana::Partida;
                    self.avisos.clear();
                    continue;
                }
                Accion::Texto(codigo, texto) => {
                    if let Some(c) = self.p.conceptos.get_mut(&codigo) {
                        c.texto = (!texto.trim().is_empty()).then_some(texto);
                    }
                    self.cambios = true;
                    continue;
                }
                Accion::Ci(v) => {
                    if v < Decimal::ZERO {
                        self.error("Los costes indirectos no pueden ser negativos.");
                        continue;
                    }
                    self.p.costes_indirectos = v;
                    Ok(())
                }
                Accion::OpcionesCi(o) => {
                    self.p.opciones_ci = o;
                    Ok(())
                }
                Accion::Ir(codigo) => {
                    let padre = self
                        .p
                        .conceptos
                        .values()
                        .find(|c| c.descomposicion.iter().any(|l| l.hijo == codigo))
                        .map(|c| c.codigo.clone());
                    if let Some(padre) = padre {
                        self.sel = Some((padre, codigo));
                        self.pestana = Pestana::Partida;
                    }
                    continue;
                }
                Accion::QuitarOferta(i) => {
                    if i < self.ofertas.len() {
                        self.ofertas.remove(i);
                    }
                    continue;
                }
                Accion::Resumen(codigo, texto) => {
                    if let Some(c) = self.p.conceptos.get_mut(&codigo) {
                        c.resumen = texto;
                    }
                    self.cambios = true;
                    continue;
                }
                Accion::AplicarRatio(paq) => self.p.aplicar_ratio(&paq).map(|inf| {
                    let a = inf.ahorro();
                    self.info(format!(
                        "Subcontrata {} aplicada: {} {} × {} € = {} € en {} partidas; {} {} €.",
                        paq.codigo,
                        num(inf.medidor, 2),
                        paq.unidad,
                        eur(paq.precio),
                        eur(inf.importe),
                        inf.reparto.len(),
                        if a >= Decimal::ZERO { "ahorro" } else { "sobrecoste" },
                        eur(a.abs())
                    ));
                }),
                Accion::Dificultad {
                    ambito,
                    coeficiente,
                    motivo,
                } => self.p.aplicar_dificultad(&ambito, coeficiente).map(|inf| {
                    let nota = dificultad::describir(&ambito, coeficiente, &motivo);
                    self.info(format!(
                        "Aplicado {nota}: de {} h a {} h de mano de obra propia; coste directo de {} € a {} €.{}",
                        num(inf.total_antes(), 2),
                        num(inf.total_despues(), 2),
                        eur(inf.coste_antes),
                        eur(inf.coste_despues),
                        if inf.omitidas.is_empty() {
                            String::new()
                        } else {
                            format!(" Sin tocar (compartidas): {}.", inf.omitidas.join(", "))
                        }
                    ));
                    self.notas_revision.push(nota);
                }),
                Accion::AceptarPropuesta(id) => match self.aceptar_propuesta(id) {
                    Ok(t) => {
                        self.info(t);
                        Ok(())
                    }
                    Err(e) => Err(ppto_core::ErrorMotor::ValorInvalido(e)),
                },
                Accion::Margen(c, m) => self.p.fijar_margen(&c, m),
                Accion::Renombrar(viejo, nuevo) => {
                    let nuevo = nuevo.trim().to_owned();
                    self.p.renombrar(&viejo, &nuevo).map(|()| {
                        self.cambiar_codigo_en_vista(&viejo, &nuevo);
                        self.info(format!("Código {viejo} cambiado a {nuevo} en todo el presupuesto."));
                    })
                }
                Accion::RenumerarCapitulos(prefijo) => self.p.renumerar_capitulos(prefijo.trim()).map(|plan| {
                    for (v, n) in &plan {
                        self.cambiar_codigo_en_vista(v, n);
                    }
                    if plan.is_empty() {
                        self.info("Los capítulos ya estaban numerados.");
                    } else {
                        self.info(format!("{} capítulos renumerados.", plan.len()));
                    }
                }),
                Accion::Excluir(c, e) => self.p.fijar_excluida(&c, e),
                Accion::Incluir(c, i) => self.p.fijar_incluida(&c, i),
                Accion::VentaFija(c, v) => self.p.fijar_venta(&c, v),
                Accion::Descuento(fab, cadena) => self.p.fijar_descuento_encadenado(&fab, &cadena).map(|v| {
                    self.info(format!(
                        "Descuento {} {} %: {} recursos recalculados.",
                        ppto_core::descuentos::normalizar(&fab),
                        ppto_core::descuentos::texto_cadena(&cadena).replace('.', ","),
                        v.len()
                    ));
                }),
                Accion::Pvp(codigo, pvp) => {
                    let fab = self.p.conceptos.get(&codigo).and_then(|c| c.tarifa.clone());
                    match fab {
                        Some(t) => self
                            .p
                            .fijar_tarifa_grupo(&codigo, &t.fabricante, t.grupo.as_deref(), pvp),
                        None => Err(ppto_core::ErrorMotor::ValorInvalido(format!(
                            "«{codigo}» no tiene tarifa"
                        ))),
                    }
                }
                Accion::GrupoTarifa(codigo, grupo) => self.p.fijar_grupo(&codigo, &grupo),
                Accion::ReferenciaTarifa(codigo, r) => self.p.fijar_referencia_tarifa(&codigo, Some(&r)),
                Accion::AsignarDeBase { origen, nombre, parejas } => {
                    let mut bien = 0;
                    let mut mal = Vec::new();
                    for (obra, partes) in &parejas {
                        match self.p.componer_de(&origen, obra, partes) {
                            Ok(_) => bien += 1,
                            Err(e) => mal.push(format!("{obra}: {e}")),
                        }
                    }
                    let mut m = format!("{bien} partidas con el descompuesto de {nombre}.");
                    if !mal.is_empty() {
                        m += &format!(" No se pudieron asignar: {}.", mal.join("; "));
                    }
                    self.info(m);
                    Ok(())
                }
                Accion::TarifaNueva(fab, etiqueta, pvps) => {
                    let inf = self.p.actualizar_a_tarifa(&fab, &etiqueta, &pvps);
                    self.info(inf.resumen(&fab, &etiqueta));
                    Ok(())
                }
                Accion::QuitarDescuento(k) => {
                    let v = self.p.quitar_descuento(&k);
                    self.info(format!("Descuento {k} quitado: {} recursos recalculados.", v.len()));
                    Ok(())
                }
                Accion::ReaplicarAceptadas => {
                    let (n, fallos) = self.reaplicar_aceptadas();
                    self.info(format!(
                        "{n} propuestas aceptadas vueltas a aplicar.{}",
                        if fallos.is_empty() {
                            String::new()
                        } else {
                            format!(" No se pudieron aplicar: {}", fallos.join(", "))
                        }
                    ));
                    Ok(())
                }
                Accion::RechazarPropuesta(id) => {
                    self.enlace.marcar(id, ppto_core::propuesta::EstadoPropuesta::Rechazada);
                    self.info(format!("Propuesta #{id} rechazada."));
                    continue;
                }
                Accion::Navegar(d) => {
                    self.navegar(d, false);
                    continue;
                }
                Accion::CopiarLinea(p, h) => {
                    self.info(format!(
                        "{h} copiada (con su cantidad). Abra otra partida y pulse «Pegar {h}» bajo el descompuesto."
                    ));
                    self.linea_copiada = Some((p, h));
                    continue;
                }
                Accion::CapituloActivo(c) => {
                    self.capitulo_activo = Some(c);
                    continue;
                }
                Accion::Portapapeles(x) => {
                    if let Some((o, h, cortar)) = &x {
                        // Al copiar, también al portapapeles del sistema: se puede
                        // pegar con Ctrl+V en otra ventana del programa (otra obra).
                        if !*cortar && let Ok(f) = ppto_core::fragmento::copiar(&self.p, o, std::slice::from_ref(h)) {
                            self.copiar_al_sistema = Some(f.a_texto());
                        }
                        self.info(format!(
                            "{h} {}. Clic derecho sobre el capítulo de destino → «Pegar aquí»{}.",
                            if *cortar { "cortada" } else { "copiada" },
                            if *cortar { "" } else { ", o Ctrl+V en otra ventana del programa" }
                        ));
                    }
                    self.portapapeles = x;
                    continue;
                }
                Accion::BuscarEnBase(c) => {
                    self.buscar_en_base(&c);
                    continue;
                }
                Accion::SiguienteSinPrecio => {
                    self.navegar(1, true);
                    continue;
                }
                Accion::AnteriorSinPrecio => {
                    self.navegar(-1, true);
                    continue;
                }
                Accion::CopiarDescompuestoAnterior => self.copiar_descompuesto_anterior(),
                Accion::NuevoRecursoTarifa(r) => self.nuevo_recurso_tarifa(&r),
                Accion::InsertarKit(k, p, q, sub) => self.insertar_kit(&k, &p, q, sub),
                Accion::PegarLineas(f, d, s) => self.aplicar_pegar_lineas(&f, &d, s),
                Accion::Alta(t) => {
                    self.abrir_alta(t);
                    continue;
                }
                Accion::Insertar(t, antes) => {
                    self.abrir_alta(t);
                    if let Some(a) = self.alta.as_mut() {
                        a.antes = Some(antes);
                    }
                    continue;
                }
                Accion::Colocar(padre, hijo, antes) => {
                    let esta = self
                        .p
                        .conceptos
                        .get(&padre)
                        .is_some_and(|c| c.descomposicion.iter().any(|l| l.hijo == hijo));
                    if !esta {
                        continue;
                    }
                    self.p.trasladar_linea(&padre, &hijo, &padre, Some(&antes))
                }
                Accion::Unidad(c, u) => self.p.fijar_unidad(&c, &u),
                Accion::Naturaleza(c, n) => self.p.fijar_naturaleza(&c, n).map(|()| {
                    let usos = self
                        .p
                        .conceptos
                        .values()
                        .filter(|x| x.descomposicion.iter().any(|l| l.hijo == c))
                        .count();
                    if usos > 1 {
                        self.info(format!(
                            "{c} es ahora {}: cambia en las {usos} partidas donde está.",
                            nombre_naturaleza(n).to_lowercase()
                        ));
                    }
                }),
                Accion::NuevoCapitulo { padre, codigo, resumen } => {
                    self.p.nuevo_capitulo(&padre, &codigo, &resumen).map(|()| {
                        let t = if padre == self.p.raiz {
                            "Capítulo"
                        } else {
                            "Subcapítulo"
                        };
                        self.info(format!("{t} {codigo} creado en {padre}."));
                    })
                }
                Accion::NuevaPartida {
                    capitulo,
                    codigo,
                    unidad,
                    resumen,
                } => self.p.nueva_partida(&capitulo, &codigo, &unidad, &resumen).map(|()| {
                    self.sel = Some((capitulo, codigo.clone()));
                    self.pestana = Pestana::Partida;
                    self.info(format!(
                        "Partida {codigo} creada: añada sus líneas con «Añadir línea…»."
                    ));
                }),
                Accion::NuevoRecurso {
                    codigo,
                    unidad,
                    resumen,
                    naturaleza,
                    precio,
                    en,
                    cantidad,
                } => self
                    .p
                    .nuevo_recurso(&codigo, &unidad, &resumen, naturaleza, precio)
                    .and_then(|()| {
                        self.p.anadir_linea(&en, &codigo, cantidad).inspect_err(|_| {
                            let _ = self.p.borrar_concepto(&codigo);
                        })
                    }),
                Accion::AnadirLinea(padre, hijo, q) => self.p.anadir_linea(&padre, &hijo, q),
                Accion::QuitarLinea(padre, hijo, purgar) => {
                    let r = if purgar {
                        self.p.quitar_y_purgar(&padre, &hijo).map(|b| {
                            if !b.is_empty() {
                                self.info(format!("Borrados por quedar sin uso: {}", b.join(", ")));
                            }
                        })
                    } else {
                        self.p.quitar_linea(&padre, &hijo)
                    };
                    if r.is_ok()
                        && self
                            .sel
                            .as_ref()
                            .is_some_and(|(sp, sh)| (sp == &padre && sh == &hijo) || !self.p.conceptos.contains_key(sh))
                    {
                        self.sel = None;
                    }
                    r
                }
                Accion::Mover(padre, hijo, arriba) => self.p.mover_linea(&padre, &hijo, arriba),
                Accion::Trasladar(origen, hijo, destino, antes) => self
                    .p
                    .trasladar_linea(&origen, &hijo, &destino, antes.as_deref())
                    .map(|()| {
                        if self.sel.as_ref().is_some_and(|(sp, sh)| sp == &origen && sh == &hijo) {
                            self.sel = Some((destino.clone(), hijo.clone()));
                        }
                        if origen != destino {
                            self.info(format!("{hijo} movida de {origen} a {destino}."));
                        }
                        if self.portapapeles.as_ref().is_some_and(|(o, h, c)| *c && o == &origen && h == &hijo) {
                            self.portapapeles = None;
                        }
                    }),
                Accion::Copiar(origen, hijo, destino) => self.p.copiar_linea(&origen, &hijo, &destino).map(|()| {
                    let es_partida = self.p.conceptos.get(&hijo).is_some_and(|c| c.naturaleza == Naturaleza::Partida);
                    self.info(if es_partida {
                        format!(
                            "{hijo} copiada en {destino}. Es la misma partida: un cambio de precio afecta a las dos; la cantidad es de cada capítulo."
                        )
                    } else {
                        format!(
                            "{hijo} pegada en {destino}. Es el mismo recurso: un cambio de precio afecta a las dos partidas; la cantidad es de cada una."
                        )
                    });
                }),
                Accion::CopiarDeBase {
                    origen,
                    nombre,
                    codigos,
                    partida,
                    con_partidas,
                } => self.copiar_de_base(&origen, &nombre, &codigos, partida.as_deref(), con_partidas),
                Accion::PegarFragmento(f, destino) => ppto_core::fragmento::pegar(&mut self.p, &f, &destino).map(|inf| {
                    let mut m = format!("Pegado de «{}» en {destino}: {}", f.obra, inf.pegados.join(", "));
                    if !inf.renombrados.is_empty() {
                        let r: Vec<String> = inf.renombrados.iter().map(|(a, b)| format!("{a} → {b}")).collect();
                        m += &format!(". Ya había otra con el mismo código: {}", r.join(", "));
                    }
                    if !inf.recursos_de_esta_obra.is_empty() {
                        m += &format!(
                            ". Recursos con otro precio en esta obra (se usa el de esta obra): {}",
                            inf.recursos_de_esta_obra.join(", ")
                        );
                    }
                    if let Some(h) = inf.pegados.last() {
                        self.sel = Some((destino.clone(), h.clone()));
                        self.desplazar_arbol = true;
                    }
                    self.info(format!("{m}."));
                }),
                Accion::Obra(op) => op.aplicar(&mut self.p).map(|m| {
                    if let Some(m) = m {
                        self.info(m);
                    }
                }),
                Accion::Precio(c, v) => self.p.fijar_precio(&c, v),
                Accion::Origen(c, o, aplicar) => self.p.fijar_origen(&c, o.map(|b| *b), aplicar),
                Accion::Rendimiento(padre, hijo, v) => self.p.fijar_rendimiento(&padre, &hijo, v),
                Accion::Medicion(padre, hijo, m) => self.p.actualizar_medicion(&padre, &hijo, m).map(|av| {
                    self.avisos = av;
                }),
            };
            let r = r.map(|()| {
                if let Some(antes) = &antes
                    && let Some(m) = self.al_dia_nuevos(antes)
                {
                    let previo = self.mensaje.as_ref().filter(|(_, e)| !e).map(|(t, _)| t.clone());
                    self.info(match previo {
                        Some(p) => format!("{p} {m}"),
                        None => m,
                    });
                }
            });
            match r {
                Ok(()) => self.marcar_cambio(),
                Err(e) => {
                    if self.en_lote {
                        self.errores_lote += 1;
                    }
                    // El motor no cambia nada si falla: fuera la copia
                    if guardado {
                        self.historial.deshacer.pop();
                        self.historial.grupo = None;
                    }
                    self.error(e.to_string());
                }
            }
        }
    }

    /// Copia conceptos de una base a la obra y, con `partida`, añade los
    /// recursos como líneas suyas (cantidad 1). Todo o nada.
    pub(super) fn copiar_de_base(
        &mut self,
        origen: &Presupuesto,
        nombre: &str,
        codigos: &[String],
        partida: Option<&str>,
        con_partidas: bool,
    ) -> Result<(), ppto_core::ErrorMotor> {
        let copia = self.p.clone();
        let r = (|| {
            let (nuevos, existentes) = self.p.copiar_conceptos(origen, codigos)?;
            let mut lineas = 0;
            if let Some(pt) = partida {
                for c in codigos {
                    let es_recurso = self
                        .p
                        .conceptos
                        .get(c)
                        .is_some_and(|x| x.naturaleza != Naturaleza::Partida);
                    let ya = self.p.concepto(pt)?.descomposicion.iter().any(|l| &l.hijo == c);
                    if (es_recurso || con_partidas) && !ya && c != pt {
                        self.p.anadir_linea(pt, c, Decimal::ONE)?;
                        lineas += 1;
                    }
                }
            }
            Ok::<_, ppto_core::ErrorMotor>((nuevos, existentes, lineas))
        })();
        match r {
            Ok((nuevos, existentes, lineas)) => {
                let mut m = format!("{} conceptos copiados de {nombre}", nuevos.len());
                if !existentes.is_empty() {
                    m += &format!("; {} ya estaban en la obra y no se han tocado", existentes.len());
                }
                if let Some(pt) = partida {
                    m += &format!("; {lineas} líneas añadidas a {pt}");
                } else {
                    m += ". Están disponibles en «+ Añadir línea…» de cualquier partida";
                }
                self.info(format!("{m}."));
                Ok(())
            }
            Err(e) => {
                self.p = copia;
                Err(e)
            }
        }
    }

    pub(super) fn deshacer(&mut self) {
        if let Some((p, que)) = self.historial.deshacer.pop() {
            let actual = std::mem::replace(&mut self.p, p);
            if let Some(i) = self.notas_revision.iter().rposition(|n| *n == que) {
                self.notas_revision.remove(i);
            }
            if let Some(id) = propuestas::id_en_etiqueta(&que) {
                self.enlace.marcar(id, ppto_core::propuesta::EstadoPropuesta::Pendiente);
            }
            self.historial.rehacer.push((actual, que.clone()));
            self.tras_historial(format!("Deshecho: {que}."));
        }
    }

    pub(super) fn rehacer(&mut self) {
        if let Some((p, que)) = self.historial.rehacer.pop() {
            let actual = std::mem::replace(&mut self.p, p);
            if que.starts_with("dificultad ") {
                self.notas_revision.push(que.clone());
            }
            if let Some(id) = propuestas::id_en_etiqueta(&que) {
                self.enlace.marcar(id, ppto_core::propuesta::EstadoPropuesta::Aceptada);
            }
            self.historial.deshacer.push((actual, que.clone()));
            self.tras_historial(format!("Rehecho: {que}."));
        }
    }

    pub(super) fn tras_historial(&mut self, mensaje: String) {
        self.historial.grupo = None;
        self.edicion = Edicion::default();
        if let Some((padre, hijo)) = &self.sel
            && !self
                .p
                .conceptos
                .get(padre)
                .is_some_and(|c| c.descomposicion.iter().any(|l| &l.hijo == hijo))
        {
            self.sel = None;
        }
        self.marcar_cambio();
        self.info(mensaje);
    }
}

impl Aplicacion {
    /// Tras cambiar un código, la selección, el capítulo activo y el
    /// portapapeles apuntan al nuevo.
    fn cambiar_codigo_en_vista(&mut self, viejo: &str, nuevo: &str) {
        let cambia = |x: &mut String| {
            if x == viejo {
                nuevo.clone_into(x);
            }
        };
        if let Some((a, b)) = &mut self.sel {
            cambia(a);
            cambia(b);
        }
        if let Some(c) = &mut self.capitulo_activo {
            cambia(c);
        }
        if let Some((a, b, _)) = &mut self.portapapeles {
            cambia(a);
            cambia(b);
        }
    }
}

impl Aplicacion {
    /// Ctrl + clic: añade o quita la partida; Mayús + clic: el bloque desde la
    /// última elegida en el mismo capítulo.
    fn elegir_arbol(&mut self, padre: String, hijo: String, bloque: bool) {
        if self.arbol_sel.is_empty()
            && let Some(s) = self.sel.clone()
            && self
                .calc
                .lineas
                .get(&s.0)
                .is_some_and(|v| v.iter().any(|l| l.hijo == s.1))
        {
            self.arbol_sel.push(s);
        }
        let ancla = self.arbol_sel.last().cloned();
        let par = (padre.clone(), hijo.clone());
        if bloque
            && let Some((ap, ah)) = ancla.filter(|(ap, _)| *ap == padre)
            && let Some(v) = self.calc.lineas.get(&padre)
        {
            let pos = |h: &str| v.iter().position(|l| l.hijo == h);
            if let (Some(a), Some(b)) = (pos(&ah), pos(&hijo)) {
                let (a, b) = (a.min(b), a.max(b));
                for l in &v[a..=b] {
                    let x = (ap.clone(), l.hijo.clone());
                    let es_partida = self
                        .p
                        .conceptos
                        .get(&l.hijo)
                        .is_some_and(|c| c.naturaleza != Naturaleza::Capitulo);
                    if es_partida && !self.arbol_sel.contains(&x) {
                        self.arbol_sel.push(x);
                    }
                }
                return;
            }
        }
        if let Some(i) = self.arbol_sel.iter().position(|x| *x == par) {
            self.arbol_sel.remove(i);
        } else {
            self.arbol_sel.push(par);
        }
    }
}
