// SPDX-License-Identifier: GPL-3.0-or-later
//! Edición estructural (P-014): crear, añadir, quitar, ordenar y borrar,
//! con cifras calculadas a mano.

use ppto_core::ejemplos::suelo_radiante;
use ppto_core::{Naturaleza, Presupuesto};
use rust_decimal_macros::dec;

#[test]
fn presupuesto_desde_cero() {
    // Obra nueva: C01 con una partida de 2 recursos y un 3 % de medios auxiliares.
    // P1 = 0,5 h × 20,00 + 2 m × 3,10 = 10,00 + 6,20 = 16,20; 3 % de 16,20 = 0,486 → 0,49
    // (Presto: 16,20/100 = 0,162 × 3 = 0,486 → 0,49). P1 = 16,69 €/m.
    // Medición 12 m → importe 200,28 €.
    let mut p = Presupuesto::new("Nueva", "OBRA", "Obra nueva");
    p.nuevo_capitulo("OBRA", "C01", "Fontanería").unwrap();
    p.nueva_partida("C01", "P1", "m", "Tubería PPR 20 mm").unwrap();
    p.nuevo_recurso("MO1", "h", "Oficial fontanero", Naturaleza::ManoObra, dec!(20))
        .unwrap();
    p.nuevo_recurso("MT1", "m", "Tubo PPR 20", Naturaleza::Material, dec!(3.10))
        .unwrap();
    p.nuevo_recurso("%MA", "%", "Medios auxiliares", Naturaleza::Porcentaje, dec!(0))
        .unwrap();
    p.anadir_linea("P1", "MO1", dec!(0.5)).unwrap();
    p.anadir_linea("P1", "MT1", dec!(2)).unwrap();
    p.anadir_linea("P1", "%MA", dec!(3)).unwrap();
    p.fijar_rendimiento("C01", "P1", dec!(12)).unwrap();
    assert_eq!(p.precio("P1").unwrap(), dec!(16.69));
    assert_eq!(p.pem().unwrap(), dec!(200.28));

    // Reordenar: %MA arriba del todo no tiene base → P1 = 16,20
    p.mover_linea("P1", "%MA", true).unwrap();
    p.mover_linea("P1", "%MA", true).unwrap();
    p.mover_linea("P1", "%MA", true).unwrap(); // ya es la primera: no hace nada
    assert_eq!(p.concepto("P1").unwrap().descomposicion[0].hijo, "%MA");
    assert_eq!(p.precio("P1").unwrap(), dec!(16.20));
    p.mover_linea("P1", "%MA", false).unwrap();
    p.mover_linea("P1", "%MA", false).unwrap();
    assert_eq!(p.precio("P1").unwrap(), dec!(16.69));
    assert_eq!(p.codigo_libre("C", 2), "C02");
}

#[test]
fn reglas_que_protegen_el_presupuesto() {
    let mut p = suelo_radiante();
    let antes = p.clone();
    let err = |r: Result<(), ppto_core::ErrorMotor>| r.unwrap_err().to_string();
    // Partida dentro de sí misma (directa o indirecta) → circular, y no se toca nada
    assert!(err(p.anadir_linea("SR.M2", "SR.M2", dec!(1))).contains("circular"));
    // Recurso en un capítulo, capítulo en una partida, recurso descompuesto
    assert!(err(p.anadir_linea("C01", "MO.OF1F", dec!(1))).contains("solo puede haber"));
    assert!(err(p.anadir_linea("SR.M2", "C01", dec!(1))).contains("no puede formar parte"));
    // Un recurso con líneas pasa a compuesto, pero no si la línea lo hace circular
    assert!(err(p.anadir_linea("MO.OF1F", "SR.M2", dec!(1))).contains("circular"));
    // Repetido, código duplicado o con caracteres reservados de BC3
    assert!(err(p.anadir_linea("C01", "SR.M2", dec!(1))).contains("ya está"));
    assert!(err(p.nueva_partida("C01", "SR.M2", "m2", "x")).contains("duplicado"));
    assert!(err(p.nueva_partida("C01", "A|B", "m2", "x")).contains("reservado"));
    assert!(err(p.nueva_partida("C01", " ", "m2", "x")).contains("vacío"));
    assert!(err(p.nueva_partida("SR.M2", "NUEVA", "m2", "x")).contains("no es un capítulo"));
    // Borrar algo en uso o la raíz
    assert!(err(p.borrar_concepto("MO.OF1F")).contains("se usa en"));
    assert!(err(p.borrar_concepto(&p.raiz.clone())).contains("raíz"));
    assert_eq!(p, antes);
}

#[test]
fn quitar_y_purgar() {
    // Quitar SR.COL8 (3 × 242,75 = 728,25) de C01: PEM 7.005,15 → 6.276,90.
    let mut p = suelo_radiante();
    let total = p.conceptos.len();
    let borrados = p.quitar_y_purgar("C01", "SR.COL8").unwrap();
    assert_eq!(p.pem().unwrap(), dec!(6276.90));
    // Se borra la partida y los recursos que solo usaba ella; los compartidos quedan
    assert!(borrados.contains(&"SR.COL8".to_owned()));
    for b in &borrados {
        assert!(!p.conceptos.contains_key(b));
        assert!(p.padres(b).is_empty());
    }
    assert_eq!(p.conceptos.len(), total - borrados.len());
    assert!(p.conceptos.contains_key("MO.OF1F"), "lo usa SR.M2");
    assert!(!p.mediciones.contains_key(&("C01".into(), "SR.COL8".into())));
    p.validar().unwrap();

    // quitar_linea no borra el concepto: se puede volver a colgar
    let mut q = suelo_radiante();
    q.quitar_linea("C01", "SR.COL8").unwrap();
    assert!(q.conceptos.contains_key("SR.COL8"));
    q.anadir_linea("C01", "SR.COL8", dec!(3)).unwrap();
    assert_eq!(q.pem().unwrap(), dec!(7005.15));
}

