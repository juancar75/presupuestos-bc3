// SPDX-License-Identifier: GPL-3.0-or-later
//! **Trabajo en equipo**: juntar lo que han cambiado dos personas en la misma
//! obra (fusión a tres bandas).
//!
//! Varios técnicos abren la misma obra (en una carpeta de red) y cada uno
//! cambia lo suyo. Al guardar, si otro guardó antes, el programa junta:
//!
//! - `base`: la revisión que este técnico abrió;
//! - `mio`: lo que tiene ahora en pantalla;
//! - `suyo`: la última revisión guardada por el compañero.
//!
//! Lo que cambió solo uno entra tal cual; lo que cambiaron los dos igual,
//! también. Si los dos cambiaron **lo mismo de forma distinta** (el precio de
//! la misma partida, la misma línea del descompuesto…) se queda lo mío y se
//! devuelve un [`Conflicto`] para que el usuario elija con
//! [`usar_suyo`]. Si uno borró algo que el otro cambió, se conserva (no se
//! pierde trabajo) y también sale como conflicto.
//!
//! Se trabaja campo a campo: las líneas del descompuesto se casan por el
//! código del hijo y las mediciones por (padre, hijo), así que dos personas
//! pueden añadir partidas al mismo capítulo sin pisarse.

use crate::error::ErrorMotor;
use crate::presupuesto::Presupuesto;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Un paso dentro del presupuesto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paso {
    /// Campo de un objeto (o código de concepto dentro de `conceptos`).
    Campo(String),
    /// Línea del descompuesto con este hijo (n.º de aparición si se repite).
    Linea(String, usize),
    /// Medición de (padre, hijo).
    Medicion(String, String),
}

/// Dos cambios distintos sobre lo mismo.
#[derive(Debug, Clone, PartialEq)]
pub struct Conflicto {
    pub ruta: Vec<Paso>,
    /// Lo que queda (lo mío). `None`: lo borré yo.
    pub mio: Option<Value>,
    /// Lo del compañero. `None`: lo borró él.
    pub suyo: Option<Value>,
}

impl Conflicto {
    /// Código del concepto afectado, si lo hay.
    pub fn concepto(&self) -> Option<&str> {
        match self.ruta.as_slice() {
            [Paso::Campo(c), Paso::Campo(k), ..] if c == "conceptos" => Some(k),
            [Paso::Campo(c), Paso::Medicion(_, h)] if c == "mediciones" => Some(h),
            _ => None,
        }
    }

    /// «SR.M2 · precio», «C01 · línea SR.M2 · rendimiento», «medición C01 → SR.M2».
    pub fn donde(&self) -> String {
        let mut partes: Vec<String> = Vec::new();
        let mut pasos = self.ruta.iter().peekable();
        if let Some(Paso::Campo(c)) = pasos.peek()
            && (c == "conceptos" || c == "mediciones")
        {
            pasos.next();
        }
        for p in pasos {
            partes.push(match p {
                Paso::Campo(c) => nombre_campo(c).to_owned(),
                Paso::Linea(h, 0) => format!("línea {h}"),
                Paso::Linea(h, n) => format!("línea {h} ({}ª)", n + 1),
                Paso::Medicion(p, h) => format!("medición {p} → {h}"),
            });
        }
        if partes.is_empty() {
            "obra".into()
        } else {
            partes.join(" · ")
        }
    }
}

fn nombre_campo(c: &str) -> &str {
    match c {
        "precio" => "precio",
        "resumen" => "resumen",
        "texto" => "texto descriptivo",
        "unidad" => "unidad",
        "rendimiento" => "cantidad",
        "factor" => "factor",
        "descomposicion" => "descompuesto",
        "margen" => "margen",
        "venta_fija" => "venta bloqueada",
        "costes_indirectos" => "costes indirectos",
        "descuentos" => "descuentos",
        "nombre" => "nombre de la obra",
        "lineas" => "líneas de medición",
        otro => otro,
    }
}

