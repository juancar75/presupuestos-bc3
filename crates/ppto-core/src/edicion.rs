// SPDX-License-Identifier: GPL-3.0-or-later
//! Edición estructural del presupuesto (P-014): crear capítulos, partidas y
//! recursos, añadir, quitar y ordenar líneas, y borrar conceptos.
//!
//! Todas las operaciones dejan el presupuesto válido o no lo tocan: si un
//! cambio crearía una referencia circular o un hijo inexistente, se deshace y
//! se devuelve el error.

use crate::concepto::{Concepto, LineaDescomposicion, Naturaleza};
use crate::error::ErrorMotor;
use crate::presupuesto::Presupuesto;
use rust_decimal::Decimal;

/// Caracteres que el formato FIEBDC-3 reserva y no pueden ir en un código.
const RESERVADOS: [char; 4] = ['|', '\\', '~', '#'];

/// Comprueba un código nuevo: no vacío, sin espacios en los extremos ni
/// caracteres reservados de FIEBDC-3.
pub fn validar_codigo(codigo: &str) -> Result<(), ErrorMotor> {
    if codigo.trim().is_empty() {
        return Err(ErrorMotor::ValorInvalido("el código no puede estar vacío".into()));
    }
    if codigo.trim() != codigo {
        return Err(ErrorMotor::ValorInvalido(format!(
            "el código «{codigo}» tiene espacios al principio o al final"
        )));
    }
    if let Some(c) = codigo.chars().find(|c| RESERVADOS.contains(c)) {
        return Err(ErrorMotor::ValorInvalido(format!(
            "el código «{codigo}» contiene «{c}», reservado en BC3"
        )));
    }
    Ok(())
}

impl Presupuesto {
    fn insertar_nuevo(&mut self, c: Concepto) -> Result<(), ErrorMotor> {
        validar_codigo(&c.codigo)?;
        self.insertar(c)
    }

    /// Crea un capítulo y lo cuelga al final de `padre` (la raíz u otro capítulo).
    pub fn nuevo_capitulo(&mut self, padre: &str, codigo: &str, resumen: &str) -> Result<(), ErrorMotor> {
        self.exigir_capitulo(padre)?;
        self.insertar_nuevo(Concepto::capitulo(codigo, resumen))?;
        self.anadir_linea(padre, codigo, Decimal::ONE).inspect_err(|_| {
            self.conceptos.remove(codigo);
        })
    }

    /// Crea una partida vacía (sin descomposición) con cantidad 1 en `capitulo`.
    pub fn nueva_partida(
        &mut self,
        capitulo: &str,
        codigo: &str,
        unidad: &str,
        resumen: &str,
    ) -> Result<(), ErrorMotor> {
        self.exigir_capitulo(capitulo)?;
        self.insertar_nuevo(Concepto::partida(codigo, unidad, resumen, Vec::new()))?;
        self.anadir_linea(capitulo, codigo, Decimal::ONE).inspect_err(|_| {
            self.conceptos.remove(codigo);
        })
    }

    /// Crea un recurso básico (mano de obra, maquinaria, material, subcontrata,
    /// otros), un concepto porcentual o una partida auxiliar vacía (que luego
    /// se descompone, como un precio auxiliar de Presto). No lo cuelga de
    /// ningún sitio. En las partidas el precio se ignora: sale de su descompuesto.
    pub fn nuevo_recurso(
        &mut self,
        codigo: &str,
        unidad: &str,
        resumen: &str,
        naturaleza: Naturaleza,
        precio: Decimal,
    ) -> Result<(), ErrorMotor> {
        let c = match naturaleza {
            Naturaleza::Capitulo => {
                return Err(ErrorMotor::ValorInvalido(
                    "un capítulo no puede formar parte de una partida".into(),
                ));
            }
            Naturaleza::Porcentaje => Concepto::porcentaje(codigo, resumen),
            Naturaleza::Partida => Concepto::partida(codigo, unidad, resumen, Vec::new()),
            n => {
                if precio < Decimal::ZERO {
                    return Err(ErrorMotor::ValorInvalido("el precio no puede ser negativo".into()));
                }
                Concepto::basico(codigo, unidad, resumen, n, precio)
            }
        };
        self.insertar_nuevo(c)
    }

    /// Cadena de padres desde la raíz hasta `codigo` (primer padre de cada
    /// nivel), p. ej. `["OBRA", "C01", "P0001", "AUX1"]`. Sirve de «migas de pan».
    pub fn ruta(&self, codigo: &str) -> Vec<String> {
        let mut r = vec![codigo.to_owned()];
        let mut actual = codigo.to_owned();
        while let Some(p) = self.padres(&actual).into_iter().next() {
            if r.contains(&p) || r.len() > 64 {
                break;
            }
            r.push(p.clone());
            actual = p;
        }
        r.reverse();
        r
    }