#[test]
fn subpartidas_a_varios_niveles_como_presto() {
    // P1 (m) = 1 × AUX1 + 0,1 h × 20,00; AUX1 (ud) = 2 × AUX2 + 1 m × 3,10;
    // AUX2 (ud) = 0,5 h × 20,00 = 10,00 → AUX1 = 20,00 + 3,10 = 23,10 → P1 = 23,10 + 2,00 = 25,10.
    // 10 m → PEM 251,00 €.
    let mut p = Presupuesto::new("t", "OBRA", "Obra");
    p.nuevo_capitulo("OBRA", "C01", "Cap").unwrap();
    p.nueva_partida("C01", "P1", "m", "Partida").unwrap();
    p.nuevo_recurso("MO", "h", "Oficial", Naturaleza::ManoObra, dec!(20))
        .unwrap();
    p.nuevo_recurso("MT", "m", "Tubo", Naturaleza::Material, dec!(3.10))
        .unwrap();
    p.nuevo_recurso("AUX1", "ud", "Subpartida", Naturaleza::Partida, dec!(999))
        .unwrap();
    p.nuevo_recurso("AUX2", "ud", "Sub-subpartida", Naturaleza::Partida, dec!(0))
        .unwrap();
    p.anadir_linea("P1", "AUX1", dec!(1)).unwrap();
    p.anadir_linea("P1", "MO", dec!(0.1)).unwrap();
    p.anadir_linea("AUX1", "AUX2", dec!(2)).unwrap();
    p.anadir_linea("AUX1", "MT", dec!(1)).unwrap();
    p.anadir_linea("AUX2", "MO", dec!(0.5)).unwrap();
    p.fijar_rendimiento("C01", "P1", dec!(10)).unwrap();
    assert_eq!(p.precio("AUX2").unwrap(), dec!(10.00));
    assert_eq!(p.precio("AUX1").unwrap(), dec!(23.10));
    assert_eq!(p.precio("P1").unwrap(), dec!(25.10));
    assert_eq!(p.pem().unwrap(), dec!(251.00));
    assert_eq!(p.ruta("AUX2"), ["OBRA", "C01", "P1", "AUX1", "AUX2"]);
    // Ciclo indirecto: AUX2 no puede contener a P1
    assert!(
        p.anadir_linea("AUX2", "P1", dec!(1))
            .unwrap_err()
            .to_string()
            .contains("circular")
    );
    assert!(p.nuevo_recurso("X", "", "x", Naturaleza::Capitulo, dec!(0)).is_err());
}

#[test]
fn trasladar_partidas_entre_capitulos_como_arrastrar() {
    // Suelo radiante: C01 con SR.M2 (210 m², con medición) y SR.COL8 (3 ud).
    let mut p = suelo_radiante();
    p.nuevo_capitulo(&p.raiz.clone(), "C02", "Colectores").unwrap();
    // SR.M2 a C02: conserva cantidad y hoja de medición; el PEM no cambia
    p.trasladar_linea("C01", "SR.M2", "C02", None).unwrap();
    assert_eq!(p.pem().unwrap(), dec!(7005.15));
    assert!(p.mediciones.contains_key(&("C02".into(), "SR.M2".into())));
    assert!(!p.mediciones.contains_key(&("C01".into(), "SR.M2".into())));
    assert_eq!(p.lineas_valoradas("C02").unwrap()[0].importe, dec!(6276.90));
    // Volver a C01 delante de SR.COL8
    p.trasladar_linea("C02", "SR.M2", "C01", Some("SR.COL8")).unwrap();
    let orden: Vec<_> = p
        .concepto("C01")
        .unwrap()
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    assert_eq!(orden, ["SR.M2", "SR.COL8"]);
    // Reordenar dentro del mismo capítulo
    p.trasladar_linea("C01", "SR.COL8", "C01", Some("SR.M2")).unwrap();
    assert_eq!(p.concepto("C01").unwrap().descomposicion[0].hijo, "SR.COL8");
    // Capítulo dentro de otro capítulo (subcapítulo)
    p.trasladar_linea(&p.raiz.clone(), "C02", "C01", None).unwrap();
    assert_eq!(p.ruta("C02"), [p.raiz.clone(), "C01".into(), "C02".into()]);
    // Prohibido: capítulo dentro de sí mismo, partida en una partida que ya la contiene...
    let antes = p.clone();
    assert!(p.trasladar_linea("C01", "C02", "C02", None).is_err());
    assert!(
        p.trasladar_linea(&p.raiz.clone(), "C01", "C02", None)
            .unwrap_err()
            .to_string()
            .contains("circular")
    );
    assert_eq!(p, antes, "los intentos fallidos no tocan nada");
}