/// Resultado de juntar.
#[derive(Debug, Clone)]
pub struct Fusion {
    pub presupuesto: Presupuesto,
    pub conflictos: Vec<Conflicto>,
    /// Conceptos que cambió el compañero y entran (para avisar).
    pub del_otro: usize,
}

/// Junta los cambios de `mio` y `suyo` respecto de `base`.
pub fn fusionar(base: &Presupuesto, mio: &Presupuesto, suyo: &Presupuesto) -> Result<Fusion, ErrorMotor> {
    let (b, m, s) = (a_json(base)?, a_json(mio)?, a_json(suyo)?);
    let mut conflictos = Vec::new();
    let mut ruta = Vec::new();
    let r = juntar(Some(&b), Some(&m), Some(&s), &mut ruta, &mut conflictos).unwrap_or(Value::Null);
    let mut p = de_json(r)?;
    reponer_huerfanos(&mut p, mio, suyo, base);
    p.validar()?;
    let del_otro = suyo
        .conceptos
        .iter()
        .filter(|(k, c)| base.conceptos.get(*k) != Some(*c))
        .count()
        + base
            .conceptos
            .keys()
            .filter(|k| !suyo.conceptos.contains_key(*k))
            .count();
    Ok(Fusion {
        presupuesto: p,
        conflictos,
        del_otro,
    })
}

/// Cambia lo mío por lo del compañero en un conflicto.
pub fn usar_suyo(p: &Presupuesto, c: &Conflicto) -> Result<Presupuesto, ErrorMotor> {
    let mut v = a_json(p)?;
    poner(&mut v, &c.ruta, c.suyo.clone());
    let mut r = de_json(v)?;
    reponer_huerfanos(&mut r, p, p, p);
    r.validar()?;
    Ok(r)
}

/// Junta dos mapas de texto (datos de la obra: GG, BI, IVA…). En conflicto
/// se queda lo mío y se devuelve la clave.
pub fn fusionar_mapa(
    base: &BTreeMap<String, String>,
    mio: &BTreeMap<String, String>,
    suyo: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let mut r = BTreeMap::new();
    let mut choques = Vec::new();
    let claves: std::collections::BTreeSet<&String> = base.keys().chain(mio.keys()).chain(suyo.keys()).collect();
    for k in claves {
        let (b, m, s) = (base.get(k), mio.get(k), suyo.get(k));
        let v = if m == s || s == b {
            m
        } else if m == b {
            s
        } else {
            choques.push(k.clone());
            m
        };
        if let Some(v) = v {
            r.insert(k.clone(), v.clone());
        }
    }
    (r, choques)
}

fn a_json(p: &Presupuesto) -> Result<Value, ErrorMotor> {
    serde_json::to_value(p).map_err(|e| ErrorMotor::ValorInvalido(e.to_string()))
}

fn de_json(v: Value) -> Result<Presupuesto, ErrorMotor> {
    serde_json::from_value(v).map_err(|e| ErrorMotor::ValorInvalido(e.to_string()))
}

