// SPDX-License-Identifier: GPL-3.0-or-later
//! **Características técnicas** de una partida sacadas de su texto: DN (o
//! pulgadas), diámetro exterior, medidas, potencia, caudal, PN, espesor,
//! refrigerante y material. Sirven para que la memoria de obras anteriores
//! no dé por buena una partida «parecida» de otro diámetro o de otra
//! potencia, y para explicar en qué coincide y en qué no.

use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Caracteristicas {
    /// Diámetro nominal (DN, o pulgadas pasadas a DN).
    pub dn: Option<u32>,
    /// Diámetro exterior en mm (Ø).
    pub diametro: Option<u32>,
    /// Medidas en mm (ancho × alto).
    pub medidas: Option<(u32, u32)>,
    pub potencia_kw: Option<Decimal>,
    pub caudal_m3h: Option<Decimal>,
    pub pn: Option<u32>,
    pub espesor_mm: Option<Decimal>,
    /// «R-32», «R-410A»…
    pub refrigerante: Option<String>,
    pub material: Option<&'static str>,
}

/// Pulgadas → DN.
const PULGADAS: &[(&str, u32)] = &[
    ("1/4", 8),
    ("3/8", 10),
    ("1/2", 15),
    ("3/4", 20),
    ("1", 25),
    ("1 1/4", 32),
    ("1 1/2", 40),
    ("2", 50),
    ("2 1/2", 65),
    ("3", 80),
    ("4", 100),
    ("5", 125),
    ("6", 150),
    ("8", 200),
];

/// Materiales, del más concreto al más general.
const MATERIALES: &[(&str, &str)] = &[
    ("acero galvanizado", "acero galvanizado"),
    ("hierro galvanizado", "acero galvanizado"),
    ("galvanizad", "acero galvanizado"),
    ("acero negro", "acero negro"),
    ("hierro negro", "acero negro"),
    ("inoxidable", "acero inoxidable"),
    ("inox", "acero inoxidable"),
    ("multicapa", "multicapa"),
    ("polipropileno", "polipropileno"),
    ("ppr", "polipropileno"),
    ("pe-x", "PEX"),
    ("pex", "PEX"),
    ("polietileno", "polietileno"),
    ("pe100", "polietileno"),
    ("pvc", "PVC"),
    ("cobre", "cobre"),
    ("laton", "latón"),
    ("aluminio", "aluminio"),
    ("fundicion", "fundición"),
];

fn plano(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            '×' => 'x',
            '⌀' => 'ø',
            '”' | '″' | '“' => '"',
            '³' => '3',
            c => c,
        })
        .collect::<String>()
        .replace("''", "\"")
}

/// Número al principio de `s` («0,55kw» → 0.55), con su longitud.
fn numero(s: &str) -> Option<(Decimal, usize)> {
    let n: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    let largo = n.len();
    let n = n.trim_end_matches(['.', ',']).replace(',', ".");
    if n.is_empty() {
        return None;
    }
    Decimal::from_str(&n).ok().map(|d| (d.normalize(), largo))
}

fn entero(s: &str) -> Option<u32> {
    let n: String = s.chars().take_while(char::is_ascii_digit).collect();
    n.parse().ok()
}

/// Número que sigue a `clave` (con espacios, «=» o «-» entre medias).
fn tras(t: &str, clave: &str) -> Option<Decimal> {
    let mut desde = 0;
    while let Some(i) = t[desde..].find(clave) {
        let ini = desde + i;
        // Que la clave empiece palabra
        let antes = t[..ini].chars().next_back();
        if antes.is_none_or(|c| !c.is_alphanumeric()) {
            let resto = t[ini + clave.len()..].trim_start_matches([' ', '=', '-', ':', '.']);
            if let Some((n, _)) = numero(resto) {
                return Some(n);
            }
        }
        desde = ini + clave.len();
    }
    None
}

/// Número que va delante de `unidad` («0,55 kw», «1200m3/h»).
fn antes_de(t: &str, unidad: &str) -> Option<Decimal> {
    let mut desde = 0;
    while let Some(i) = t[desde..].find(unidad) {
        let fin = desde + i;
        let previo = t[..fin].trim_end();
        let inicio = previo
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_digit() || *c == ',' || *c == '.')
            .last()
            .map(|(k, _)| k);
        let despues = t[fin + unidad.len()..].chars().next();
        if let Some(k) = inicio
            && despues.is_none_or(|c| !c.is_alphabetic())
            && let Some((n, _)) = numero(&previo[k..])
        {
            return Some(n);
        }
        desde = fin + unidad.len();
    }
    None
}