#[test]
fn copiar_partida_a_un_subcapitulo() {
    // Suelo radiante (PEM 7.005,15): SR.M2 = 210 m² × 29,89 = 6.276,90 con medición.
    let mut p = suelo_radiante();
    p.nuevo_capitulo("C01", "C01.01", "Planta baja").unwrap();
    p.copiar_linea("C01", "SR.M2", "C01.01").unwrap();
    // Misma partida en dos sitios: el PEM suma las dos líneas (7.005,15 + 6.276,90)
    assert_eq!(p.pem().unwrap(), dec!(13282.05));
    assert!(p.mediciones.contains_key(&("C01.01".into(), "SR.M2".into())));
    // Cantidad independiente en cada sitio: 100 m² × 29,89 = 2.989,00
    p.fijar_rendimiento("C01.01", "SR.M2", dec!(100)).unwrap();
    assert_eq!(p.lineas_valoradas("C01.01").unwrap()[0].importe, dec!(2989.00));
    assert_eq!(p.pem().unwrap(), dec!(9994.15));
    // No se puede pegar dos veces en el mismo capítulo; no toca nada
    let antes = p.clone();
    assert!(p.copiar_linea("C01", "SR.M2", "C01.01").is_err());
    assert_eq!(p, antes);
}

#[test]
fn copiar_conceptos_de_una_base() {
    // Base sintética: partida PB1 = 2 h × 20,00 (MO.B) + 1 ud × 5,00 (MT.B) = 45,00
    let mut base = Presupuesto::new("Base", "BASE", "Base");
    base.nuevo_capitulo("BASE", "CB", "Cap").unwrap();
    base.nueva_partida("CB", "PB1", "ud", "Partida de base").unwrap();
    base.nuevo_recurso("MO.B", "h", "Oficial", Naturaleza::ManoObra, dec!(20))
        .unwrap();
    base.nuevo_recurso("MT.B", "ud", "Pieza", Naturaleza::Material, dec!(5))
        .unwrap();
    base.nuevo_recurso("MO.C", "ud", "Colocación rejilla", Naturaleza::ManoObra, dec!(32.50))
        .unwrap();
    base.anadir_linea("PB1", "MO.B", dec!(2)).unwrap();
    base.anadir_linea("PB1", "MT.B", dec!(1)).unwrap();

    let mut p = suelo_radiante();
    let pem = p.pem().unwrap();
    // La partida trae su descompuesto; el capítulo de la base no se copia
    let (nuevos, ya) = p
        .copiar_conceptos(&base, &["PB1".into(), "MO.C".into(), "CB".into()])
        .unwrap();
    assert_eq!(nuevos, ["MO.B", "MO.C", "MT.B", "PB1"]);
    assert!(ya.is_empty());
    assert_eq!(p.precio("PB1").unwrap(), dec!(45.00));
    assert!(!p.conceptos.contains_key("CB"));
    // Sin colocar en el árbol: el PEM no cambia
    assert_eq!(p.pem().unwrap(), pem);
    // Lo que ya existe en la obra no se toca
    p.fijar_precio("MO.C", dec!(30)).unwrap();
    let (nuevos, ya) = p.copiar_conceptos(&base, &["MO.C".into()]).unwrap();
    assert!(nuevos.is_empty());
    assert_eq!(ya, ["MO.C"]);
    assert_eq!(p.precio("MO.C").unwrap(), dec!(30));
    // Un código que no está en la base: error y nada cambia
    let antes = p.clone();
    assert!(p.copiar_conceptos(&base, &["NO.EXISTE".into(), "PB1".into()]).is_err());
    assert_eq!(p, antes);
}

#[test]
fn partida_sin_descomponer_con_precio_directo() {
    // Presupuesto ciego: P1 (12 m) a 15,50 €/m directo = 186,00; al descomponerla manda el descompuesto
    let mut p = Presupuesto::new("t", "OBRA", "Obra");
    p.nuevo_capitulo("OBRA", "C01", "Cap").unwrap();
    p.nueva_partida("C01", "P1", "m", "Tubería").unwrap();
    p.fijar_rendimiento("C01", "P1", dec!(12)).unwrap();
    p.fijar_precio("P1", dec!(15.50)).unwrap();
    assert_eq!(p.precio("P1").unwrap(), dec!(15.50));
    assert_eq!(p.pem().unwrap(), dec!(186.00));
    // Con CI 10 %: 15,50 × 1,10 = 17,05 → 204,60
    p.costes_indirectos = dec!(10);
    assert_eq!(p.pem().unwrap(), dec!(204.60));
    p.costes_indirectos = dec!(0);
    p.nuevo_recurso("MO", "h", "Oficial", Naturaleza::ManoObra, dec!(20))
        .unwrap();
    p.anadir_linea("P1", "MO", dec!(0.5)).unwrap();
    assert_eq!(p.precio("P1").unwrap(), dec!(10.00));
    assert!(
        p.fijar_precio("P1", dec!(1)).is_err(),
        "descompuesta: su precio sale de las líneas"
    );
}

