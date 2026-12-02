// SPDX-License-Identifier: GPL-3.0-or-later
//! **Búsqueda por significado en local.** Convierte un texto en un vector
//! con un modelo estático [Model2Vec](https://github.com/MinishLab/model2vec)
//! (por defecto `potion-multilingual-128M`, licencia MIT, destilado de
//! BAAI/bge-m3, también MIT): el vector de cada pieza del texto se lee de una
//! tabla y se promedia. Sin red neuronal en marcha, sin GPU y sin enviar
//! nada fuera del ordenador: unos microsegundos por partida.
//!
//! El modelo no va en el programa (unos 500 MB): se descarga una vez a la
//! carpeta `modelos` junto a la biblioteca ([`carpeta_modelo`]).
//!
//! Para ocupar poca memoria, la tabla se guarda en 8 bits por número con un
//! factor por fila (unos 130 MB en vez de 500); el parecido (coseno) apenas
//! cambia.

// Los vectores son medidas de parecido, no importes: aquí sí se calcula con
// coma flotante (el dinero sigue siempre en Decimal).
#![allow(clippy::float_arithmetic)]

use safetensors::{Dtype, SafeTensors};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokenizers::Tokenizer;

/// Modelo por defecto y de dónde se descarga.
pub const MODELO: &str = "potion-multilingual-128M";
pub const REPOSITORIO: &str = "minishlab/potion-multilingual-128M";
/// Ficheros del modelo (el último es el grande).
pub const FICHEROS: [&str; 3] = ["config.json", "tokenizer.json", "model.safetensors"];

/// Dirección de descarga de un fichero del modelo.
pub fn url(fichero: &str) -> String {
    format!("https://huggingface.co/{REPOSITORIO}/resolve/main/{fichero}")
}

/// Carpeta del modelo: `modelos/<MODELO>` junto al fichero de la biblioteca
/// (compartida con el equipo si la biblioteca lo está).
pub fn carpeta_modelo(ruta_biblioteca: &Path) -> PathBuf {
    ruta_biblioteca
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("modelos")
        .join(MODELO)
}

/// Están los tres ficheros del modelo.
pub fn hay_modelo(carpeta: &Path) -> bool {
    FICHEROS.iter().all(|f| carpeta.join(f).is_file())
}

/// Modelo cargado.
pub struct Modelo {
    tok: Tokenizer,
    /// Tabla en 8 bits (filas × dim) y factor de cada fila.
    tabla: Vec<i8>,
    escala: Vec<f32>,
    dim: usize,
    pesos: Option<Vec<f32>>,
    mapa: Option<Vec<usize>>,
    normalizar: bool,
    desconocida: Option<u32>,
}

impl std::fmt::Debug for Modelo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Modelo")
            .field("filas", &self.escala.len())
            .field("dim", &self.dim)
            .finish_non_exhaustive()
    }
}

fn numeros(t: &safetensors::tensor::TensorView<'_>) -> Result<Vec<f32>, String> {
    let d = t.data();
    let v: Vec<f32> = match t.dtype() {
        Dtype::F32 => d
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect(),
        Dtype::F16 => d
            .chunks_exact(2)
            .map(|b| f16_a_f32(u16::from_le_bytes([b[0], b[1]])))
            .collect(),
        Dtype::BF16 => d
            .chunks_exact(2)
            .map(|b| f32::from_bits(u32::from(u16::from_le_bytes([b[0], b[1]])) << 16))
            .collect(),
        Dtype::I64 => d
            .chunks_exact(8)
            .map(|b| i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) as f32)
            .collect(),
        Dtype::I32 => d
            .chunks_exact(4)
            .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32)
            .collect(),
        otro => return Err(format!("tipo de número no admitido en el modelo: {otro:?}")),
    };
    Ok(v)
}

fn enteros(t: &safetensors::tensor::TensorView<'_>) -> Result<Vec<usize>, String> {
    let d = t.data();
    let v: Vec<i64> = match t.dtype() {
        Dtype::I64 => d
            .chunks_exact(8)
            .map(|b| i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
            .collect(),
        Dtype::I32 => d
            .chunks_exact(4)
            .map(|b| i64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])))
            .collect(),
        otro => return Err(format!("tipo de «mapping» no admitido: {otro:?}")),
    };
    v.into_iter()
        .map(|x| usize::try_from(x).map_err(|_| "«mapping» con índices negativos".to_owned()))
        .collect()
}