    /// Añade al final de `padre` una línea con un concepto ya existente.
    ///
    /// Reglas: en un capítulo solo cuelgan capítulos y partidas; en una partida
    /// cualquier concepto salvo capítulos; un recurso al que se le añade una
    /// línea pasa a ser compuesto ([`Self::convertir_en_compuesto`]); los
    /// porcentajes no se descomponen; un mismo hijo no se repite en el mismo padre; no se
    /// permiten referencias circulares (una partida dentro de sí misma).
    pub fn anadir_linea(&mut self, padre: &str, hijo: &str, cantidad: Decimal) -> Result<(), ErrorMotor> {
        let p = self.concepto(padre)?;
        let h = self.concepto(hijo)?;
        if p.naturaleza == Naturaleza::Porcentaje {
            return Err(ErrorMotor::ValorInvalido(format!(
                "«{padre}» es un porcentaje: no se descompone"
            )));
        }
        if p.naturaleza.es_basico() {
            // Como en Presto: un recurso al que se le añaden líneas pasa a ser
            // compuesto (conserva su tipo; su precio será la suma de lo que lleve)
            // Si la línea no se puede añadir (p. ej. circular), queda como estaba.
            let antes = p.clone();
            self.convertir_en_compuesto(padre)?;
            let r = self.anadir_linea(padre, hijo, cantidad);
            if r.is_err() {
                self.conceptos.insert(padre.to_owned(), antes);
            }
            return r;
        }
        let en_capitulo = p.naturaleza == Naturaleza::Capitulo;
        if en_capitulo && !matches!(h.naturaleza, Naturaleza::Capitulo | Naturaleza::Partida) {
            return Err(ErrorMotor::ValorInvalido(format!(
                "en un capítulo solo puede haber capítulos o partidas, y «{hijo}» es un recurso"
            )));
        }
        if !en_capitulo && h.naturaleza == Naturaleza::Capitulo {
            return Err(ErrorMotor::ValorInvalido(format!(
                "un capítulo («{hijo}») no puede formar parte de una partida"
            )));
        }
        if hijo == self.raiz {
            return Err(ErrorMotor::ValorInvalido(
                "la raíz no puede colgar de otro concepto".into(),
            ));
        }
        if p.descomposicion.iter().any(|l| l.hijo == hijo) {
            return Err(ErrorMotor::ValorInvalido(format!(
                "«{hijo}» ya está en «{padre}»: cambie su cantidad"
            )));
        }
        self.concepto_mut(padre)?
            .descomposicion
            .push(LineaDescomposicion::new(hijo, cantidad));
        if let Err(e) = self.validar() {
            self.concepto_mut(padre)?.descomposicion.pop();
            return Err(e);
        }
        Ok(())
    }

    /// Traslada la línea `hijo` de `origen` a `destino` (arrastrar y soltar),
    /// conservando su cantidad y su hoja de medición. Si `antes_de` es un hijo
    /// de `destino`, se coloca delante de él; si no, al final. Con
    /// `origen == destino` solo reordena. Mismas reglas que [`Self::anadir_linea`];
    /// si algo falla, el presupuesto queda como estaba.
    pub fn trasladar_linea(
        &mut self,
        origen: &str,
        hijo: &str,
        destino: &str,
        antes_de: Option<&str>,
    ) -> Result<(), ErrorMotor> {
        if antes_de == Some(hijo) {
            return Ok(());
        }
        let copia = self.clone();
        let r = self.trasladar_sin_deshacer(origen, hijo, destino, antes_de);
        if r.is_err() {
            *self = copia;
        }
        r
    }

    fn trasladar_sin_deshacer(
        &mut self,
        origen: &str,
        hijo: &str,
        destino: &str,
        antes_de: Option<&str>,
    ) -> Result<(), ErrorMotor> {
        let d = &mut self.concepto_mut(origen)?.descomposicion;
        let i = d
            .iter()
            .position(|l| l.hijo == hijo)
            .ok_or_else(|| ErrorMotor::RecursoNoEnPartida {
                partida: origen.to_owned(),
                recurso: hijo.to_owned(),
            })?;
        let linea = d.remove(i);
        if origen != destino {
            // Comprobar reglas con una línea provisional y quitarla
            self.anadir_linea(destino, hijo, Decimal::ONE)?;
            self.concepto_mut(destino)?.descomposicion.pop();
            if let Some(m) = self.mediciones.remove(&(origen.to_owned(), hijo.to_owned())) {
                self.mediciones.insert((destino.to_owned(), hijo.to_owned()), m);
            }
        }
        let d = &mut self.concepto_mut(destino)?.descomposicion;
        let pos = antes_de
            .and_then(|a| d.iter().position(|l| l.hijo == a))
            .unwrap_or(d.len());
        d.insert(pos, linea);
        Ok(())
    }