#[test]
fn traer_precios_de_otra_obra() {
    // Obra «ciego» con SR.M2 (210 m²) y SR.COL8 (3 ud) sin precio; se traen
    // del ejemplo: SR.M2 29,89 y SR.COL8 242,75 → PEM 7.005,15, igual que el original.
    let base = suelo_radiante();
    let mut p = Presupuesto::new("ciego", "OBRA", "Ciego");
    p.nuevo_capitulo("OBRA", "C01", "Cap").unwrap();
    p.nueva_partida("C01", "SR.M2", "m2", "Suelo radiante").unwrap();
    p.nueva_partida("C01", "SR.COL8", "ud", "Colector").unwrap();
    p.fijar_rendimiento("C01", "SR.M2", dec!(210)).unwrap();
    p.fijar_rendimiento("C01", "SR.COL8", dec!(3)).unwrap();
    assert_eq!(p.pem().unwrap(), dec!(0));
    let nuevos = p.traer_precio(&base, "SR.M2").unwrap();
    assert!(nuevos.contains(&"MO.OF1F".to_owned()) && nuevos.contains(&"%MA".to_owned()));
    p.traer_precio(&base, "SR.COL8").unwrap();
    assert_eq!(p.precio("SR.M2").unwrap(), dec!(29.89));
    assert_eq!(p.pem().unwrap(), dec!(7005.15));
    // Ya descompuesta: no se sustituye; inexistente en el origen: error claro
    assert!(
        p.traer_precio(&base, "SR.M2")
            .unwrap_err()
            .to_string()
            .contains("ya está descompuesta")
    );
    p.nueva_partida("C01", "OTRA", "ud", "x").unwrap();
    assert!(p.traer_precio(&base, "OTRA").is_err());
    // Precio directo en el origen (partida sin descomponer)
    let mut b2 = Presupuesto::new("b", "B", "B");
    b2.nuevo_capitulo("B", "C", "c").unwrap();
    b2.nueva_partida("C", "OTRA", "ud", "x").unwrap();
    b2.fijar_precio("OTRA", dec!(55.5)).unwrap();
    p.traer_precio(&b2, "OTRA").unwrap();
    assert_eq!(p.precio("OTRA").unwrap(), dec!(55.50));
}

#[test]
fn comparar_dos_revisiones() {
    use ppto_core::comparar::{Estado, comparar};
    // R1: el ejemplo (PEM 7.005,15). R2: 4 colectores (+242,75), sin SR.M2
    // (−6.276,90) y una partida nueva P1 de 2 ud × 100,00 = 200,00.
    let r1 = suelo_radiante();
    let mut r2 = r1.clone();
    r2.fijar_rendimiento("C01", "SR.COL8", dec!(4)).unwrap();
    r2.quitar_linea("C01", "SR.M2").unwrap();
    r2.nueva_partida("C01", "P1", "ud", "Partida nueva").unwrap();
    r2.fijar_rendimiento("C01", "P1", dec!(2)).unwrap();
    r2.fijar_precio("P1", dec!(100)).unwrap();
    let c = comparar(&r1, &r2).unwrap();
    assert_eq!(c.pem_antes, dec!(7005.15));
    // 7.005,15 + 242,75 − 6.276,90 + 200,00 = 1.171,00
    assert_eq!(c.pem_despues, dec!(1171.00));
    assert_eq!(c.diferencia(), dec!(-5834.15));
    assert_eq!(c.variacion_pct(), Some(dec!(-83.28)));
    let por = |cod: &str| c.cambios.iter().find(|x| x.codigo == cod).unwrap();
    assert_eq!(por("SR.COL8").estado, Estado::Cambiada);
    assert_eq!(por("SR.COL8").diferencia(), dec!(242.75));
    assert_eq!(por("SR.M2").estado, Estado::Quitada);
    assert_eq!(por("P1").estado, Estado::Nueva);
    assert_eq!(c.iguales, 0);
    // La suma de las diferencias de partidas es la diferencia del PEM
    let suma: rust_decimal::Decimal = c.cambios.iter().map(|x| x.diferencia()).sum();
    assert_eq!(suma, c.diferencia());
    // Sin cambios: nada que listar
    assert!(comparar(&r1, &r1).unwrap().cambios.is_empty());
}

#[test]
fn anadir_una_obra_entera_sin_perder_la_abierta() {
    use ppto_core::fragmento::anadir_obra;
    // Obra abierta: el suelo radiante ya valorado (C01 7.005,15 €)
    let mut abierta = suelo_radiante();
    let pem = abierta.pem().unwrap();
    let antes = abierta.clone();
    let capitulos = abierta.concepto(&abierta.raiz).unwrap().descomposicion.len();

    // BC3 del cliente con otros capítulos, sin precios, y uno que choca (C01)
    let mut ciego = Presupuesto::new("Ciego", "CIEGO", "Fontanería y bombas");
    ciego.nuevo_capitulo("CIEGO", "31", "Fontanería").unwrap();
    ciego.nueva_partida("31", "F.01", "m", "Tubería PEX 20").unwrap();
    ciego.nuevo_capitulo("CIEGO", "C01", "Otro C01 del cliente").unwrap();
    ciego.nueva_partida("C01", "B.01", "u", "Grupo de presión").unwrap();

    let inf = anadir_obra(&mut abierta, &ciego).unwrap();
    // Se suman los capítulos: 31 entra tal cual y el C01 del cliente como C01_1
    assert_eq!(inf.pegados, ["31", "C01_1"]);
    assert_eq!(inf.renombrados, [("C01".to_owned(), "C01_1".to_owned())]);
    let raiz = abierta.concepto(&abierta.raiz).unwrap();
    assert_eq!(raiz.descomposicion.len(), capitulos + 2);
    // Lo que ya estaba no cambia: mismo PEM, mismo C01 y mismas mediciones
    assert_eq!(abierta.pem().unwrap(), pem);
    assert_eq!(abierta.concepto("C01").unwrap(), antes.concepto("C01").unwrap());
    for (k, m) in &antes.mediciones {
        assert_eq!(abierta.mediciones.get(k), Some(m));
    }
    assert!(abierta.conceptos.contains_key("F.01"));
    assert!(abierta.conceptos.contains_key("B.01"));
    // La raíz del ciego no entra: los capítulos cuelgan de la raíz abierta
    assert!(!abierta.conceptos.contains_key("CIEGO"));
}