/// Fusión de un valor. `None` = no existe (borrado o nunca hubo).
fn juntar(
    b: Option<&Value>,
    m: Option<&Value>,
    s: Option<&Value>,
    ruta: &mut Vec<Paso>,
    conflictos: &mut Vec<Conflicto>,
) -> Option<Value> {
    if m == s {
        return m.cloned();
    }
    if m == b {
        return s.cloned();
    }
    if s == b {
        return m.cloned();
    }
    // Los dos cambiaron y de forma distinta
    match (m, s) {
        (Some(Value::Object(mo)), Some(Value::Object(so))) => {
            let vacio = Map::new();
            let bo = match b {
                Some(Value::Object(o)) => o,
                _ => &vacio,
            };
            Some(Value::Object(juntar_objetos(bo, mo, so, ruta, conflictos)))
        }
        (Some(Value::Array(ma)), Some(Value::Array(sa))) if es_mediciones(ruta) => {
            let ba = match b {
                Some(Value::Array(a)) => a.as_slice(),
                _ => &[],
            };
            Some(Value::Array(juntar_mediciones(ba, ma, sa, ruta, conflictos)))
        }
        (Some(Value::Array(ma)), Some(Value::Array(sa))) if es_descompuesto(ruta) => {
            let ba = match b {
                Some(Value::Array(a)) => a.as_slice(),
                _ => &[],
            };
            Some(Value::Array(juntar_lineas(ba, ma, sa, ruta, conflictos)))
        }
        _ => {
            conflictos.push(Conflicto {
                ruta: ruta.clone(),
                mio: m.cloned(),
                suyo: s.cloned(),
            });
            // Borrado frente a cambio: se conserva el que existe
            m.or(s).cloned()
        }
    }
}

fn juntar_objetos(
    b: &Map<String, Value>,
    m: &Map<String, Value>,
    s: &Map<String, Value>,
    ruta: &mut Vec<Paso>,
    conflictos: &mut Vec<Conflicto>,
) -> Map<String, Value> {
    let mut r = Map::new();
    // Orden: el mío, y luego lo nuevo del otro
    let mut claves: Vec<&String> = m.keys().collect();
    for k in s.keys().chain(b.keys()) {
        if !claves.contains(&k) {
            claves.push(k);
        }
    }
    for k in claves {
        ruta.push(Paso::Campo(k.clone()));
        if let Some(v) = juntar(b.get(k), m.get(k), s.get(k), ruta, conflictos) {
            r.insert(k.clone(), v);
        }
        ruta.pop();
    }
    r
}

fn es_descompuesto(ruta: &[Paso]) -> bool {
    matches!(ruta, [Paso::Campo(c), Paso::Campo(_), Paso::Campo(d)] if c == "conceptos" && d == "descomposicion")
}

fn es_mediciones(ruta: &[Paso]) -> bool {
    matches!(ruta, [Paso::Campo(c)] if c == "mediciones")
}

/// Claves (hijo, n.º de aparición) de las líneas.
fn claves_lineas(a: &[Value]) -> Vec<(String, usize)> {
    let mut vistos: BTreeMap<String, usize> = BTreeMap::new();
    a.iter()
        .map(|l| {
            let h = l.get("hijo").and_then(Value::as_str).unwrap_or_default().to_owned();
            let n = vistos.entry(h.clone()).or_default();
            let k = (h, *n);
            *n += 1;
            k
        })
        .collect()
}

/// Junta listas con clave conservando el orden: el mío, y cada elemento nuevo
/// del otro detrás del que lo precede en su lista.
fn juntar_lista<K: Clone + PartialEq>(
    b: &[(K, Value)],
    m: &[(K, Value)],
    s: &[(K, Value)],
    paso: impl Fn(&K) -> Paso,
    ruta: &mut Vec<Paso>,
    conflictos: &mut Vec<Conflicto>,
) -> Vec<Value> {
    let busca = |l: &[(K, Value)], k: &K| l.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    let mut orden: Vec<K> = m.iter().map(|(k, _)| k.clone()).collect();
    for (i, (k, _)) in s.iter().enumerate() {
        if orden.contains(k) {
            continue;
        }
        let tras = s[..i].iter().rev().find_map(|(x, _)| orden.iter().position(|o| o == x));
        match tras {
            Some(p) => orden.insert(p + 1, k.clone()),
            None => orden.insert(0, k.clone()),
        }
    }
    for (k, _) in b {
        if !orden.contains(k) {
            orden.push(k.clone());
        }
    }
    let mut r = Vec::new();
    for k in orden {
        let (bv, mv, sv) = (busca(b, &k), busca(m, &k), busca(s, &k));
        ruta.push(paso(&k));
        if let Some(v) = juntar(bv.as_ref(), mv.as_ref(), sv.as_ref(), ruta, conflictos) {
            r.push(v);
        }
        ruta.pop();
    }
    r
}