/// Media precisión (IEEE 754 binary16) a f32.
fn f16_a_f32(h: u16) -> f32 {
    let signo = u32::from(h >> 15) << 31;
    let exp = u32::from((h >> 10) & 0x1f);
    let man = u32::from(h & 0x3ff);
    let bits = match (exp, man) {
        (0, 0) => signo,
        (0, m) => {
            // Subnormal: normalizar
            let mut e = 127 - 15 + 1;
            let mut m = m;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            signo | (e << 23) | ((m & 0x3ff) << 13)
        }
        (0x1f, m) => signo | 0x7f80_0000 | (m << 13),
        (e, m) => signo | ((e + 127 - 15) << 23) | (m << 13),
    };
    f32::from_bits(bits)
}

impl Modelo {
    /// Carga el modelo de su carpeta (`config.json`, `tokenizer.json`,
    /// `model.safetensors`).
    pub fn cargar(carpeta: &Path) -> Result<Self, String> {
        let leer = |f: &str| std::fs::read(carpeta.join(f)).map_err(|e| format!("{f}: {e}"));
        let config = leer("config.json").unwrap_or_else(|_| b"{}".to_vec());
        Self::desde_bytes(&leer("tokenizer.json")?, &leer("model.safetensors")?, &config)
    }

    /// Carga el modelo de sus tres ficheros en memoria.
    pub fn desde_bytes(tokenizer: &[u8], pesos: &[u8], config: &[u8]) -> Result<Self, String> {
        let tok = Tokenizer::from_bytes(tokenizer).map_err(|e| format!("tokenizer.json: {e}"))?;
        let config: serde_json::Value = serde_json::from_slice(config).unwrap_or_default();
        let normalizar = config
            .get("normalize")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        let st = SafeTensors::deserialize(pesos).map_err(|e| format!("model.safetensors: {e}"))?;
        let emb = st
            .tensor("embeddings")
            .or_else(|_| st.tensor("embedding"))
            .map_err(|_| "model.safetensors no trae la tabla «embeddings»".to_owned())?;
        let forma = emb.shape().to_vec();
        let [filas, dim] = forma[..] else {
            return Err(format!("tabla «embeddings» con forma {forma:?}"));
        };
        if filas == 0 || dim == 0 {
            return Err("tabla «embeddings» vacía".into());
        }
        let datos = numeros(&emb)?;
        // A 8 bits con un factor por fila
        let mut tabla = Vec::with_capacity(filas * dim);
        let mut escala = Vec::with_capacity(filas);
        for fila in datos.chunks_exact(dim) {
            let max = fila.iter().fold(0f32, |m, x| m.max(x.abs()));
            let k = if max > 0.0 { max / 127.0 } else { 1.0 };
            escala.push(k);
            tabla.extend(fila.iter().map(|x| (x / k).round().clamp(-127.0, 127.0) as i8));
        }
        drop(datos);
        let pesos = match st.tensor("weights") {
            Ok(t) => Some(numeros(&t)?),
            Err(_) => None,
        };
        let mapa = match st.tensor("mapping") {
            Ok(t) => Some(enteros(&t)?),
            Err(_) => None,
        };
        if mapa.as_ref().is_some_and(|m| m.iter().any(|&i| i >= filas)) {
            return Err("«mapping» apunta fuera de la tabla".into());
        }
        let desconocida = tok.token_to_id("[UNK]").or_else(|| tok.token_to_id("<unk>"));
        Ok(Self {
            tok,
            tabla,
            escala,
            dim,
            pesos,
            mapa,
            normalizar,
            desconocida,
        })
    }

    pub fn dim(&self) -> usize {
        self.dim
    }

    /// Vector del texto (media de sus piezas; normalizado si el modelo lo
    /// pide). Un texto sin piezas conocidas da un vector de ceros.
    pub fn vector(&self, texto: &str) -> Vec<f32> {
        let mut v = vec![0f32; self.dim];
        let Ok(enc) = self.tok.encode(texto, false) else {
            return v;
        };
        let mut n = 0f32;
        for &id in enc.get_ids().iter().take(512) {
            if Some(id) == self.desconocida {
                continue;
            }
            let Ok(i) = usize::try_from(id) else { continue };
            let fila = match &self.mapa {
                Some(m) => match m.get(i) {
                    Some(&f) => f,
                    None => continue,
                },
                None => i,
            };
            if fila >= self.escala.len() {
                continue;
            }
            let peso = self.pesos.as_ref().and_then(|p| p.get(i).copied()).unwrap_or(1.0);
            let k = self.escala[fila] * peso;
            for (x, &q) in v.iter_mut().zip(&self.tabla[fila * self.dim..(fila + 1) * self.dim]) {
                *x += f32::from(q) * k;
            }
            n += 1.0;
        }
        if n > 0.0 {
            v.iter_mut().for_each(|x| *x /= n);
        }
        if self.normalizar {
            normalizar(&mut v);
        }
        v
    }
}