#[test]
fn copiar_y_pegar_entre_obras() {
    use ppto_core::fragmento::{Fragmento, copiar, pegar};
    let a = suelo_radiante();
    // Ctrl+C de SR.M2 en la obra A → texto del portapapeles
    let f = copiar(&a, "C01", &["SR.M2".into()]).unwrap();
    let texto = f.a_texto();
    assert!(texto.starts_with("PPTO-BC3/1"));
    let f = Fragmento::de_texto(&texto).unwrap();
    assert!(Fragmento::de_texto("hola").is_none());

    // Obra B vacía: SR.M2 entra con su descompuesto y su medición → 210 m² × 29,89 = 6.276,90
    let mut b = Presupuesto::new("B", "OBRA", "Obra B");
    b.nuevo_capitulo("OBRA", "X1", "Calefacción").unwrap();
    let inf = pegar(&mut b, &f, "X1").unwrap();
    assert_eq!(inf.pegados, ["SR.M2"]);
    assert_eq!(b.pem().unwrap(), dec!(6276.90));
    assert!(b.mediciones.contains_key(&("X1".into(), "SR.M2".into())));

    // Obra C con su propio oficial a 30,00 €/h: manda el de C.
    // SR.M2: 9,98 + 7,70 + 0,24 + 0,25 h × 30,00 = 7,50 + 5,25 = 30,67; 2 % = 0,61 → 31,28
    let mut c = Presupuesto::new("C", "OBRA", "Obra C");
    c.nuevo_capitulo("OBRA", "X1", "Calefacción").unwrap();
    c.nuevo_recurso("MO.OF1F", "h", "Oficial de C", Naturaleza::ManoObra, dec!(30))
        .unwrap();
    let inf = pegar(&mut c, &f, "X1").unwrap();
    assert_eq!(inf.recursos_de_esta_obra, ["MO.OF1F"]);
    assert_eq!(c.precio("SR.M2").unwrap(), dec!(31.28));

    // Obra D con otra SR.M2 distinta: la pegada entra como SR.M2_1 con su precio de origen
    let mut d = Presupuesto::new("D", "OBRA", "Obra D");
    d.nuevo_capitulo("OBRA", "X1", "Calefacción").unwrap();
    d.nueva_partida("X1", "SR.M2", "m2", "Otra cosa").unwrap();
    let inf = pegar(&mut d, &f, "X1").unwrap();
    assert_eq!(inf.renombrados, [("SR.M2".to_owned(), "SR.M2_1".to_owned())]);
    assert_eq!(d.precio("SR.M2_1").unwrap(), dec!(29.89));

    // Un capítulo entero (C01 de A, 7.005,15 €) en otra obra que ya tiene su C01
    let fc = copiar(&a, &a.raiz.clone(), &["C01".into()]).unwrap();
    let mut e = Presupuesto::new("E", "OBRA", "Obra E");
    e.nuevo_capitulo("OBRA", "C01", "Fontanería").unwrap();
    let inf = pegar(&mut e, &fc, "OBRA").unwrap();
    assert_eq!(inf.pegados, ["C01_1"]);
    assert_eq!(e.pem().unwrap(), dec!(7005.15));

    // En la misma obra y el mismo capítulo no se duplica: error y nada cambia
    let mut misma = a.clone();
    assert!(pegar(&mut misma, &f, "C01").is_err());
    assert_eq!(misma, a);
}

#[test]
fn precio_vinculado_a_una_oferta() {
    let mut p = suelo_radiante();
    let o = ppto_core::OrigenPrecio {
        fabricante: " KOOLAIR ".into(),
        oferta: "2026-118".into(),
        fecha: "2026-05-04".into(),
        validez: Some("2026-08-04".into()),
        referencia: Some("20-AL 425x225".into()),
        neto: Some(dec!(12.50)),
        documento: Some("\"D:\\Obras\\Torre\\ofertas\\koolair.pdf\"".into()),
    };
    // Sin aplicar el neto: el precio no cambia y se avisa de la diferencia
    let antes = p.concepto("MT.TUBO16").unwrap().precio;
    p.fijar_origen("MT.TUBO16", Some(o.clone()), false).unwrap();
    let c = p.concepto("MT.TUBO16").unwrap();
    assert_eq!(c.precio, antes);
    let g = c.origen.as_ref().unwrap();
    assert_eq!(g.fabricante, "KOOLAIR");
    assert_eq!(g.documento.as_deref(), Some("D:\\Obras\\Torre\\ofertas\\koolair.pdf"));
    assert!(g.precio_distinto(c.precio));
    assert!(g.vencida("2026-10-28"));
    assert!(!g.vencida("2026-06-01"));
    assert_eq!(g.etiqueta(), "KOOLAIR · oferta 2026-118 (2026-05-04)");
    // Aplicando el neto: el precio pasa a ser el ofertado
    p.fijar_origen("MT.TUBO16", Some(o), true).unwrap();
    let c = p.concepto("MT.TUBO16").unwrap();
    assert_eq!(c.precio, dec!(12.50));
    assert!(!c.origen.as_ref().unwrap().precio_distinto(c.precio));
    // Una partida descompuesta no se vincula: se vinculan sus recursos
    assert!(p.fijar_origen("SR.M2", Some(Default::default()), false).is_err());
    // Desvincular
    p.fijar_origen("MT.TUBO16", None, false).unwrap();
    assert!(p.concepto("MT.TUBO16").unwrap().origen.is_none());
}