fn juntar_lineas(
    b: &[Value],
    m: &[Value],
    s: &[Value],
    ruta: &mut Vec<Paso>,
    conflictos: &mut Vec<Conflicto>,
) -> Vec<Value> {
    let con = |a: &[Value]| -> Vec<((String, usize), Value)> {
        claves_lineas(a).into_iter().zip(a.iter().cloned()).collect()
    };
    juntar_lista(
        &con(b),
        &con(m),
        &con(s),
        |(h, n)| Paso::Linea(h.clone(), *n),
        ruta,
        conflictos,
    )
}

fn clave_medicion(v: &Value) -> (String, String) {
    let t = |i: usize| v.get(i).and_then(Value::as_str).unwrap_or_default().to_owned();
    (t(0), t(1))
}

fn juntar_mediciones(
    b: &[Value],
    m: &[Value],
    s: &[Value],
    ruta: &mut Vec<Paso>,
    conflictos: &mut Vec<Conflicto>,
) -> Vec<Value> {
    // Se junta la medición (3.er elemento) y se vuelve a poner la clave
    let con = |a: &[Value]| -> Vec<((String, String), Value)> {
        a.iter()
            .map(|v| (clave_medicion(v), v.get(2).cloned().unwrap_or(Value::Null)))
            .collect()
    };
    let (bc, mc, sc) = (con(b), con(m), con(s));
    let mut orden: Vec<(String, String)> = Vec::new();
    for (k, _) in mc.iter().chain(sc.iter()).chain(bc.iter()) {
        if !orden.contains(k) {
            orden.push(k.clone());
        }
    }
    let busca =
        |l: &[((String, String), Value)], k: &(String, String)| l.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    let mut r = Vec::new();
    for k in orden {
        ruta.push(Paso::Medicion(k.0.clone(), k.1.clone()));
        let (bv, mv, sv) = (busca(&bc, &k), busca(&mc, &k), busca(&sc, &k));
        if let Some(v) = juntar(bv.as_ref(), mv.as_ref(), sv.as_ref(), ruta, conflictos) {
            r.push(Value::Array(vec![
                Value::String(k.0.clone()),
                Value::String(k.1.clone()),
                v,
            ]));
        }
        ruta.pop();
    }
    r
}

/// Pone `v` en la ruta (o la quita con `None`).
fn poner(raiz: &mut Value, ruta: &[Paso], v: Option<Value>) {
    let Some((ultimo, antes)) = ruta.split_last() else {
        if let Some(v) = v {
            *raiz = v;
        }
        return;
    };
    let mut cur = raiz;
    for p in antes {
        let sig = match (p, &mut *cur) {
            (Paso::Campo(k), Value::Object(o)) => o.entry(k.clone()).or_insert(Value::Object(Map::new())),
            (Paso::Linea(h, n), Value::Array(a)) => {
                let i = claves_lineas(a).iter().position(|(x, y)| x == h && y == n);
                match i {
                    Some(i) => &mut a[i],
                    None => return,
                }
            }
            (Paso::Medicion(pa, hi), Value::Array(a)) => {
                match a.iter().position(|x| clave_medicion(x) == (pa.clone(), hi.clone())) {
                    Some(i) => match a[i].get_mut(2) {
                        Some(x) => x,
                        None => return,
                    },
                    None => return,
                }
            }
            _ => return,
        };
        cur = sig;
    }
    match (ultimo, cur) {
        (Paso::Campo(k), Value::Object(o)) => match v {
            Some(v) => {
                o.insert(k.clone(), v);
            }
            None => {
                o.remove(k);
            }
        },
        (Paso::Linea(h, n), Value::Array(a)) => {
            let i = claves_lineas(a).iter().position(|(x, y)| x == h && y == n);
            match (i, v) {
                (Some(i), Some(v)) => a[i] = v,
                (Some(i), None) => {
                    a.remove(i);
                }
                (None, Some(v)) => a.push(v),
                (None, None) => {}
            }
        }
        (Paso::Medicion(pa, hi), Value::Array(a)) => {
            let i = a.iter().position(|x| clave_medicion(x) == (pa.clone(), hi.clone()));
            let fila = |v| Value::Array(vec![Value::String(pa.clone()), Value::String(hi.clone()), v]);
            match (i, v) {
                (Some(i), Some(v)) => a[i] = fila(v),
                (Some(i), None) => {
                    a.remove(i);
                }
                (None, Some(v)) => a.push(fila(v)),
                (None, None) => {}
            }
        }
        _ => {}
    }
}