fn normalizar(v: &mut [f32]) {
    let m = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if m > 0.0 {
        v.iter_mut().for_each(|x| *x /= m);
    }
}

/// Parecido entre dos vectores (coseno, de −1 a 1; 0 si alguno es nulo).
pub fn coseno(a: &[f32], b: &[f32]) -> f32 {
    let (mut ab, mut aa, mut bb) = (0f32, 0f32, 0f32);
    for (x, y) in a.iter().zip(b) {
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    if aa > 0.0 && bb > 0.0 {
        ab / (aa.sqrt() * bb.sqrt())
    } else {
        0.0
    }
}

/// Puntos (0–90) de un coseno: 0,35 → 0; 0,70 → 70. Solo por significado
/// nunca llega a 100: eso queda para la referencia exacta o lo aprendido.
pub fn puntos(cos: f32) -> u32 {
    let p = ((cos - 0.35) / 0.5 * 100.0).round().clamp(0.0, 90.0);
    p as u32
}

/// Coseno en % (0–100) para enseñarlo.
pub fn puntos_coseno(cos: f32) -> u32 {
    (cos * 100.0).round().clamp(0.0, 100.0) as u32
}

/// Huella estable de un texto (FNV-1a de 64 bits), para la caché.
pub fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Vectores ya calculados, por huella del texto. Se guarda en un fichero
/// junto a la biblioteca para no recalcularlos al abrir.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Cache {
    pub dim: usize,
    pub v: HashMap<u64, Vec<f32>>,
}

const CABECERA: &[u8; 8] = b"PPTOVEC1";

impl Cache {
    pub fn a_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16 + self.v.len() * (8 + 4 * self.dim));
        b.extend_from_slice(CABECERA);
        b.extend_from_slice(&u32::try_from(self.dim).unwrap_or(0).to_le_bytes());
        b.extend_from_slice(&u32::try_from(self.v.len()).unwrap_or(0).to_le_bytes());
        let mut claves: Vec<_> = self.v.keys().copied().collect();
        claves.sort_unstable();
        for k in claves {
            b.extend_from_slice(&k.to_le_bytes());
            for x in &self.v[&k] {
                b.extend_from_slice(&x.to_le_bytes());
            }
        }
        b
    }

    /// Lee la caché; si está dañada o es de otra dimensión, vacía.
    pub fn de_bytes(b: &[u8], dim: usize) -> Self {
        let vacia = Self { dim, v: HashMap::new() };
        if b.len() < 16 || &b[..8] != CABECERA {
            return vacia;
        }
        let u32_en = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        if u32_en(8) != dim {
            return vacia;
        }
        let n = u32_en(12);
        let paso = 8 + 4 * dim;
        if b.len() != 16 + n * paso {
            return vacia;
        }
        let v = b[16..]
            .chunks_exact(paso)
            .map(|c| {
                let k = u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                let x = c[8..]
                    .chunks_exact(4)
                    .map(|f| f32::from_le_bytes([f[0], f[1], f[2], f[3]]))
                    .collect();
                (k, x)
            })
            .collect();
        Self { dim, v }
    }
}