#[test]
fn pedidos_mano_de_obra_y_coste_de_obra() {
    use ppto_core::pedidos::{TipoPedido, coste_obra, mano_obra, pedidos};
    let mut p = suelo_radiante();
    p.fijar_descuento("SCHAKO", dec!(40)).unwrap();
    p.fijar_tarifa("MT.PANEL", "schako", dec!(20)).unwrap();
    p.fijar_origen(
        "MT.TUBO16",
        Some(ppto_core::OrigenPrecio {
            fabricante: "uponor".into(),
            oferta: "OF-9".into(),
            fecha: "2026-10-01".into(),
            referencia: Some("1005".into()),
            ..Default::default()
        }),
        false,
    )
    .unwrap();
    let v = pedidos(&p).unwrap();
    let schako = v.iter().find(|x| x.proveedor == "SCHAKO").unwrap();
    let panel = &schako.lineas[0];
    assert_eq!(
        (panel.pvp, panel.descuento, panel.precio),
        (Some(dec!(20)), Some(dec!(40)), dec!(12))
    );
    assert!(!panel.partidas.is_empty());
    let uponor = v.iter().find(|x| x.proveedor == "UPONOR").unwrap();
    assert_eq!(uponor.lineas[0].referencia.as_deref(), Some("1005"));
    assert_eq!(uponor.lineas[0].oferta.as_deref(), Some("OF-9 (2026-10-01)"));
    // Todo el material y la subcontrata salen en algún pedido
    let e = p.explosion_recursos().unwrap();
    let mat: ppto_core::Decimal = e
        .recursos
        .iter()
        .filter(|r| !matches!(r.naturaleza, Naturaleza::ManoObra | Naturaleza::Porcentaje))
        .map(|r| r.importe)
        .sum();
    assert_eq!(v.iter().map(|x| x.total).sum::<ppto_core::Decimal>(), mat);
    assert!(
        v.iter()
            .all(|x| x.tipo == TipoPedido::Material || x.tipo == TipoPedido::Subcontrata)
    );

    let mo = mano_obra(&p).unwrap();
    assert!(mo.horas > dec!(0));
    // Por capítulos suma lo mismo que en total
    assert_eq!(
        mo.capitulos.iter().map(|c| c.importe).sum::<ppto_core::Decimal>(),
        mo.importe
    );

    let c = coste_obra(&p, dec!(13), dec!(6)).unwrap();
    assert_eq!(c.pem, p.pem().unwrap());
    assert_eq!(c.capitulos.iter().map(|x| x.coste).sum::<ppto_core::Decimal>(), c.pem);
    assert_eq!(c.desglose.total(), e.total);
    // Con GG 13 % + BI 6 % y sin márgenes propios: venta = PEM × 1,19 (± redondeo)
    assert!((c.venta - c.pem * dec!(1.19)).abs() < c.pem * dec!(0.001));
}

#[test]
fn estado_de_valoracion_para_el_arbol() {
    use ppto_core::valoracion::{Estado, estado, estados};
    use ppto_core::{Concepto, LineaDescomposicion as L};
    let mut p = suelo_radiante();
    // El ejemplo está completo
    let e = estados(&p);
    assert_eq!(e[&p.raiz], Estado::Valorada);
    // Partidas nuevas: sin precio, solo mano de obra y solo material
    p.nuevo_capitulo(&p.raiz.clone(), "C9", "Pruebas").unwrap();
    p.nueva_partida("C9", "P.VACIA", "ud", "Sin valorar").unwrap();
    p.insertar(Concepto::basico("MO.X", "h", "Oficial", Naturaleza::ManoObra, dec!(30)))
        .unwrap();
    p.insertar(Concepto::basico(
        "MT.X",
        "ud",
        "Equipo",
        Naturaleza::Material,
        dec!(100),
    ))
    .unwrap();
    p.insertar(Concepto::basico(
        "SUB.X",
        "ud",
        "Subcontrata",
        Naturaleza::Subcontrata,
        dec!(50),
    ))
    .unwrap();
    p.insertar(Concepto::partida(
        "P.MO",
        "ud",
        "Solo MO",
        vec![L::new("MO.X", dec!(2))],
    ))
    .unwrap();
    p.insertar(Concepto::partida(
        "P.MT",
        "ud",
        "Solo material",
        vec![L::new("MT.X", dec!(1))],
    ))
    .unwrap();
    p.insertar(Concepto::partida(
        "P.SUB",
        "ud",
        "Subcontrata",
        vec![L::new("SUB.X", dec!(1))],
    ))
    .unwrap();
    for c in ["P.MO", "P.MT", "P.SUB"] {
        p.anadir_linea("C9", c, dec!(1)).unwrap();
    }
    assert_eq!(estado(&p, "P.VACIA"), Estado::SinPrecio);
    assert_eq!(estado(&p, "P.MO"), Estado::SoloManoObra);
    assert_eq!(estado(&p, "P.MT"), Estado::SoloMaterial);
    assert_eq!(estado(&p, "P.SUB"), Estado::Valorada);
    let e = estados(&p);
    assert_eq!(e["C9"], Estado::SinPrecio);
    assert_eq!(e[&p.raiz], Estado::SinPrecio);
    // Con precio en la vacía, el capítulo queda en naranja
    p.fijar_precio("P.VACIA", dec!(10)).unwrap();
    assert!(estados(&p)["C9"].incompleta());
}