    /// Copia la línea `hijo` de `origen` al final de `destino` (copiar y
    /// pegar), con su cantidad y su hoja de medición. Como en Presto, es la
    /// misma partida (mismo código y mismo precio) colgada en dos sitios; la
    /// cantidad de cada sitio es independiente. Mismas reglas que
    /// [`Self::anadir_linea`]; si algo falla, el presupuesto queda como estaba.
    pub fn copiar_linea(&mut self, origen: &str, hijo: &str, destino: &str) -> Result<(), ErrorMotor> {
        let linea = self
            .concepto(origen)?
            .descomposicion
            .iter()
            .find(|l| l.hijo == hijo)
            .cloned()
            .ok_or_else(|| ErrorMotor::RecursoNoEnPartida {
                partida: origen.to_owned(),
                recurso: hijo.to_owned(),
            })?;
        self.anadir_linea(destino, hijo, linea.rendimiento)?;
        if let Some(l) = self.concepto_mut(destino)?.descomposicion.last_mut() {
            l.factor = linea.factor;
        }
        if let Some(m) = self.mediciones.get(&(origen.to_owned(), hijo.to_owned())).cloned() {
            self.mediciones.insert((destino.to_owned(), hijo.to_owned()), m);
        }
        Ok(())
    }

    /// Quita la línea `hijo` de `padre` (y su hoja de medición, si la tiene).
    /// El concepto hijo no se borra: puede seguir usándose en otros sitios.
    pub fn quitar_linea(&mut self, padre: &str, hijo: &str) -> Result<(), ErrorMotor> {
        let d = &mut self.concepto_mut(padre)?.descomposicion;
        let i = d
            .iter()
            .position(|l| l.hijo == hijo)
            .ok_or_else(|| ErrorMotor::RecursoNoEnPartida {
                partida: padre.to_owned(),
                recurso: hijo.to_owned(),
            })?;
        d.remove(i);
        self.mediciones.remove(&(padre.to_owned(), hijo.to_owned()));
        Ok(())
    }

    /// Quita la línea y borra los conceptos que quedan sin usar (el hijo y,
    /// en cascada, sus descendientes huérfanos). Devuelve los códigos borrados.
    pub fn quitar_y_purgar(&mut self, padre: &str, hijo: &str) -> Result<Vec<String>, ErrorMotor> {
        self.quitar_linea(padre, hijo)?;
        let mut borrados = Vec::new();
        let mut pendientes = vec![hijo.to_owned()];
        while let Some(c) = pendientes.pop() {
            if c == self.raiz || !self.padres(&c).is_empty() {
                continue;
            }
            if let Some(concepto) = self.conceptos.remove(&c) {
                self.mediciones.retain(|(pa, _), _| pa != &c);
                pendientes.extend(concepto.descomposicion.into_iter().map(|l| l.hijo));
                borrados.push(c);
            }
        }
        Ok(borrados)
    }