impl Modelo {
    /// Modelo pequeño de palabras enteras (sin tildes ni mayúsculas) con
    /// sus vectores: para pruebas y demostraciones, sin descargar nada.
    /// La primera palabra hace de desconocida.
    pub fn de_vocabulario(vocab: &[(&str, Vec<f32>)]) -> Result<Self, String> {
        let dim = vocab.first().map_or(0, |(_, v)| v.len());
        if vocab.iter().any(|(_, v)| v.len() != dim) {
            return Err("todas las palabras deben tener la misma dimensión".into());
        }
        let tok = serde_json::json!({
            "version": "1.0",
            "added_tokens": [],
            "normalizer": {"type": "Sequence", "normalizers": [
                {"type": "NFD"}, {"type": "StripAccents"}, {"type": "Lowercase"}
            ]},
            "pre_tokenizer": {"type": "Whitespace"},
            "post_processor": null,
            "decoder": null,
            "truncation": null,
            "padding": null,
            "model": {
                "type": "WordLevel",
                "unk_token": vocab.first().map_or("[UNK]", |(w, _)| *w),
                "vocab": vocab.iter().enumerate().map(|(i, (w, _))| ((*w).to_owned(), i)).collect::<HashMap<_, _>>()
            }
        });
        let datos: Vec<u8> = vocab
            .iter()
            .flat_map(|(_, v)| v.iter().flat_map(|x| x.to_le_bytes()))
            .collect();
        let vista = safetensors::tensor::TensorView::new(Dtype::F32, vec![vocab.len(), dim], &datos)
            .map_err(|e| e.to_string())?;
        let st = safetensors::serialize([("embeddings", vista)], None).map_err(|e| e.to_string())?;
        let tok = serde_json::to_vec(&tok).map_err(|e| e.to_string())?;
        let mut m = Self::desde_bytes(&tok, &st, br#"{"normalize": true}"#)?;
        m.desconocida = Some(0);
        Ok(m)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn modelo_sintetico() -> Modelo {
        let v = |x: [f32; 4]| x.to_vec();
        Modelo::de_vocabulario(&[
            ("[UNK]", v([0.0, 0.0, 0.0, 0.0])),
            ("valvula", v([1.0, 0.1, 0.0, 0.0])),
            ("llave", v([0.95, 0.2, 0.0, 0.0])),
            ("esfera", v([0.1, 1.0, 0.0, 0.0])),
            ("bola", v([0.15, 0.95, 0.0, 0.0])),
            ("rejilla", v([0.0, 0.0, 1.0, 0.0])),
            ("retorno", v([0.0, 0.0, 0.2, 1.0])),
        ])
        .unwrap()
    }

    #[test]
    fn lo_parecido_por_significado_se_acerca() {
        let m = modelo_sintetico();
        assert_eq!(m.dim(), 4);
        let a = m.vector("Válvula de esfera");
        let b = m.vector("llave de bola");
        let c = m.vector("rejilla de retorno");
        assert!(coseno(&a, &b) > 0.95, "{}", coseno(&a, &b));
        assert!(coseno(&a, &c) < 0.2, "{}", coseno(&a, &c));
        assert!(puntos(coseno(&a, &b)) >= 70);
        assert_eq!(puntos(coseno(&a, &c)), 0);
        // Sin piezas conocidas: ceros
        assert!(m.vector("zzz").iter().all(|x| *x == 0.0));
    }

    #[test]
    fn media_precision() {
        assert_eq!(f16_a_f32(0x3c00), 1.0);
        assert_eq!(f16_a_f32(0xc000), -2.0);
        assert_eq!(f16_a_f32(0x3800), 0.5);
        assert_eq!(f16_a_f32(0), 0.0);
        assert!((f16_a_f32(0x0001) - 5.960_464_5e-8).abs() < 1e-12);
    }

    #[test]
    fn la_cache_ida_y_vuelta() {
        let mut c = Cache {
            dim: 2,
            ..Default::default()
        };
        c.v.insert(huella("a"), vec![0.5, -1.0]);
        c.v.insert(huella("b"), vec![0.25, 2.0]);
        let b = c.a_bytes();
        assert_eq!(Cache::de_bytes(&b, 2), c);
        assert!(Cache::de_bytes(&b, 3).v.is_empty(), "otra dimensión: vacía");
        assert!(Cache::de_bytes(&b[..b.len() - 1], 2).v.is_empty(), "dañada: vacía");
        assert_ne!(huella("a"), huella("b"));
    }

    #[test]
    fn carpeta_junto_a_la_biblioteca() {
        let c = carpeta_modelo(Path::new("/x/biblioteca.json"));
        assert_eq!(c, Path::new("/x/modelos").join(MODELO));
        assert!(!hay_modelo(&c));
        assert!(url("tokenizer.json").starts_with("https://huggingface.co/"));
    }
}

/// Con el modelo real descargado: `PPTO_MODELO=<carpeta> cargo test -p
/// ppto-semantica -- --ignored`.
#[cfg(test)]
mod con_modelo_real {
    use super::*;

    #[test]
    #[ignore = "necesita el modelo descargado (PPTO_MODELO)"]
    fn el_modelo_real_entiende_sinonimos_de_instalaciones() {
        let Ok(c) = std::env::var("PPTO_MODELO") else { return };
        let m = Modelo::cargar(Path::new(&c)).unwrap();
        let q = m.vector("Llave de bola de 1 pulgada");
        let si = m.vector("Válvula de esfera de latón DN25");
        let no = m.vector("Rejilla de retorno de aluminio");
        assert!(
            coseno(&q, &si) > coseno(&q, &no),
            "{} vs {}",
            coseno(&q, &si),
            coseno(&q, &no)
        );
    }
}