#[test]
fn cambiar_el_tipo_de_un_recurso_y_pegar_la_linea_en_otra_partida() {
    // P1 = 2 h × 30,00 (R1, mano de obra) = 60,00; P2 vacía.
    let mut p = Presupuesto::new("Tipo", "OBRA", "Obra");
    p.nuevo_capitulo("OBRA", "C01", "Ventilación").unwrap();
    p.nueva_partida("C01", "P1", "u", "Recuperador 1").unwrap();
    p.nueva_partida("C01", "P2", "u", "Recuperador 2").unwrap();
    p.nuevo_recurso("R1", "u", "Emboquillado", Naturaleza::ManoObra, dec!(30))
        .unwrap();
    p.anadir_linea("P1", "R1", dec!(2)).unwrap();
    // Era subcontrata, no mano de obra
    p.fijar_naturaleza("R1", Naturaleza::Subcontrata).unwrap();
    assert_eq!(p.conceptos["R1"].naturaleza, Naturaleza::Subcontrata);
    // Una partida de capítulo no pasa a ser recurso, ni un recurso a porcentaje
    assert!(p.fijar_naturaleza("P1", Naturaleza::Material).is_err());
    assert!(p.fijar_naturaleza("R1", Naturaleza::Porcentaje).is_err());
    // Copiar la línea a la otra partida: misma cantidad, 2 × 30,00 = 60,00
    p.copiar_linea("P1", "R1", "P2").unwrap();
    assert_eq!(p.lineas_valoradas("P2").unwrap()[0].importe, dec!(60.00));
}

/// Copiar varias líneas del descompuesto de una partida y pegarlas en otra
/// partida (también de otra obra): las nuevas se añaden; las que ya estaban
/// se dejan o se suman, según se pida.
#[test]
fn copiar_lineas_entre_partidas() {
    use ppto_core::fragmento::{Fragmento, SiYaEsta, copiar, pegar_en_partida};
    let p = suelo_radiante();
    let lineas: Vec<String> = p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .take(3)
        .map(|l| l.hijo.clone())
        .collect();
    let f = copiar(&p, "SR.M2", &lineas).unwrap();
    assert!(f.de_partida);
    let f = Fragmento::de_texto(&f.a_texto()).unwrap();
    // En otra partida de la misma obra
    let mut q = p.clone();
    let antes = q.conceptos["SR.COL8"].descomposicion.len();
    let inf = pegar_en_partida(&mut q, &f, "SR.COL8", SiYaEsta::Dejar).unwrap();
    assert_eq!(inf.pegados.len(), 3);
    assert_eq!(q.conceptos["SR.COL8"].descomposicion.len(), antes + 3);
    // Otra vez: «dejar» no duplica; «sumar» suma la cantidad
    let r1 = q.conceptos["SR.COL8"]
        .descomposicion
        .iter()
        .find(|l| l.hijo == lineas[0])
        .unwrap()
        .rendimiento;
    pegar_en_partida(&mut q, &f, "SR.COL8", SiYaEsta::Dejar).unwrap();
    assert_eq!(q.conceptos["SR.COL8"].descomposicion.len(), antes + 3);
    pegar_en_partida(&mut q, &f, "SR.COL8", SiYaEsta::Sumar).unwrap();
    let r2 = q.conceptos["SR.COL8"]
        .descomposicion
        .iter()
        .find(|l| l.hijo == lineas[0])
        .unwrap()
        .rendimiento;
    assert_eq!(r2, r1 * dec!(2));
    // En un capítulo no: es para partidas
    assert!(pegar_en_partida(&mut q, &f, "C01", SiYaEsta::Dejar).is_err());
}

#[test]
fn kit_como_subpartida() {
    use ppto_core::fragmento::{copiar, pegar_como_subpartida};
    // Kit sintético: las 2 primeras líneas de SR.M2, colgado de SR.COL8 × 2
    let p = suelo_radiante();
    let lineas: Vec<String> = p.conceptos["SR.M2"]
        .descomposicion
        .iter()
        .take(2)
        .map(|l| l.hijo.clone())
        .collect();
    let f = copiar(&p, "SR.M2", &lineas).unwrap();
    let mut q = p.clone();
    let antes = q.precio("SR.COL8").unwrap();
    pegar_como_subpartida(&mut q, &f, "KIT.01", "ud", "Kit de prueba", "SR.COL8", dec!(2)).unwrap();
    assert_eq!(q.conceptos["KIT.01"].descomposicion.len(), 2);
    let kit = q.precio("KIT.01").unwrap();
    assert!(kit > dec!(0));
    assert_eq!(q.precio("SR.COL8").unwrap(), antes + kit * dec!(2));
    // Código repetido: no toca nada
    let r = q.clone();
    assert!(pegar_como_subpartida(&mut q, &f, "KIT.01", "ud", "x", "SR.COL8", dec!(1)).is_err());
    assert_eq!(q, r);
}