/// Primeras pulgadas del texto («1 1/4"», «3/4"», «2"») → DN.
fn pulgadas(t: &str) -> Option<u32> {
    for (i, _) in t.match_indices('"') {
        let previo: String = t[..i].trim_end().to_owned();
        // Hasta dos trozos: «1 1/4» o «3/4» o «2»
        let trozos: Vec<&str> = previo.split_whitespace().rev().take(2).collect();
        let es_pulgada = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '/');
        let candidato = match trozos.as_slice() {
            [b, a] if es_pulgada(a) && es_pulgada(b) && b.contains('/') && !a.contains('/') => format!("{a} {b}"),
            [b, ..] if es_pulgada(b) => (*b).to_owned(),
            _ => continue,
        };
        if let Some((_, dn)) = PULGADAS.iter().find(|(p, _)| *p == candidato) {
            return Some(*dn);
        }
    }
    None
}

/// Primeras medidas «ancho x alto» del texto.
fn medidas(t: &str) -> Option<(u32, u32)> {
    for (i, _) in t.match_indices('x') {
        // Cifra antes (con espacios) y después
        let previo = t[..i].trim_end();
        let a: String = previo
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let resto = t[i + 1..].trim_start();
        let (Ok(x), Some(y)) = (a.parse::<u32>(), entero(resto)) else {
            continue;
        };
        if x >= 10 && y >= 10 {
            return Some((x, y));
        }
    }
    None
}

/// Saca las características técnicas de un texto (resumen o descripción).
pub fn caracteristicas(texto: &str) -> Caracteristicas {
    let t = plano(texto);
    let refrigerante = t.split(|c: char| !(c.is_alphanumeric() || c == '-')).find_map(|w| {
        let r = w.strip_prefix("r-").or_else(|| w.strip_prefix('r'))?;
        let digitos: String = r.chars().take_while(char::is_ascii_digit).collect();
        let resto = &r[digitos.len()..];
        (matches!(
            digitos.as_str(),
            "32" | "410" | "407" | "134" | "290" | "454" | "513" | "744" | "1234"
        ) && resto.chars().all(char::is_alphabetic)
            && resto.len() <= 2)
            .then(|| format!("R-{}{}", digitos, resto.to_uppercase()))
    });
    let material = MATERIALES
        .iter()
        .find(|(k, _)| {
            t.match_indices(k).any(|(i, _)| {
                let antes = t[..i].chars().next_back();
                antes.is_none_or(|c| !c.is_alphanumeric())
            })
        })
        .map(|(_, m)| *m);
    let dn = tras(&t, "dn")
        .and_then(|d| u32::try_from(d.trunc().mantissa()).ok())
        .or_else(|| pulgadas(&t));
    let diametro = tras(&t, "ø")
        .or_else(|| tras(&t, "diametro exterior"))
        .or_else(|| tras(&t, "diametro"))
        .and_then(|d| u32::try_from(d.trunc().mantissa()).ok());
    Caracteristicas {
        dn,
        diametro,
        medidas: medidas(&t),
        potencia_kw: antes_de(&t, "kw"),
        caudal_m3h: antes_de(&t, "m3/h"),
        pn: tras(&t, "pn").and_then(|d| u32::try_from(d.trunc().mantissa()).ok()),
        espesor_mm: tras(&t, "espesor").or_else(|| tras(&t, "e=")),
        refrigerante,
        material,
    }
}

impl Caracteristicas {
    /// Las que tiene, en texto («DN25», «400x300 mm»…).
    pub fn etiquetas(&self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(x) = self.dn {
            v.push(format!("DN{x}"));
        }
        if let Some(x) = self.diametro {
            v.push(format!("Ø{x}"));
        }
        if let Some((a, b)) = self.medidas {
            v.push(format!("{a}x{b}"));
        }
        if let Some(x) = self.potencia_kw {
            v.push(format!("{x} kW"));
        }
        if let Some(x) = self.caudal_m3h {
            v.push(format!("{x} m³/h"));
        }
        if let Some(x) = self.pn {
            v.push(format!("PN{x}"));
        }
        if let Some(x) = self.espesor_mm {
            v.push(format!("e {x} mm"));
        }
        if let Some(x) = &self.refrigerante {
            v.push(x.clone());
        }
        if let Some(x) = self.material {
            v.push(x.to_owned());
        }
        v
    }

