// SPDX-License-Identifier: GPL-3.0-or-later
//! # ppto-core
//!
//! Motor económico del gestor de presupuestos: modelo de conceptos alineado
//! con FIEBDC-3 (BC3), precios descompuestos jerárquicos, mediciones,
//! redondeo comercial, explosión de recursos, costes/venta y escenarios de
//! sustitución de mano de obra propia por subcontratación.
//!
//! Reglas de diseño (ver `docs/reglas-calculo.md`):
//! - Toda la aritmética económica usa [`rust_decimal::Decimal`]; los `f64`
//!   están prohibidos por lint (`clippy::float_arithmetic`).
//! - Redondeo comercial: mitad alejándose de cero (0,125 → 0,13).
//! - Criterio «lo que se ve es lo que se multiplica»: cada importe se calcula
//!   con los operandos ya redondeados a sus decimales de presentación, como
//!   hacen Presto y la mayoría de programas españoles.
//! - El presupuesto es inmutable para los cálculos de escenarios: un escenario
//!   nunca modifica el presupuesto de origen.

pub mod caracteristicas;
pub mod codigos;
pub mod comparar;
pub mod compras;
pub mod concepto;
pub mod coste_real;
pub mod decimales;
pub mod descuentos;
pub mod dificultad;
pub mod edicion;
pub mod ejemplos;
pub mod emparejar;
pub mod error;
pub mod especialidad;
pub mod explosion;
pub mod ficha;
pub mod formato;
pub mod fragmento;
pub mod fusion;
pub mod medicion;
pub mod pedido_cliente;
pub mod pedidos;
pub mod peticion;
pub mod plantillas;
pub mod presupuesto;
pub mod propuesta;
pub mod ratio;
pub mod seguimiento;
pub mod subcontrata;
pub mod tarifa_nueva;
pub mod valoracion;
pub mod venta;

pub use concepto::{Concepto, LineaDescomposicion, Naturaleza, OrigenPrecio, PrecioTarifa};
pub use decimales::{Decimales, redondear};
pub use error::ErrorMotor;
pub use medicion::{LineaMedicion, Medicion, TipoLinea};
pub use presupuesto::Presupuesto;
pub use presupuesto::Valoracion;
pub use rust_decimal::Decimal;