#[test]
fn renombrar_y_renumerar_capitulos() {
    let mut p = Presupuesto::new("Nueva", "OBRA", "Obra nueva");
    p.nuevo_capitulo("OBRA", "CAP-B", "Ventilación").unwrap();
    p.nuevo_capitulo("OBRA", "C01", "Fontanería").unwrap();
    p.nuevo_capitulo("CAP-B", "SUB", "Extracción").unwrap();
    p.nueva_partida("SUB", "P1", "ud", "Extractor").unwrap();
    p.nuevo_recurso("MT1", "ud", "Extractor", Naturaleza::Material, dec!(100))
        .unwrap();
    p.anadir_linea("P1", "MT1", dec!(1)).unwrap();
    p.fijar_rendimiento("SUB", "P1", dec!(3)).unwrap();
    let pem = p.pem().unwrap();

    // Renombrar un recurso: cambia en la partida
    p.renombrar("MT1", "MT-EXT").unwrap();
    assert_eq!(p.concepto("P1").unwrap().descomposicion[0].hijo, "MT-EXT");
    assert!(p.renombrar("MT-EXT", "P1").is_err(), "código ya usado");
    assert!(p.renombrar("MT-EXT", "A|B").is_err(), "reservado");

    // Renumerar: CAP-B → C01, C01 → C02 (intercambio), SUB → C01.01
    let plan = p.renumerar_capitulos("C").unwrap();
    assert_eq!(plan.len(), 3);
    let hijos: Vec<_> = p
        .concepto("OBRA")
        .unwrap()
        .descomposicion
        .iter()
        .map(|l| l.hijo.clone())
        .collect();
    assert_eq!(hijos, ["C01", "C02"]);
    assert_eq!(p.concepto("C01").unwrap().resumen, "Ventilación");
    assert_eq!(p.concepto("C02").unwrap().resumen, "Fontanería");
    assert_eq!(p.concepto("C01.01").unwrap().resumen, "Extracción");
    // Medición y PEM intactos
    assert_eq!(p.pem().unwrap(), pem);
    assert!(p.mediciones.keys().all(|(pa, _)| pa != "SUB"));
    p.validar().unwrap();
    // Otra vez: ya está numerado
    assert!(p.renumerar_capitulos("C").unwrap().is_empty());
}

#[test]
fn sustituir_un_recurso_en_todas_las_partidas() {
    let mut p = Presupuesto::new("Nueva", "OBRA", "Obra nueva");
    p.nuevo_capitulo("OBRA", "C01", "PCI").unwrap();
    for pt in ["P1", "P2"] {
        p.nueva_partida("C01", pt, "ud", "Detector").unwrap();
    }
    p.nuevo_recurso("DET-A", "ud", "Detector marca A", Naturaleza::Material, dec!(30))
        .unwrap();
    p.nuevo_recurso("DET-B", "ud", "Detector marca B", Naturaleza::Material, dec!(25))
        .unwrap();
    p.nuevo_recurso("MO", "h", "Oficial", Naturaleza::ManoObra, dec!(20))
        .unwrap();
    p.anadir_linea("P1", "DET-A", dec!(1)).unwrap();
    p.anadir_linea("P2", "DET-A", dec!(2)).unwrap();
    p.anadir_linea("P2", "DET-B", dec!(1)).unwrap();
    assert_eq!(p.sustituir("DET-A", "DET-B").unwrap(), 2);
    assert_eq!(p.precio("P1").unwrap(), dec!(25));
    // En P2 ya estaba DET-B: se suman (2 + 1) × 25
    assert_eq!(p.precio("P2").unwrap(), dec!(75));
    assert!(p.padres("DET-A").is_empty());
    // Tipos distintos: no
    let antes = p.clone();
    assert!(p.sustituir("DET-B", "P1").is_err());
    assert_eq!(p, antes);
    // Material por mano de obra sí (los dos son recursos)
    assert_eq!(p.sustituir("DET-B", "MO").unwrap(), 2);
}

#[test]
fn material_compuesto_como_en_presto_y_cambio_de_naturaleza() {
    let mut p = suelo_radiante();
    let pem = p.valorar().unwrap().pem;
    // Un material al que se le añaden líneas pasa a compuesto con su tipo
    p.nuevo_recurso("MT.CLIP", "ud", "Grapa", Naturaleza::Material, dec!(0.10))
        .unwrap();
    p.anadir_linea("MT.PANEL", "MT.CLIP", dec!(4)).unwrap();
    let c = p.concepto("MT.PANEL").unwrap();
    assert_eq!(c.naturaleza, Naturaleza::Partida);
    assert_eq!(c.clase, Some(Naturaleza::Material));
    assert!(c.tarifa.is_none());
    assert_eq!(p.naturaleza_vista("MT.PANEL"), Some(Naturaleza::Material));
    // Su precio es ya la suma de su descompuesto (4 × 0,10)
    let v = p.valorar().unwrap();
    assert_eq!(v.precios["MT.PANEL"], dec!(0.40));
    assert_ne!(v.pem, pem);
    // Se le cambia el tipo sin perder el descompuesto
    p.fijar_naturaleza("MT.PANEL", Naturaleza::Maquinaria).unwrap();
    assert_eq!(p.concepto("MT.PANEL").unwrap().clase, Some(Naturaleza::Maquinaria));
    assert_eq!(p.concepto("MT.PANEL").unwrap().descomposicion.len(), 1);
    // Y deja de ser recurso
    p.fijar_naturaleza("MT.PANEL", Naturaleza::Partida).unwrap();
    assert_eq!(p.concepto("MT.PANEL").unwrap().clase, None);
    // Recurso → partida de precio directo → recurso otra vez
    p.fijar_naturaleza("MT.TUBO16", Naturaleza::Partida).unwrap();
    let t = p.concepto("MT.TUBO16").unwrap();
    assert_eq!(t.naturaleza, Naturaleza::Partida);
    assert!(t.descomposicion.is_empty());
    p.fijar_naturaleza("MT.TUBO16", Naturaleza::ManoObra).unwrap();
    assert_eq!(p.concepto("MT.TUBO16").unwrap().naturaleza, Naturaleza::ManoObra);
    // Una partida de capítulo no puede ser recurso; un capítulo no cambia
    assert!(p.fijar_naturaleza("SR.M2", Naturaleza::Material).is_err());
    assert!(p.fijar_naturaleza("C01", Naturaleza::Partida).is_err());
    p.validar().unwrap();
}