/// Si una línea apunta a un concepto que el otro borró, se repone el concepto
/// (de quien lo tenga) para no perder nada ni dejar la obra rota.
fn reponer_huerfanos(p: &mut Presupuesto, mio: &Presupuesto, suyo: &Presupuesto, base: &Presupuesto) {
    loop {
        let faltan: Vec<String> = p
            .conceptos
            .values()
            .flat_map(|c| c.descomposicion.iter().map(|l| l.hijo.clone()))
            .filter(|h| !p.conceptos.contains_key(h))
            .collect();
        if faltan.is_empty() {
            break;
        }
        let mut repuesto = false;
        for h in faltan {
            if let Some(c) = mio
                .conceptos
                .get(&h)
                .or(suyo.conceptos.get(&h))
                .or(base.conceptos.get(&h))
            {
                p.conceptos.insert(h, c.clone());
                repuesto = true;
            }
        }
        if !repuesto {
            break;
        }
    }
    // Mediciones de líneas que ya no existen: fuera
    let lineas: std::collections::BTreeSet<(String, String)> = p
        .conceptos
        .values()
        .flat_map(|c| c.descomposicion.iter().map(move |l| (c.codigo.clone(), l.hijo.clone())))
        .collect();
    p.mediciones.retain(|k, _| lineas.contains(k));
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::concepto::{Concepto, LineaDescomposicion, Naturaleza};
    use crate::ejemplos::suelo_radiante;
    use rust_decimal_macros::dec;

    fn partida_nueva(codigo: &str, recurso: &str) -> Concepto {
        Concepto::partida(
            codigo,
            "ud",
            format!("Partida {codigo}"),
            vec![LineaDescomposicion::new(recurso, dec!(1))],
        )
    }

    fn primer_capitulo(p: &Presupuesto) -> String {
        p.conceptos[&p.raiz].descomposicion[0].hijo.clone()
    }

    fn un_material(p: &Presupuesto) -> String {
        p.conceptos
            .values()
            .find(|c| c.naturaleza == Naturaleza::Material && c.descomposicion.is_empty())
            .unwrap()
            .codigo
            .clone()
    }

    #[test]
    fn cada_uno_cambia_lo_suyo_y_se_junta_todo() {
        let base = suelo_radiante();
        let mat = un_material(&base);
        let cap = primer_capitulo(&base);
        let otra = base.conceptos[&cap].descomposicion[0].hijo.clone();
        // Yo: precio de un material y texto de una partida
        let mut mio = base.clone();
        mio.conceptos.get_mut(&mat).unwrap().precio = dec!(99);
        mio.conceptos.get_mut(&otra).unwrap().texto = Some("Texto mío".into());
        // Él: resumen de la misma partida y una partida nueva en el mismo capítulo
        let mut suyo = base.clone();
        suyo.conceptos.get_mut(&otra).unwrap().resumen = "Resumen de Ana".into();
        suyo.conceptos.insert("NUEVA.1".into(), partida_nueva("NUEVA.1", &mat));
        suyo.conceptos
            .get_mut(&cap)
            .unwrap()
            .descomposicion
            .push(LineaDescomposicion::new("NUEVA.1", dec!(3)));
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert!(f.conflictos.is_empty(), "{:?}", f.conflictos);
        let p = &f.presupuesto;
        assert_eq!(p.conceptos[&mat].precio, dec!(99));
        assert_eq!(p.conceptos[&otra].texto.as_deref(), Some("Texto mío"));
        assert_eq!(p.conceptos[&otra].resumen, "Resumen de Ana");
        assert!(p.conceptos[&cap].descomposicion.iter().any(|l| l.hijo == "NUEVA.1"));
        assert!(f.del_otro >= 2);
    }

    #[test]
    fn los_dos_anaden_partidas_al_mismo_capitulo() {
        let base = suelo_radiante();
        let mat = un_material(&base);
        let cap = primer_capitulo(&base);
        let n = base.conceptos[&cap].descomposicion.len();
        let mut mio = base.clone();
        mio.conceptos.insert("MIA.1".into(), partida_nueva("MIA.1", &mat));
        mio.conceptos
            .get_mut(&cap)
            .unwrap()
            .descomposicion
            .push(LineaDescomposicion::new("MIA.1", dec!(1)));
        let mut suyo = base.clone();
        suyo.conceptos.insert("SUYA.1".into(), partida_nueva("SUYA.1", &mat));
        suyo.conceptos
            .get_mut(&cap)
            .unwrap()
            .descomposicion
            .insert(0, LineaDescomposicion::new("SUYA.1", dec!(2)));
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert!(f.conflictos.is_empty());
        let d = &f.presupuesto.conceptos[&cap].descomposicion;
        assert_eq!(d.len(), n + 2);
        assert_eq!(d[0].hijo, "SUYA.1", "respeta dónde la puso él");
        assert_eq!(d.last().unwrap().hijo, "MIA.1");
    }

    #[test]
    fn lo_mismo_cambiado_distinto_es_conflicto_y_se_puede_elegir() {
        let base = suelo_radiante();
        let mat = un_material(&base);
        let mut mio = base.clone();
        mio.conceptos.get_mut(&mat).unwrap().precio = dec!(10);
        let mut suyo = base.clone();
        suyo.conceptos.get_mut(&mat).unwrap().precio = dec!(12);
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert_eq!(f.conflictos.len(), 1);
        let c = &f.conflictos[0];
        assert_eq!(c.concepto(), Some(mat.as_str()));
        assert_eq!(c.donde(), format!("{mat} · precio"));
        assert_eq!(f.presupuesto.conceptos[&mat].precio, dec!(10), "se queda lo mío");
        let p = usar_suyo(&f.presupuesto, c).unwrap();
        assert_eq!(p.conceptos[&mat].precio, dec!(12));
        // Si los dos ponen lo mismo, no hay conflicto
        suyo.conceptos.get_mut(&mat).unwrap().precio = dec!(10);
        assert!(fusionar(&base, &mio, &suyo).unwrap().conflictos.is_empty());
    }

    #[test]
    fn misma_linea_cambiada_distinto_es_conflicto_de_esa_linea() {
        let base = suelo_radiante();
        let cap = primer_capitulo(&base);
        let h = base.conceptos[&cap].descomposicion[0].hijo.clone();
        let mut mio = base.clone();
        mio.conceptos.get_mut(&cap).unwrap().descomposicion[0].rendimiento = dec!(7);
        let mut suyo = base.clone();
        suyo.conceptos.get_mut(&cap).unwrap().descomposicion[0].rendimiento = dec!(8);
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert_eq!(f.conflictos.len(), 1);
        assert_eq!(
            f.conflictos[0].donde(),
            format!("{cap} · descompuesto · línea {h} · cantidad")
        );
        let p = usar_suyo(&f.presupuesto, &f.conflictos[0]).unwrap();
        assert_eq!(p.conceptos[&cap].descomposicion[0].rendimiento, dec!(8));
    }

    #[test]
    fn borrar_lo_que_el_otro_cambio_no_pierde_su_trabajo() {
        let base = suelo_radiante();
        let cap = primer_capitulo(&base);
        let partida = base.conceptos[&cap].descomposicion[0].hijo.clone();
        // Yo quito la partida del capítulo; él le cambia la cantidad
        let mut mio = base.clone();
        mio.conceptos.get_mut(&cap).unwrap().descomposicion.remove(0);
        mio.mediciones.remove(&(cap.clone(), partida.clone()));
        let mut suyo = base.clone();
        suyo.conceptos.get_mut(&cap).unwrap().descomposicion[0].rendimiento = dec!(55);
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert!(!f.conflictos.is_empty());
        assert!(
            f.presupuesto.conceptos[&cap]
                .descomposicion
                .iter()
                .any(|l| l.hijo == partida),
            "se conserva lo que él cambió"
        );
        // Y si él no la tocó, se borra sin preguntar
        let f = fusionar(&base, &mio, &base.clone()).unwrap();
        assert!(f.conflictos.is_empty());
        assert!(
            !f.presupuesto.conceptos[&cap]
                .descomposicion
                .iter()
                .any(|l| l.hijo == partida)
        );
    }

    #[test]
    fn concepto_borrado_por_el_otro_pero_usado_por_mi_se_repone() {
        let base = suelo_radiante();
        let mat = un_material(&base);
        // Él borra todos los usos del material y el material
        let mut suyo = base.clone();
        for c in suyo.conceptos.values_mut() {
            c.descomposicion.retain(|l| l.hijo != mat);
        }
        suyo.conceptos.remove(&mat);
        suyo.mediciones.retain(|(_, h), _| h != &mat);
        // Yo lo uso en una partida nueva
        let cap = primer_capitulo(&base);
        let mut mio = base.clone();
        mio.conceptos.insert("MIA.2".into(), partida_nueva("MIA.2", &mat));
        mio.conceptos
            .get_mut(&cap)
            .unwrap()
            .descomposicion
            .push(LineaDescomposicion::new("MIA.2", dec!(1)));
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert!(f.presupuesto.conceptos.contains_key(&mat), "no queda la obra rota");
        f.presupuesto.validar().unwrap();
    }

    #[test]
    fn mediciones_de_partidas_distintas_se_juntan() {
        let base = suelo_radiante();
        let claves: Vec<(String, String)> = base.mediciones.keys().take(2).cloned().collect();
        if claves.len() < 2 {
            return;
        }
        let mut mio = base.clone();
        mio.mediciones.get_mut(&claves[0]).unwrap().lineas.clear();
        let mut suyo = base.clone();
        suyo.mediciones.get_mut(&claves[1]).unwrap().lineas.clear();
        let f = fusionar(&base, &mio, &suyo).unwrap();
        assert!(f.conflictos.is_empty());
        assert!(f.presupuesto.mediciones[&claves[0]].lineas.is_empty());
        assert!(f.presupuesto.mediciones[&claves[1]].lineas.is_empty());
    }

    #[test]
    fn datos_de_la_obra_se_juntan_por_clave() {
        let m = |v: &[(&str, &str)]| {
            v.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<BTreeMap<_, _>>()
        };
        let base = m(&[("gg", "13"), ("bi", "6")]);
        let mio = m(&[("gg", "15"), ("bi", "6")]);
        let suyo = m(&[("gg", "13"), ("bi", "8")]);
        let (r, ch) = fusionar_mapa(&base, &mio, &suyo);
        assert_eq!(r, m(&[("gg", "15"), ("bi", "8")]));
        assert!(ch.is_empty());
        let suyo = m(&[("gg", "14"), ("bi", "6")]);
        let (r, ch) = fusionar_mapa(&base, &mio, &suyo);
        assert_eq!(r["gg"], "15");
        assert_eq!(ch, vec!["gg".to_string()]);
    }
}