    /// Compara lo pedido (`self`) con lo encontrado: (coinciden, difieren).
    /// Solo cuenta lo que tienen los dos.
    pub fn comparar(&self, otra: &Self) -> (Vec<String>, Vec<String>) {
        let mut si = Vec::new();
        let mut no = Vec::new();
        let mut ver = |a: Option<String>, b: Option<String>| {
            if let (Some(a), Some(b)) = (a, b) {
                if a == b {
                    si.push(a);
                } else {
                    no.push(format!("{b} (se pide {a})"));
                }
            }
        };
        ver(self.dn.map(|x| format!("DN{x}")), otra.dn.map(|x| format!("DN{x}")));
        ver(
            self.diametro.map(|x| format!("Ø{x}")),
            otra.diametro.map(|x| format!("Ø{x}")),
        );
        ver(
            self.medidas.map(|(a, b)| format!("{a}x{b}")),
            otra.medidas.map(|(a, b)| format!("{a}x{b}")),
        );
        ver(
            self.potencia_kw.map(|x| format!("{x} kW")),
            otra.potencia_kw.map(|x| format!("{x} kW")),
        );
        ver(
            self.caudal_m3h.map(|x| format!("{x} m³/h")),
            otra.caudal_m3h.map(|x| format!("{x} m³/h")),
        );
        ver(self.pn.map(|x| format!("PN{x}")), otra.pn.map(|x| format!("PN{x}")));
        ver(
            self.espesor_mm.map(|x| format!("e {x} mm")),
            otra.espesor_mm.map(|x| format!("e {x} mm")),
        );
        ver(self.refrigerante.clone(), otra.refrigerante.clone());
        ver(self.material.map(str::to_owned), otra.material.map(str::to_owned));
        (si, no)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn saca_las_caracteristicas() {
        let c = caracteristicas(
            "Conjunto de llenado con tubería de acero galvanizado 1\", válvula de seguridad 1/2\" PN-16. Diámetro 25 mm.",
        );
        assert_eq!(c.dn, Some(25));
        assert_eq!(c.material, Some("acero galvanizado"));
        assert_eq!(c.pn, Some(16));
        assert_eq!(c.diametro, Some(25));
        let r = caracteristicas("Rejilla de retorno DMT-AR 1000 x 150 con portafiltro, aluminio");
        assert_eq!(r.medidas, Some((1000, 150)));
        assert_eq!(r.material, Some("aluminio"));
        let v = caracteristicas("Unidad interior VRF 2,8 kW R-32, caudal 540 m3/h");
        assert_eq!(v.potencia_kw, Some(dec!(2.8)));
        assert_eq!(v.caudal_m3h, Some(dec!(540)));
        assert_eq!(v.refrigerante.as_deref(), Some("R-32"));
        let t = caracteristicas("Tubo helicoidal Ø250 espesor 0,6 mm");
        assert_eq!(t.diametro, Some(250));
        assert_eq!(t.espesor_mm, Some(dec!(0.6)));
        assert_eq!(caracteristicas("Válvula de esfera 1 1/4\"").dn, Some(32));
        assert_eq!(caracteristicas("Válvula DN 50 PN16").dn, Some(50));
        assert_eq!(caracteristicas("Gas R410A").refrigerante.as_deref(), Some("R-410A"));
        // Una palabra que empieza por «dn» o «r» no es dato
        assert_eq!(caracteristicas("Rejilla de aluminio").refrigerante, None);
    }

    #[test]
    fn compara_lo_pedido_con_lo_encontrado() {
        let pedida = caracteristicas("Válvula de esfera 1\" latón PN25");
        let otra = caracteristicas("Válvula de esfera 1 1/4\" latón PN25");
        let (si, no) = pedida.comparar(&otra);
        assert_eq!(si, ["PN25", "latón"]);
        assert_eq!(no, ["DN32 (se pide DN25)"]);
        assert_eq!(pedida.etiquetas(), ["DN25", "PN25", "latón"]);
    }
}