    /// Margen propio de una partida, en % sobre su precio (`None`: el general
    /// de la obra). Admite de −50 % a 1.000 %.
    /// Marca o desmarca una partida como excluida de la oferta: conserva
    /// medición y descompuesto, pero no suma en el capítulo.
    pub fn fijar_excluida(&mut self, partida: &str, excluida: bool) -> Result<(), ErrorMotor> {
        let c = self
            .conceptos
            .get_mut(partida)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(partida.into()))?;
        if c.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{partida}» no es una partida")));
        }
        c.excluida = excluida;
        if excluida {
            c.incluida = false;
        }
        Ok(())
    }

    /// Marca o desmarca una partida como incluida en otra: conserva
    /// medición y descompuesto, pero no suma en el capítulo y sale como
    /// «INCLUIDO». Excluida e incluida son excluyentes.
    pub fn fijar_incluida(&mut self, partida: &str, incluida: bool) -> Result<(), ErrorMotor> {
        let c = self
            .conceptos
            .get_mut(partida)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(partida.into()))?;
        if c.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{partida}» no es una partida")));
        }
        c.incluida = incluida;
        if incluida {
            c.excluida = false;
        }
        Ok(())
    }

    pub fn fijar_margen(&mut self, partida: &str, margen: Option<Decimal>) -> Result<(), ErrorMotor> {
        if let Some(m) = margen
            && !(Decimal::from(-50)..=Decimal::from(1000)).contains(&m)
        {
            return Err(ErrorMotor::ValorInvalido(format!("margen {m} % fuera de rango")));
        }
        let c = self
            .conceptos
            .get_mut(partida)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(partida.into()))?;
        if c.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{partida}» no es una partida")));
        }
        c.margen = margen;
        Ok(())
    }

    /// Bloquea (o desbloquea con `None`) el precio de venta de una partida.
    pub fn fijar_venta(&mut self, partida: &str, venta: Option<Decimal>) -> Result<(), ErrorMotor> {
        if let Some(v) = venta
            && v < Decimal::ZERO
        {
            return Err(ErrorMotor::ValorInvalido(
                "el precio de venta no puede ser negativo".into(),
            ));
        }
        let c = self
            .conceptos
            .get_mut(partida)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(partida.into()))?;
        if c.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{partida}» no es una partida")));
        }
        c.venta_fija = venta;
        Ok(())
    }

    /// Sube (`arriba`) o baja una posición la línea `hijo` dentro de `padre`.
    /// El orden importa: los porcentajes se aplican sobre las líneas anteriores.
    pub fn mover_linea(&mut self, padre: &str, hijo: &str, arriba: bool) -> Result<(), ErrorMotor> {
        let d = &mut self.concepto_mut(padre)?.descomposicion;
        let i = d
            .iter()
            .position(|l| l.hijo == hijo)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(hijo.to_owned()))?;
        let j = if arriba {
            i.checked_sub(1)
        } else {
            (i + 1 < d.len()).then_some(i + 1)
        };
        if let Some(j) = j {
            d.swap(i, j);
        }
        Ok(())
    }

    /// Borra un concepto que no usa nadie. Si se usa, el error dice dónde.
    pub fn borrar_concepto(&mut self, codigo: &str) -> Result<(), ErrorMotor> {
        self.concepto(codigo)?;
        if codigo == self.raiz {
            return Err(ErrorMotor::ValorInvalido(
                "no se puede borrar la raíz del presupuesto".into(),
            ));
        }
        let padres = self.padres(codigo);
        if !padres.is_empty() {
            return Err(ErrorMotor::ValorInvalido(format!(
                "«{codigo}» se usa en {}: quite antes esas líneas",
                padres.join(", ")
            )));
        }
        self.conceptos.remove(codigo);
        self.mediciones.retain(|(pa, _), _| pa != codigo);
        self.seguimiento.contradictorios.remove(codigo);
        Ok(())
    }

    /// Cambia el código de un concepto (capítulo, partida o recurso) en todo
    /// el presupuesto: sus líneas, sus mediciones y el seguimiento.
    pub fn renombrar(&mut self, viejo: &str, nuevo: &str) -> Result<(), ErrorMotor> {
        if viejo == nuevo {
            return Ok(());
        }
        validar_codigo(nuevo)?;
        self.concepto(viejo)?;
        if self.conceptos.contains_key(nuevo) {
            return Err(ErrorMotor::ValorInvalido(format!(
                "ya hay un concepto con el código «{nuevo}»"
            )));
        }
        let cambia = |x: &mut String| {
            if x == viejo {
                nuevo.clone_into(x);
            }
        };
        let mut c = self
            .conceptos
            .remove(viejo)
            .ok_or_else(|| ErrorMotor::ConceptoInexistente(viejo.into()))?;
        nuevo.clone_into(&mut c.codigo);
        self.conceptos.insert(nuevo.to_owned(), c);
        for c in self.conceptos.values_mut() {
            for l in &mut c.descomposicion {
                cambia(&mut l.hijo);
            }
        }
        cambia(&mut self.raiz);
        self.mediciones = std::mem::take(&mut self.mediciones)
            .into_iter()
            .map(|((mut pa, mut hi), m)| {
                cambia(&mut pa);
                cambia(&mut hi);
                ((pa, hi), m)
            })
            .collect();
        // Seguimiento (contradictorios, certificaciones, pedidos…): todo texto
        // o clave que sea exactamente el código viejo.
        if !self.seguimiento.esta_vacio()
            && let Ok(mut v) = serde_json::to_value(&self.seguimiento)
        {
            fn cambiar(v: &mut serde_json::Value, viejo: &str, nuevo: &str) {
                match v {
                    serde_json::Value::String(s) if s == viejo => nuevo.clone_into(s),
                    serde_json::Value::Array(a) => a.iter_mut().for_each(|x| cambiar(x, viejo, nuevo)),
                    serde_json::Value::Object(o) => {
                        if let Some(x) = o.remove(viejo) {
                            o.insert(nuevo.to_owned(), x);
                        }
                        o.values_mut().for_each(|x| cambiar(x, viejo, nuevo));
                    }
                    _ => {}
                }
            }
            cambiar(&mut v, viejo, nuevo);
            if let Ok(s) = serde_json::from_value(v) {
                self.seguimiento = s;
            }
        }
        Ok(())
    }

    /// Sustituye `viejo` por `nuevo` en todas las partidas y capítulos donde
    /// está, con la misma cantidad. Si `nuevo` ya está en esa misma
    /// descomposición, se suman las cantidades. Los dos deben ser del mismo
    /// tipo: recursos (mano de obra, material…) o partidas. `viejo` queda en
    /// el presupuesto sin usar. Devuelve en cuántos conceptos se ha cambiado.
    pub fn sustituir(&mut self, viejo: &str, nuevo: &str) -> Result<usize, ErrorMotor> {
        if viejo == nuevo {
            return Ok(0);
        }
        let (v, n) = (self.concepto(viejo)?, self.concepto(nuevo)?);
        let tipo = |c: &Concepto| match c.naturaleza {
            Naturaleza::Capitulo => 0,
            Naturaleza::Partida => 1,
            _ => 2,
        };
        if tipo(v) == 0 || tipo(v) != tipo(n) {
            return Err(ErrorMotor::ValorInvalido(format!(
                "solo se sustituye un recurso por otro recurso, o una partida por otra partida («{viejo}» y «{nuevo}» no lo son)"
            )));
        }
        let copia = self.clone();
        let padres = self.padres(viejo);
        let r = (|| {
            for pa in &padres {
                let c = self.concepto_mut(pa)?;
                let Some(i) = c.descomposicion.iter().position(|l| l.hijo == viejo) else {
                    continue;
                };
                if let Some(j) = c.descomposicion.iter().position(|l| l.hijo == nuevo) {
                    let lv = c.descomposicion.remove(i);
                    let j = if j > i { j - 1 } else { j };
                    let ln = &mut c.descomposicion[j];
                    if ln.factor != lv.factor {
                        return Err(ErrorMotor::ValorInvalido(format!(
                            "en «{pa}» ya está «{nuevo}» con otro factor: sustitúyalo a mano"
                        )));
                    }
                    ln.rendimiento += lv.rendimiento;
                    if self.mediciones.remove(&(pa.clone(), viejo.to_owned())).is_some() {
                        return Err(ErrorMotor::ValorInvalido(format!(
                            "en «{pa}» las dos tienen medición: sustitúyalo a mano"
                        )));
                    }
                } else {
                    nuevo.clone_into(&mut c.descomposicion[i].hijo);
                    if let Some(m) = self.mediciones.remove(&(pa.clone(), viejo.to_owned())) {
                        self.mediciones.insert((pa.clone(), nuevo.to_owned()), m);
                    }
                }
            }
            self.validar()
        })();
        if let Err(e) = r {
            *self = copia;
            return Err(e);
        }
        Ok(padres.len())
    }

    /// Renumera los capítulos por orden: los de primer nivel
    /// `prefijo` + 2 cifras («C01», «C02»…) y los subcapítulos con el código
    /// del padre, un punto y 2 cifras («C01.01»…). Las partidas no cambian.
    /// Devuelve los cambios (viejo, nuevo).
    pub fn renumerar_capitulos(&mut self, prefijo: &str) -> Result<Vec<(String, String)>, ErrorMotor> {
        fn recorrer(p: &Presupuesto, padre: &str, base: &str, nivel: usize, out: &mut Vec<(String, String)>) {
            let Some(c) = p.conceptos.get(padre) else { return };
            let mut n = 0;
            for l in &c.descomposicion {
                if p.conceptos
                    .get(&l.hijo)
                    .is_some_and(|h| h.naturaleza == Naturaleza::Capitulo)
                    && !out.iter().any(|(v, _)| v == &l.hijo)
                {
                    n += 1;
                    let codigo = if nivel == 0 {
                        format!("{base}{n:02}")
                    } else {
                        format!("{base}.{n:02}")
                    };
                    out.push((l.hijo.clone(), codigo.clone()));
                    if nivel < 8 {
                        recorrer(p, &l.hijo, &codigo, nivel + 1, out);
                    }
                }
            }
        }
        validar_codigo(&format!("{prefijo}01"))?;
        let mut plan = Vec::new();
        let raiz = self.raiz.clone();
        recorrer(self, &raiz, prefijo, 0, &mut plan);
        plan.retain(|(v, n)| v != n);
        // Un código nuevo no puede ser de un concepto que no se renumera.
        if let Some((_, n)) = plan
            .iter()
            .find(|(_, n)| self.conceptos.contains_key(n) && !plan.iter().any(|(v, _)| v == n))
        {
            return Err(ErrorMotor::ValorInvalido(format!(
                "el código «{n}» ya lo usa otro concepto; cámbielo antes"
            )));
        }
        let copia = self.clone();
        // En dos pasos (a un código temporal y luego al definitivo) para
        // poder intercambiar C01 y C02.
        let temporal = |i: usize| format!("__renumerar_{i}");
        let r = (|| {
            for (i, (v, _)) in plan.iter().enumerate() {
                self.renombrar(v, &temporal(i))?;
            }
            for (i, (_, n)) in plan.iter().enumerate() {
                self.renombrar(&temporal(i), n)?;
            }
            self.validar()
        })();
        if let Err(e) = r {
            *self = copia;
            return Err(e);
        }
        Ok(plan)
    }

    /// Conceptos que contienen a `codigo` en su descomposición.
    pub fn padres(&self, codigo: &str) -> Vec<String> {
        self.conceptos
            .values()
            .filter(|c| c.descomposicion.iter().any(|l| l.hijo == codigo))
            .map(|c| c.codigo.clone())
            .collect()
    }

    /// Cambia la unidad de un concepto (no de los capítulos).
    pub fn fijar_unidad(&mut self, codigo: &str, unidad: &str) -> Result<(), ErrorMotor> {
        let c = self.concepto_mut(codigo)?;
        if c.naturaleza == Naturaleza::Capitulo {
            return Err(ErrorMotor::ValorInvalido("los capítulos no tienen unidad".into()));
        }
        c.unidad = unidad.trim().to_owned();
        Ok(())
    }

    /// Cambia la naturaleza de un concepto. Es el mismo concepto en todas las
    /// partidas donde está, así que cambia en todas.
    ///
    /// - Recurso → otro tipo de recurso (mano de obra, material, maquinaria,
    ///   subcontrata u otros).
    /// - Compuesto → otro tipo de recurso (sigue con su descompuesto) o
    ///   «partida» (deja de ser recurso).
    /// - Subpartida (no cuelga de un capítulo) sin descompuesto → recurso;
    ///   con descompuesto → compuesto de ese tipo. Las partidas de capítulo
    ///   siguen siendo partidas.
    /// - Recurso → partida: precio directo (pierde la tarifa).
    ///
    /// Capítulos y porcentajes no cambian.
    pub fn fijar_naturaleza(&mut self, codigo: &str, naturaleza: Naturaleza) -> Result<(), ErrorMotor> {
        let actual = self.concepto(codigo)?.naturaleza;
        let valida = |n: Naturaleza| n.es_basico() || n == Naturaleza::Partida;
        if !valida(actual) || !valida(naturaleza) {
            return Err(ErrorMotor::ValorInvalido(
                "solo cambian de naturaleza las partidas y los recursos (mano de obra, material, maquinaria, \
                 subcontrata u otros)"
                    .into(),
            ));
        }
        if actual == Naturaleza::Partida && naturaleza.es_basico() {
            if self.padres(codigo).iter().any(|p| {
                self.conceptos
                    .get(p)
                    .is_some_and(|x| x.naturaleza == Naturaleza::Capitulo)
            }) {
                return Err(ErrorMotor::ValorInvalido(format!(
                    "«{codigo}» cuelga de un capítulo: allí solo puede haber partidas"
                )));
            }
            if self.concepto(codigo)?.descomposicion.is_empty() {
                let c = self.concepto_mut(codigo)?;
                c.naturaleza = naturaleza;
                c.clase = None;
                c.excluida = false;
                c.incluida = false;
            } else {
                self.concepto_mut(codigo)?.clase = Some(naturaleza);
            }
            return Ok(());
        }
        let c = self.concepto_mut(codigo)?;
        if naturaleza == Naturaleza::Partida {
            if actual.es_basico() {
                // Precio directo: el precio neto se queda, la tarifa ya no aplica
                c.tarifa = None;
            }
            c.naturaleza = Naturaleza::Partida;
            c.clase = None;
        } else {
            c.naturaleza = naturaleza;
        }
        Ok(())
    }

    /// Convierte un recurso en compuesto (precio auxiliar): pasa a calcularse
    /// con su descompuesto y conserva su tipo ([`Concepto::clase`]). Hasta que
    /// tenga líneas mantiene su precio como precio directo; la tarifa deja de
    /// aplicar. Si ya es compuesto o partida, no hace nada.
    pub fn convertir_en_compuesto(&mut self, codigo: &str) -> Result<(), ErrorMotor> {
        let c = self.concepto_mut(codigo)?;
        if !c.naturaleza.es_basico() {
            return Ok(());
        }
        c.clase = Some(c.naturaleza);
        c.naturaleza = Naturaleza::Partida;
        c.tarifa = None;
        Ok(())
    }

    /// Tipo con el que se ve un concepto: el de un compuesto es el del
    /// recurso que representa.
    pub fn naturaleza_vista(&self, codigo: &str) -> Option<Naturaleza> {
        self.conceptos.get(codigo).map(|c| c.clase.unwrap_or(c.naturaleza))
    }

    /// Primer código libre de la forma `prefijo` + número (p. ej. «C03», «P0012»).
    pub fn codigo_libre(&self, prefijo: &str, cifras: usize) -> String {
        (1..)
            .map(|n| format!("{prefijo}{n:0cifras$}"))
            .find(|c| !self.conceptos.contains_key(c))
            .unwrap_or_default()
    }

    /// Trae de `origen` (otra obra o una base de precios) el precio de la
    /// partida `codigo`: su descompuesto completo con todos sus auxiliares y
    /// recursos, o su precio directo si allí no está descompuesta.
    ///
    /// - La partida debe existir aquí y no estar descompuesta (p. ej. una
    ///   partida de un presupuesto ciego); si ya tiene descompuesto, no se toca.
    /// - Los conceptos que ya existen aquí se respetan (no se sobrescriben
    ///   precios propios); solo se añaden los que faltan.
    ///
    /// Devuelve los códigos nuevos añadidos.
    pub fn traer_precio(&mut self, origen: &Presupuesto, codigo: &str) -> Result<Vec<String>, ErrorMotor> {
        self.traer_precio_de(origen, codigo, codigo)
    }

    /// Como [`Self::traer_precio`], con la partida `de` de `origen` (otro
    /// código: p. ej. la partida de la base emparejada con una del ciego).
    /// La partida de aquí conserva su código, resumen, texto y medición.
    /// Los descuentos de fabricante que aquí no existan y usen los recursos
    /// traídos se copian también, para que el neto no cambie.
    pub fn traer_precio_de(&mut self, origen: &Presupuesto, codigo: &str, de: &str) -> Result<Vec<String>, ErrorMotor> {
        let destino = self.concepto(codigo)?;
        if destino.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{codigo}» no es una partida")));
        }
        if !destino.descomposicion.is_empty() {
            return Err(ErrorMotor::ValorInvalido(format!(
                "«{codigo}» ya está descompuesta aquí: no se sustituye"
            )));
        }
        let o = origen.concepto(de)?;
        if o.descomposicion.is_empty() {
            let precio = origen.precio(de)?;
            self.concepto_mut(codigo)?.precio = precio;
            return Ok(Vec::new());
        }
        let copia = self.clone();
        let mut nuevos = Vec::new();
        let mut pendientes: Vec<String> = o.descomposicion.iter().map(|l| l.hijo.clone()).collect();
        while let Some(c) = pendientes.pop() {
            if self.conceptos.contains_key(&c) {
                continue;
            }
            let concepto = origen.concepto(&c)?.clone();
            pendientes.extend(concepto.descomposicion.iter().map(|l| l.hijo.clone()));
            self.conceptos.insert(c.clone(), concepto);
            nuevos.push(c);
        }
        self.copiar_descuentos_de(origen, &nuevos);
        self.concepto_mut(codigo)?.descomposicion = o.descomposicion.clone();
        if let Err(e) = self.validar() {
            *self = copia;
            return Err(e);
        }
        nuevos.sort();
        Ok(nuevos)
    }

    /// Compone la partida `codigo` (sin descompuesto, p. ej. de un ciego que
    /// junta varias cosas: «ventilador + variador + compuerta») con varias
    /// partidas de `origen`, cada una con su cantidad: quedan como partidas
    /// auxiliares de la de aquí, con todo lo que cuelga de ellas y los
    /// descuentos de fabricante que usan. Con una sola parte de cantidad 1
    /// es [`Self::traer_precio_de`]. Si algo falla, el presupuesto queda
    /// como estaba.
    pub fn componer_de(
        &mut self,
        origen: &Presupuesto,
        codigo: &str,
        partes: &[(String, Decimal)],
    ) -> Result<Vec<String>, ErrorMotor> {
        match partes {
            [] => return Err(ErrorMotor::ValorInvalido("no hay partidas con que componer".into())),
            [(de, c)] if *c == Decimal::ONE => return self.traer_precio_de(origen, codigo, de),
            _ => {}
        }
        let destino = self.concepto(codigo)?;
        if destino.naturaleza != Naturaleza::Partida {
            return Err(ErrorMotor::ValorInvalido(format!("«{codigo}» no es una partida")));
        }
        if !destino.descomposicion.is_empty() {
            return Err(ErrorMotor::ValorInvalido(format!(
                "«{codigo}» ya está descompuesta aquí: no se sustituye"
            )));
        }
        let copia = self.clone();
        let r = (|| {
            let codigos: Vec<String> = partes.iter().map(|(c, _)| c.clone()).collect();
            if codigos.iter().any(|c| c == codigo) {
                return Err(ErrorMotor::ValorInvalido(format!(
                    "«{codigo}» no puede formar parte de sí misma"
                )));
            }
            let (nuevos, _) = self.copiar_conceptos(origen, &codigos)?;
            for (c, cantidad) in partes {
                self.anadir_linea(codigo, c, *cantidad)?;
            }
            Ok(nuevos)
        })();
        if r.is_err() {
            *self = copia;
        }
        r
    }

    /// Copia de `origen` los descuentos de fabricante (y su cadena) que usan
    /// los recursos `codigos` y aquí no existen.
    pub(crate) fn copiar_descuentos_de(&mut self, origen: &Presupuesto, codigos: &[String]) {
        for c in codigos {
            let Some(t) = self.conceptos.get(c).and_then(|x| x.tarifa.clone()) else {
                continue;
            };
            let k = origen.clave_aplicada(&t);
            if self.descuentos.contains_key(&k) {
                continue;
            }
            if let Some(d) = origen.descuentos.get(&k) {
                self.descuentos.insert(k.clone(), *d);
                if let Some(cad) = origen.descuentos_encadenados.get(&k) {
                    self.descuentos_encadenados.insert(k, cad.clone());
                }
            }
        }
    }

    /// Copia de `origen` (una base de precios) los conceptos `codigos` con todo
    /// lo que cuelga de ellos, sin colocarlos en el árbol: quedan disponibles en
    /// la obra para «Añadir línea…», como los conceptos de Presto.
    ///
    /// - No se copian capítulos ni la raíz.
    /// - Lo que ya existe aquí con el mismo código no se toca (se respetan los
    ///   precios propios de la obra).
    ///
    /// Devuelve (añadidos, ya existentes), ordenados. Si algo falla, el
    /// presupuesto queda como estaba.
    pub fn copiar_conceptos(
        &mut self,
        origen: &Presupuesto,
        codigos: &[String],
    ) -> Result<(Vec<String>, Vec<String>), ErrorMotor> {
        let copia = self.clone();
        let mut nuevos = Vec::new();
        let mut existentes = Vec::new();
        let mut pendientes: Vec<String> = codigos.to_vec();
        let mut vistos = std::collections::BTreeSet::new();
        while let Some(c) = pendientes.pop() {
            if !vistos.insert(c.clone()) {
                continue;
            }
            let concepto = match origen.concepto(&c) {
                Ok(x) => x,
                Err(e) => {
                    *self = copia;
                    return Err(e);
                }
            };
            if concepto.naturaleza == Naturaleza::Capitulo || c == origen.raiz {
                continue;
            }
            if self.conceptos.contains_key(&c) {
                if codigos.contains(&c) {
                    existentes.push(c);
                }
                continue;
            }
            pendientes.extend(concepto.descomposicion.iter().map(|l| l.hijo.clone()));
            self.conceptos.insert(c.clone(), concepto.clone());
            nuevos.push(c);
        }
        self.copiar_descuentos_de(origen, &nuevos);
        if let Err(e) = self.validar() {
            *self = copia;
            return Err(e);
        }
        nuevos.sort();
        existentes.sort();
        Ok((nuevos, existentes))
    }

    fn exigir_capitulo(&self, codigo: &str) -> Result<(), ErrorMotor> {
        if self.concepto(codigo)?.naturaleza != Naturaleza::Capitulo {
            return Err(ErrorMotor::ValorInvalido(format!("«{codigo}» no es un capítulo")));
        }
        Ok(())
    }
}
