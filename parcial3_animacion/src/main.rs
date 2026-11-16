//! # Parcial 3 — Animación de superficies de revolución y sus diagramas de fase
//!
//! Para cada problema del examen se genera:
//!   * `salida/problemaN.gif`: animación. A la izquierda, la superficie en 3D
//!     girando, con un plano de corte que la recorre. A la derecha, el diagrama
//!     de fase (las curvas de nivel) que va dejando.
//!   * `salida/problemaN_X.png`: imagen fija del final de cada inciso.
//!
//! ## Idea clave: un solo método para todas las superficies
//! Cada superficie se escribe como  F(x, y, z) = 0.
//! Cortar con el plano  y = c  (o x = c, o z = c) da una función de DOS variables
//!     g(u, v) = F(..., c, ...)
//! y la curva de nivel es donde  g(u, v) = 0.  Esa curva se encuentra con el
//! algoritmo de *marching squares*: se pone una rejilla y, en cada cuadrito donde
//! g cambia de signo, se dibuja el pedacito de curva que lo cruza.
//!
//! ## Uso
//!   cargo run --release            → genera los 5 problemas
//!   cargo run --release -- 3 5     → solo los problemas 3 y 5

use plotters::coord::Shift;
use plotters::prelude::*;
use std::error::Error;
use std::f64::consts::{PI, TAU};

type Res<T = ()> = Result<T, Box<dyn Error>>;
/// Punto en el espacio [x, y, z]
type P3 = [f64; 3];
/// Punto en el plano de corte (u, v)
type P2 = (f64, f64);

// ------------------------------------------------------------------
//  Ajustes de la animación (puedes cambiarlos)
// ------------------------------------------------------------------
const ANCHO: u32 = 1120;
const ALTO: u32 = 630;
const CUADROS_BARRIDO: usize = 70; // cuadros mientras el plano se mueve
const CUADROS_PAUSA: usize = 12; // cuadros quietos al final de cada inciso
const DELAY_MS: u32 = 50; // milisegundos por cuadro
const CURVAS_FANTASMA: usize = 13; // curvas que se quedan "pintadas"
const REJILLA: usize = 220; // resolución del marching squares
const CARPETA: &str = "salida";

// ------------------------------------------------------------------
//  Tema oscuro
// ------------------------------------------------------------------
const BG: RGBColor = RGBColor(10, 10, 18);
const PANEL: RGBColor = RGBColor(16, 16, 28);
const GRID: RGBColor = RGBColor(38, 38, 58);
const TEXT: RGBColor = RGBColor(225, 225, 240);
const DIM: RGBColor = RGBColor(140, 140, 170);
const MALLA: RGBColor = RGBColor(95, 115, 185);
const ORO: RGBColor = RGBColor(255, 200, 70);

const NOMBRE_EJE: [&str; 3] = ["x", "y", "z"];

/// Gradiente tipo "plasma": violeta → magenta → naranja.  t ∈ [0, 1]
fn gradiente(t: f64) -> HSLColor {
    let h = (0.78 + 0.34 * t.clamp(0.0, 1.0)) % 1.0;
    HSLColor(h, 0.95, 0.58)
}

/// n valores igualmente espaciados de a hasta b (incluidos)
fn linspace(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| a + (b - a) * i as f64 / (n - 1) as f64)
}

/// Suaviza el movimiento: arranca y frena despacio
fn suave(p: f64) -> f64 {
    p * p * (3.0 - 2.0 * p)
}

// ------------------------------------------------------------------
//  Descripción de cada problema
// ------------------------------------------------------------------

/// Lo que se muestra debajo del diagrama de fase para un valor de c
struct Info {
    ecuacion: String,
    tipo: String,
    nota: String,
    /// Si la curva degenera en un solo punto, aquí va (u, v)
    punto: Option<P2>,
}

fn info(ecuacion: String, tipo: String, nota: &str) -> Info {
    Info {
        ecuacion,
        tipo,
        nota: nota.to_string(),
        punto: None,
    }
}

/// Un inciso: una familia de cortes con planos  eje = c
struct Seccion {
    inciso: &'static str,
    eje: usize, // eje que se fija (0 = x, 1 = y, 2 = z)
    u: usize,   // eje horizontal del diagrama de fase
    v: usize,   // eje vertical del diagrama de fase
    c_min: f64,
    c_max: f64,
    info: fn(f64) -> Info,
}

struct Problema {
    num: u32,
    nombre: &'static str,
    curva: &'static str,
    superficie: &'static str,
    /// Qué eje matemático se dibuja hacia arriba en 3D (el eje de rotación)
    vertical: usize,
    rangos: [(f64, f64); 3],
    /// La superficie como F(x, y, z) = 0
    f: fn(P3) -> f64,
    malla: fn() -> Vec<Vec<P3>>,
    generatriz: fn() -> Vec<Vec<P3>>,
    secciones: Vec<Seccion>,
}

/// Punto de una superficie de revolución: radio r, altura h, ángulo th
fn rev(eje: usize, r: f64, h: f64, th: f64) -> P3 {
    if eje == 1 {
        [r * th.cos(), h, r * th.sin()]
    } else {
        [r * th.cos(), r * th.sin(), h]
    }
}

/// Malla de una superficie de revolución dada por su perfil  t ↦ (radio, altura)
fn malla_revolucion(
    eje: usize,
    t_min: f64,
    t_max: f64,
    meridianos: usize,
    paralelos: usize,
    perfil: impl Fn(f64) -> (f64, f64),
) -> Vec<Vec<P3>> {
    let mut lineas = Vec::new();
    for k in 0..meridianos {
        let th = TAU * k as f64 / meridianos as f64;
        lineas.push(
            linspace(t_min, t_max, 90)
                .map(|t| {
                    let (r, h) = perfil(t);
                    rev(eje, r, h, th)
                })
                .collect(),
        );
    }
    for t in linspace(t_min, t_max, paralelos) {
        let (r, h) = perfil(t);
        if r > 1e-6 {
            lineas.push(
                linspace(0.0, TAU, 73)
                    .map(|th| rev(eje, r, h, th))
                    .collect(),
            );
        }
    }
    lineas
}

// ============================ PROBLEMA 1 ============================
//  Parábola y² = 4x girando alrededor del eje Y.
//  Un punto de la parábola está a distancia x = y²/4 del eje Y, así que
//      √(x² + z²) = y²/4   ⟹   (y²)² = 16 (x² + z²)
fn p1_f(p: P3) -> f64 {
    let [x, y, z] = p;
    y.powi(4) - 16.0 * (x * x + z * z)
}
fn p1_malla() -> Vec<Vec<P3>> {
    malla_revolucion(1, -4.2, 4.2, 18, 15, |y| (y * y / 4.0, y))
}
fn p1_gen() -> Vec<Vec<P3>> {
    vec![linspace(-4.2, 4.2, 120)
        .map(|y| [y * y / 4.0, y, 0.0])
        .collect()]
}
fn p1_y(c: f64) -> Info {
    let r = c * c / 4.0;
    if c.abs() < 0.08 {
        Info {
            punto: Some((0.0, 0.0)),
            ..info(
                "x² + z² = 0".into(),
                "Degenerada: un punto (el origen)".into(),
                "Ahí las dos mitades de la superficie se tocan.",
            )
        }
    } else {
        info(
            format!("x² + z² = {:.2}", r * r),
            format!("Circunferencia de radio r = c²/4 = {:.2}", r),
            "c y −c dan el mismo círculo: simetría respecto al plano y = 0.",
        )
    }
}
fn p1_z(c: f64) -> Info {
    if c.abs() < 0.05 {
        info(
            "(y²)² = 16x²   ⟺   y² = ±4x".into(),
            "Las dos parábolas y² = 4x, y² = −4x (con un pico)".into(),
            "Es la generatriz y su reflejo: el plano z = 0 contiene al eje Y.",
        )
    } else {
        let v = 2.0 * c.abs().sqrt();
        info(
            format!("(y²)² = 16(x² + {:.2})", c * c),
            format!("Curva de 4º grado, dos ramas; vértices en y = ±{:.2}", v),
            "Se separa del origen al crecer |c|; c y −c dan la misma curva.",
        )
    }
}

// ============================ PROBLEMA 2 ============================
//  Recta 5(z − 1) = 3y (en el plano YZ) girando alrededor del eje Y.
//  Su distancia al eje Y es |z| = |1 + 3y/5|, así que
//      x² + z² = (1 + 3y/5)²   ⟹   25(x² + z²) = (5 + 3y)²
//  Vértice del cono:  y = −5/3.
fn p2_f(p: P3) -> f64 {
    let [x, y, z] = p;
    25.0 * (x * x + z * z) - (5.0 + 3.0 * y).powi(2)
}
fn p2_malla() -> Vec<Vec<P3>> {
    malla_revolucion(1, -5.0, 3.0, 18, 17, |y| ((1.0 + 0.6 * y).abs(), y))
}
fn p2_gen() -> Vec<Vec<P3>> {
    vec![linspace(-5.0, 3.0, 2)
        .map(|y| [0.0, y, 1.0 + 0.6 * y])
        .collect()]
}
fn p2_y(c: f64) -> Info {
    let r = (1.0 + 0.6 * c).abs();
    if (c + 5.0 / 3.0).abs() < 0.07 {
        Info {
            punto: Some((0.0, 0.0)),
            ..info(
                "x² + z² = 0".into(),
                "Degenerada: un punto (vértice, y = −5/3)".into(),
                "Aquí se juntan las dos hojas del cono.",
            )
        }
    } else {
        let hoja = if c > -5.0 / 3.0 {
            "hoja superior"
        } else {
            "hoja inferior"
        };
        info(
            format!("x² + z² = {:.2}", r * r),
            format!("Circunferencia de radio r = |1 + 3c/5| = {:.2}", r),
            &format!(
                "({}) El radio crece en línea recta al alejarse del vértice.",
                hoja
            ),
        )
    }
}
fn p2_z(c: f64) -> Info {
    if c.abs() < 0.05 {
        info(
            "(5 + 3y)² − 25x² = 0".into(),
            "Degenerada: dos rectas que se cruzan en (0, −5/3)".into(),
            "z = 0 pasa por el vértice: corta al cono en 2 generatrices.",
        )
    } else {
        info(
            format!("(5 + 3y)² − 25x² = {:.2}", 25.0 * c * c),
            "Hipérbola de eje focal vertical, centro (0, −5/3)".into(),
            "Al crecer |c| sus vértices se alejan; c y −c dan la misma curva.",
        )
    }
}

// ============================ PROBLEMA 3 ============================
//  Elipse x²/4 + (y − 2)²/16 = 1 girando alrededor del eje Y:
//      (x² + z²)/4 + (y − 2)²/16 = 1
fn p3_f(p: P3) -> f64 {
    let [x, y, z] = p;
    (x * x + z * z) / 4.0 + (y - 2.0).powi(2) / 16.0 - 1.0
}
fn p3_malla() -> Vec<Vec<P3>> {
    malla_revolucion(1, -PI / 2.0, PI / 2.0, 18, 13, |t| {
        (2.0 * t.cos(), 2.0 + 4.0 * t.sin())
    })
}
fn p3_gen() -> Vec<Vec<P3>> {
    vec![linspace(0.0, TAU, 121)
        .map(|t| [2.0 * t.cos(), 2.0 + 4.0 * t.sin(), 0.0])
        .collect()]
}
fn p3_y(c: f64) -> Info {
    let r2 = 4.0 * (1.0 - (c - 2.0).powi(2) / 16.0);
    if r2 < 0.06 {
        Info {
            punto: Some((0.0, 0.0)),
            ..info(
                format!("x² + z² = {:.2}", r2.max(0.0)),
                format!("Degenerada: un punto (polo, y = {:.0})", c),
                "Los polos del elipsoide están en y = −2 y y = 6.",
            )
        }
    } else {
        info(
            format!("x² + z² = {:.2}", r2),
            format!("Circunferencia de radio {:.2}", r2.sqrt()),
            "Radio máximo 2 en el ecuador y = 2; simetría respecto a y = 2.",
        )
    }
}
fn p3_z(c: f64) -> Info {
    let k = 1.0 - c * c / 4.0;
    if k < 0.02 {
        Info {
            punto: Some((0.0, 2.0)),
            ..info(
                "x²/4 + (y − 2)²/16 = 0".into(),
                "Degenerada: un punto (0, 2)".into(),
                "El plano toca al elipsoide en z = ±2.",
            )
        }
    } else {
        info(
            format!("x²/4 + (y − 2)²/16 = {:.2}", k),
            format!(
                "Elipse, centro (0, 2), semiejes {:.2} (x) y {:.2} (y)",
                2.0 * k.sqrt(),
                4.0 * k.sqrt()
            ),
            "Misma forma (excentricidad √3/2), solo cambian de tamaño.",
        )
    }
}

// ============================ PROBLEMA 4 ============================
//  Hipérbola (z − 1)²/4 − x²/9 = 1 girando alrededor del eje Z:
//      (z − 1)²/4 − (x² + y²)/9 = 1      (hiperboloide de DOS hojas)
fn p4_f(p: P3) -> f64 {
    let [x, y, z] = p;
    (z - 1.0).powi(2) / 4.0 - (x * x + y * y) / 9.0 - 1.0
}
fn p4_malla() -> Vec<Vec<P3>> {
    let mut m = malla_revolucion(2, 0.0, 1.45, 18, 9, |t| {
        (3.0 * t.sinh(), 1.0 + 2.0 * t.cosh())
    });
    m.extend(malla_revolucion(2, 0.0, 1.45, 18, 9, |t| {
        (3.0 * t.sinh(), 1.0 - 2.0 * t.cosh())
    }));
    m
}
fn p4_gen() -> Vec<Vec<P3>> {
    [1.0, -1.0]
        .iter()
        .map(|s| {
            linspace(-1.45, 1.45, 100)
                .map(|t| [3.0 * t.sinh(), 0.0, 1.0 + s * 2.0 * t.cosh()])
                .collect()
        })
        .collect()
}
fn p4_x(c: f64) -> Info {
    info(
        format!("(z − 1)²/4 − y²/9 = {:.2}", 1.0 + c * c / 9.0),
        format!(
            "Hipérbola de eje focal vertical; vértices z = 1 ± {:.2}",
            2.0 * (1.0 + c * c / 9.0).sqrt()
        ),
        "Simétrica respecto a y = 0 y a z = 1; x = ±c dan la misma.",
    )
}
fn p4_z(c: f64) -> Info {
    let k = 9.0 * ((c - 1.0).powi(2) / 4.0 - 1.0);
    if k < -0.25 {
        info(
            format!("x² + y² = {:.2}  < 0", k),
            "Vacío: el plano pasa entre las dos hojas".into(),
            "No hay superficie para −1 < z < 3.",
        )
    } else if k < 0.25 {
        Info {
            punto: Some((0.0, 0.0)),
            ..info(
                "x² + y² = 0".into(),
                format!("Degenerada: un punto (vértice, z = {:.0})", c),
                "Los vértices de las hojas están en z = −1 y z = 3.",
            )
        }
    } else {
        info(
            format!("x² + y² = {:.2}", k),
            format!("Circunferencia de radio {:.2}", k.sqrt()),
            "Simetría respecto a z = 1: z = c y z = 2 − c dan el mismo.",
        )
    }
}

// ============================ PROBLEMA 5 ============================
//  Silla de montar  x²/4 − y − z²/16 = 0   ⟺   y = x²/4 − z²/16
fn p5_f(p: P3) -> f64 {
    let [x, y, z] = p;
    x * x / 4.0 - y - z * z / 16.0
}
fn p5_malla() -> Vec<Vec<P3>> {
    let mut m = Vec::new();
    for x in linspace(-4.0, 4.0, 17) {
        m.push(
            linspace(-8.0, 8.0, 80)
                .map(|z| [x, x * x / 4.0 - z * z / 16.0, z])
                .collect(),
        );
    }
    for z in linspace(-8.0, 8.0, 17) {
        m.push(
            linspace(-4.0, 4.0, 80)
                .map(|x| [x, x * x / 4.0 - z * z / 16.0, z])
                .collect(),
        );
    }
    m
}
fn p5_gen() -> Vec<Vec<P3>> {
    Vec::new()
}
fn p5_y(c: f64) -> Info {
    if c > 0.04 {
        info(
            format!("x²/4 − z²/16 = {:.2}", c),
            format!(
                "Hipérbola que abre en dirección X; vértices x = ±{:.2}",
                2.0 * c.sqrt()
            ),
            "Asíntotas z = ±2x (las mismas para todo c).",
        )
    } else if c < -0.04 {
        info(
            format!("x²/4 − z²/16 = {:.2}", c),
            format!(
                "¡Se INVIRTIÓ! Abre en dirección Z; vértices z = ±{:.2}",
                4.0 * (-c).sqrt()
            ),
            "Al pasar c por 0 el eje focal cambia de X a Z.",
        )
    } else {
        info(
            "x²/4 − z²/16 = 0".into(),
            "Degenerada: dos rectas z = ±2x".into(),
            "Punto silla (0, 0, 0): la hipérbola se aplasta en sus asíntotas.",
        )
    }
}
fn p5_x(c: f64) -> Info {
    info(
        format!("y = {:.2} − z²/16", c * c / 4.0),
        format!(
            "Parábola que abre hacia abajo, vértice (z, y) = (0, {:.2})",
            c * c / 4.0
        ),
        "Todas son iguales, solo suben; x = c y x = −c dan la misma.",
    )
}
fn p5_z(c: f64) -> Info {
    info(
        format!("y = x²/4 − {:.2}", c * c / 16.0),
        format!(
            "Parábola que abre hacia arriba, vértice (x, y) = (0, {:.2})",
            -c * c / 16.0
        ),
        "Todas son iguales, solo bajan; z = c y z = −c dan la misma.",
    )
}

fn problemas() -> Vec<Problema> {
    vec![
        Problema {
            num: 1,
            nombre: "Superficie de revolución de una parábola",
            curva: "y² = 4x   (gira alrededor del eje Y)",
            superficie: "(y²)² = 16(x² + z²)",
            vertical: 1,
            rangos: [(-4.5, 4.5), (-4.5, 4.5), (-4.5, 4.5)],
            f: p1_f,
            malla: p1_malla,
            generatriz: p1_gen,
            secciones: vec![
                Seccion {
                    inciso: "b",
                    eje: 1,
                    u: 0,
                    v: 2,
                    c_min: -4.0,
                    c_max: 4.0,
                    info: p1_y,
                },
                Seccion {
                    inciso: "c",
                    eje: 2,
                    u: 0,
                    v: 1,
                    c_min: -4.0,
                    c_max: 4.0,
                    info: p1_z,
                },
            ],
        },
        Problema {
            num: 2,
            nombre: "Cono",
            curva: "5(z − 1) = 3y   (gira alrededor del eje Y)",
            superficie: "25(x² + z²) = (5 + 3y)²",
            vertical: 1,
            rangos: [(-3.2, 3.2), (-5.0, 3.0), (-3.2, 3.2)],
            f: p2_f,
            malla: p2_malla,
            generatriz: p2_gen,
            secciones: vec![
                Seccion {
                    inciso: "b",
                    eje: 1,
                    u: 0,
                    v: 2,
                    c_min: -5.0,
                    c_max: 3.0,
                    info: p2_y,
                },
                Seccion {
                    inciso: "c",
                    eje: 2,
                    u: 0,
                    v: 1,
                    c_min: -3.0,
                    c_max: 3.0,
                    info: p2_z,
                },
            ],
        },
        Problema {
            num: 3,
            nombre: "Elipsoide de revolución",
            curva: "x²/4 + (y − 2)²/16 = 1   (gira alrededor del eje Y)",
            superficie: "(x² + z²)/4 + (y − 2)²/16 = 1",
            vertical: 1,
            rangos: [(-2.6, 2.6), (-2.4, 6.4), (-2.6, 2.6)],
            f: p3_f,
            malla: p3_malla,
            generatriz: p3_gen,
            secciones: vec![
                Seccion {
                    inciso: "b",
                    eje: 1,
                    u: 0,
                    v: 2,
                    c_min: -2.0,
                    c_max: 6.0,
                    info: p3_y,
                },
                Seccion {
                    inciso: "c",
                    eje: 2,
                    u: 0,
                    v: 1,
                    c_min: -2.0,
                    c_max: 2.0,
                    info: p3_z,
                },
            ],
        },
        Problema {
            num: 4,
            nombre: "Hiperboloide de dos hojas",
            curva: "(z − 1)²/4 − x²/9 = 1   (gira alrededor del eje Z)",
            superficie: "(z − 1)²/4 − (x² + y²)/9 = 1",
            vertical: 2,
            rangos: [(-6.0, 6.0), (-6.0, 6.0), (-3.6, 5.6)],
            f: p4_f,
            malla: p4_malla,
            generatriz: p4_gen,
            secciones: vec![
                Seccion {
                    inciso: "b",
                    eje: 0,
                    u: 1,
                    v: 2,
                    c_min: -5.5,
                    c_max: 5.5,
                    info: p4_x,
                },
                Seccion {
                    inciso: "c",
                    eje: 2,
                    u: 0,
                    v: 1,
                    c_min: -3.4,
                    c_max: 5.4,
                    info: p4_z,
                },
            ],
        },
        Problema {
            num: 5,
            nombre: "Silla de montar (paraboloide hiperbólico)",
            curva: "",
            superficie: "x²/4 − y − z²/16 = 0",
            vertical: 1,
            rangos: [(-4.0, 4.0), (-4.0, 4.0), (-8.0, 8.0)],
            f: p5_f,
            malla: p5_malla,
            generatriz: p5_gen,
            secciones: vec![
                Seccion {
                    inciso: "a-b",
                    eje: 1,
                    u: 0,
                    v: 2,
                    c_min: -3.0,
                    c_max: 3.0,
                    info: p5_y,
                },
                Seccion {
                    inciso: "c-d",
                    eje: 0,
                    u: 2,
                    v: 1,
                    c_min: -4.0,
                    c_max: 4.0,
                    info: p5_x,
                },
                Seccion {
                    inciso: "e-f",
                    eje: 2,
                    u: 0,
                    v: 1,
                    c_min: -8.0,
                    c_max: 8.0,
                    info: p5_z,
                },
            ],
        },
    ]
}

// ------------------------------------------------------------------
//  Marching squares: curva  g(u, v) = 0  dentro de un rectángulo
// ------------------------------------------------------------------

/// Una curva de nivel: varias líneas continuas (p. ej. las dos ramas de una hipérbola)
type Curva = Vec<Vec<P2>>;

/// Identifica una arista de la rejilla: (horizontal?, i, j)
type Arista = (bool, usize, usize);

fn curva_de_nivel(g: impl Fn(f64, f64) -> f64, ur: (f64, f64), vr: (f64, f64), n: usize) -> Curva {
    use std::collections::HashMap;
    let du = (ur.1 - ur.0) / n as f64;
    let dv = (vr.1 - vr.0) / n as f64;
    let nodo = |i: usize, j: usize| (ur.0 + i as f64 * du, vr.0 + j as f64 * dv);
    // Valores de g en los nodos de la rejilla
    let val: Vec<Vec<f64>> = (0..=n)
        .map(|j| {
            (0..=n)
                .map(|i| {
                    let (u, v) = nodo(i, j);
                    g(u, v)
                })
                .collect()
        })
        .collect();

    // Punto donde g = 0 sobre una arista (interpolación lineal)
    let punto = |a: Arista| -> P2 {
        let (h, i, j) = a;
        let (i2, j2) = if h { (i + 1, j) } else { (i, j + 1) };
        let (g1, g2) = (val[j][i], val[j2][i2]);
        let t = g1 / (g1 - g2);
        let (p, q) = (nodo(i, j), nodo(i2, j2));
        (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1))
    };

    // 1) Pedacitos de curva, cada uno une dos aristas de un mismo cuadrito
    let mut vecinos: HashMap<Arista, Vec<Arista>> = HashMap::new();
    let mut unir = |a: Arista, b: Arista| {
        vecinos.entry(a).or_default().push(b);
        vecinos.entry(b).or_default().push(a);
    };
    for j in 0..n {
        for i in 0..n {
            // Esquinas: abajo-izq, abajo-der, arriba-der, arriba-izq
            let g4 = [val[j][i], val[j][i + 1], val[j + 1][i + 1], val[j + 1][i]];
            if !g4.iter().all(|x| x.is_finite()) {
                continue;
            }
            // Aristas: abajo, derecha, arriba, izquierda
            let aristas = [
                (true, i, j),
                (false, i + 1, j),
                (true, i, j + 1),
                (false, i, j),
            ];
            let corta: Vec<Arista> = (0..4)
                .filter(|&e| (g4[e] >= 0.0) != (g4[(e + 1) % 4] >= 0.0))
                .map(|e| aristas[e])
                .collect();
            if corta.len() == 2 {
                unir(corta[0], corta[1]);
            } else if corta.len() == 4 {
                // Caso ambiguo (punto silla): se decide con el valor del centro
                let (u, v) = nodo(i, j);
                let centro = g(u + du / 2.0, v + dv / 2.0);
                if (centro >= 0.0) == (g4[0] >= 0.0) {
                    unir(corta[0], corta[1]);
                    unir(corta[2], corta[3]);
                } else {
                    unir(corta[3], corta[0]);
                    unir(corta[1], corta[2]);
                }
            }
        }
    }

    // 2) Encadenar los pedacitos en líneas continuas
    let mut usadas: HashMap<Arista, bool> = HashMap::new();
    let mut curva = Curva::new();
    // Primero las que tienen extremos (curvas abiertas), luego las cerradas
    let mut inicios: Vec<Arista> = vecinos
        .iter()
        .filter(|(_, v)| v.len() == 1)
        .map(|(a, _)| *a)
        .collect();
    inicios.extend(vecinos.keys().copied());
    for inicio in inicios {
        if usadas.contains_key(&inicio) {
            continue;
        }
        let mut linea = vec![punto(inicio)];
        usadas.insert(inicio, true);
        let mut actual = inicio;
        while let Some(sig) = vecinos[&actual]
            .iter()
            .find(|a| !usadas.contains_key(a))
            .copied()
        {
            linea.push(punto(sig));
            usadas.insert(sig, true);
            actual = sig;
        }
        // Si la curva es cerrada, se cierra el último tramo
        if vecinos[&actual].contains(&inicio) && linea.len() > 2 {
            linea.push(linea[0]);
        }
        curva.push(linea);
    }
    curva
}

/// Pone el valor c en el eje fijo y (u, v) en los otros dos
fn levantar(sec: &Seccion, c: f64, q: P2) -> P3 {
    let mut p = [0.0; 3];
    p[sec.eje] = c;
    p[sec.u] = q.0;
    p[sec.v] = q.1;
    p
}

fn corte(prob: &Problema, sec: &Seccion, c: f64) -> Curva {
    let f = prob.f;
    curva_de_nivel(
        |u, v| f(levantar(sec, c, (u, v))),
        prob.rangos[sec.u],
        prob.rangos[sec.v],
        REJILLA,
    )
}

/// Agranda un rango para que el diagrama no se vea deformado (círculos redondos)
fn ajustar_aspecto(ur: (f64, f64), vr: (f64, f64), aspecto: f64) -> ((f64, f64), (f64, f64)) {
    let (su, sv) = (ur.1 - ur.0, vr.1 - vr.0);
    if su / sv < aspecto {
        let m = (ur.0 + ur.1) / 2.0;
        let h = sv * aspecto / 2.0;
        ((m - h, m + h), vr)
    } else {
        let m = (vr.0 + vr.1) / 2.0;
        let h = su / aspecto / 2.0;
        (ur, (m - h, m + h))
    }
}

// ------------------------------------------------------------------
//  Dibujo de un cuadro
// ------------------------------------------------------------------

/// Todo lo que no cambia de un cuadro a otro
struct Cache {
    malla: Vec<Vec<P3>>,
    generatriz: Vec<Vec<P3>>,
    fantasmas: Vec<(f64, Curva)>,
}

struct Estado {
    c: f64,
    yaw: f64,
}

fn dibujar_cuadro<DB: DrawingBackend>(
    root: &DrawingArea<DB, Shift>,
    prob: &Problema,
    sec: &Seccion,
    cache: &Cache,
    est: &Estado,
) -> Res
where
    DB::ErrorType: 'static,
{
    let c = est.c;
    let t = (c - sec.c_min) / (sec.c_max - sec.c_min);
    let color = gradiente(t);
    let actual = corte(prob, sec, c);
    let inf = (sec.info)(c);
    let fantasmas: Vec<&(f64, Curva)> = cache
        .fantasmas
        .iter()
        .filter(|(cf, _)| *cf <= c + 1e-9)
        .collect();
    let tono = |cf: f64| gradiente((cf - sec.c_min) / (sec.c_max - sec.c_min));

    root.fill(&BG)?;
    let (cabecera, cuerpo) = root.split_vertically(78);
    let (izq, der) = cuerpo.split_horizontally(ANCHO / 2);
    let alto_cuerpo = cuerpo.dim_in_pixel().1;
    let (plano, texto) = der.split_vertically(alto_cuerpo - 145);

    // ---------- Cabecera ----------
    cabecera.draw(&Text::new(
        format!("Problema {} · {}", prob.num, prob.nombre),
        (24, 12),
        ("sans-serif", 30)
            .into_font()
            .style(FontStyle::Bold)
            .color(&TEXT),
    ))?;
    let sub = if prob.curva.is_empty() {
        format!("Superficie:  {}", prob.superficie)
    } else {
        format!(
            "Curva:  {}        Superficie:  {}",
            prob.curva, prob.superficie
        )
    };
    cabecera.draw(&Text::new(
        sub,
        (24, 50),
        ("sans-serif", 19).into_font().color(&DIM),
    ))?;

    // ---------- Panel 3D ----------
    // En plotters el eje "y" del dibujo es el vertical; ponemos ahí el eje de rotación
    let otro = 3 - prob.vertical; // el eje horizontal que no es x (0)
    let a3 = |p: &P3| (p[0], p[prob.vertical], p[otro]);
    let r = prob.rangos;

    let mut ch3 = ChartBuilder::on(&izq).margin(18).build_cartesian_3d(
        r[0].0..r[0].1,
        r[prob.vertical].0..r[prob.vertical].1,
        r[otro].0..r[otro].1,
    )?;
    ch3.with_projection(|mut pb| {
        pb.yaw = est.yaw;
        pb.pitch = 0.32;
        pb.scale = 0.82;
        pb.into_matrix()
    });
    ch3.configure_axes()
        .light_grid_style(GRID.mix(0.5))
        .bold_grid_style(GRID)
        .axis_panel_style(PANEL)
        .max_light_lines(1)
        .label_style(("sans-serif", 12).into_font().color(&DIM))
        .x_labels(5)
        .y_labels(5)
        .z_labels(5)
        .draw()?;

    // Ejes x, y, z que pasan por el origen, con su nombre
    for e in 0..3 {
        let (mut a, mut b) = ([0.0; 3], [0.0; 3]);
        a[e] = r[e].0;
        b[e] = r[e].1;
        ch3.draw_series(std::iter::once(PathElement::new(
            vec![a3(&a), a3(&b)],
            DIM.mix(0.5).stroke_width(1),
        )))?;
        ch3.draw_series(std::iter::once(Text::new(
            NOMBRE_EJE[e],
            a3(&b),
            ("sans-serif", 22)
                .into_font()
                .style(FontStyle::Bold)
                .color(&TEXT),
        )))?;
    }

    // Malla de la superficie
    ch3.draw_series(cache.malla.iter().map(|l| {
        PathElement::new(
            l.iter().map(&a3).collect::<Vec<_>>(),
            MALLA.mix(0.33).stroke_width(1),
        )
    }))?;
    // Curva original (generatriz) en dorado
    ch3.draw_series(cache.generatriz.iter().map(|l| {
        PathElement::new(
            l.iter().map(&a3).collect::<Vec<_>>(),
            ORO.mix(0.9).stroke_width(3),
        )
    }))?;

    // Plano de corte translúcido
    let (ru, rv) = (r[sec.u], r[sec.v]);
    let esquinas: Vec<_> = [(ru.0, rv.0), (ru.1, rv.0), (ru.1, rv.1), (ru.0, rv.1)]
        .iter()
        .map(|q| a3(&levantar(sec, c, *q)))
        .collect();
    ch3.draw_series(std::iter::once(Polygon::new(
        esquinas.clone(),
        color.mix(0.16).filled(),
    )))?;
    let mut borde = esquinas.clone();
    borde.push(esquinas[0]);
    ch3.draw_series(std::iter::once(PathElement::new(
        borde,
        color.mix(0.7).stroke_width(2),
    )))?;

    // Curvas ya recorridas, pintadas sobre la superficie
    let en_3d = |cf: f64, l: &Vec<P2>| -> Vec<(f64, f64, f64)> {
        l.iter().map(|q| a3(&levantar(sec, cf, *q))).collect()
    };
    for (cf, curva) in &fantasmas {
        let col = tono(*cf).mix(0.85).stroke_width(2);
        ch3.draw_series(curva.iter().map(|l| PathElement::new(en_3d(*cf, l), col)))?;
    }
    // Curva actual con efecto neón (capa ancha translúcida + capa delgada blanca)
    for (ancho, estilo) in [
        (9, color.mix(0.25)),
        (5, color.mix(0.7)),
        (2, WHITE.mix(0.95)),
    ] {
        let s = estilo.stroke_width(ancho);
        ch3.draw_series(actual.iter().map(|l| PathElement::new(en_3d(c, l), s)))?;
    }
    if let Some(q) = inf.punto {
        let p = a3(&levantar(sec, c, q));
        ch3.draw_series([
            Circle::new(p, 11, color.mix(0.35).filled()),
            Circle::new(p, 5, WHITE.filled()),
        ])?;
    }

    // ---------- Diagrama de fase (2D) ----------
    let (w, h) = plano.dim_in_pixel();
    let aspecto = (w as f64 - 95.0) / (h as f64 - 115.0);
    let (ur, vr) = ajustar_aspecto(ru, rv, aspecto);
    let mut ch2 = ChartBuilder::on(&plano)
        .margin(18)
        .caption(
            format!(
                "Inciso {})  Cortes con {} = c",
                sec.inciso, NOMBRE_EJE[sec.eje]
            ),
            ("sans-serif", 24).into_font().color(&TEXT),
        )
        .x_label_area_size(36)
        .y_label_area_size(46)
        .build_cartesian_2d(ur.0..ur.1, vr.0..vr.1)?;
    ch2.plotting_area().fill(&PANEL)?;
    ch2.configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(GRID.mix(0.35))
        .axis_style(DIM)
        .label_style(("sans-serif", 14).into_font().color(&DIM))
        .x_desc(NOMBRE_EJE[sec.u])
        .y_desc(NOMBRE_EJE[sec.v])
        .axis_desc_style(("sans-serif", 18).into_font().color(&TEXT))
        .draw()?;
    ch2.draw_series([
        PathElement::new(vec![(ur.0, 0.0), (ur.1, 0.0)], DIM.mix(0.6).stroke_width(1)),
        PathElement::new(vec![(0.0, vr.0), (0.0, vr.1)], DIM.mix(0.6).stroke_width(1)),
    ])?;
    for (cf, curva) in &fantasmas {
        let col = tono(*cf).mix(0.75).stroke_width(2);
        ch2.draw_series(curva.iter().map(|l| PathElement::new(l.clone(), col)))?;
    }
    for (ancho, estilo) in [
        (10, color.mix(0.22)),
        (5, color.mix(0.75)),
        (2, WHITE.mix(0.95)),
    ] {
        let s = estilo.stroke_width(ancho);
        ch2.draw_series(actual.iter().map(|l| PathElement::new(l.clone(), s)))?;
    }
    if let Some(q) = inf.punto {
        ch2.draw_series([
            Circle::new(q, 12, color.mix(0.35).filled()),
            Circle::new(q, 5, WHITE.filled()),
        ])?;
    }

    // ---------- Texto informativo ----------
    let (tw, th) = texto.dim_in_pixel();
    texto.draw(&Text::new(
        format!("{} = {:+.2}", NOMBRE_EJE[sec.eje], c),
        (24, 4),
        ("sans-serif", 30)
            .into_font()
            .style(FontStyle::Bold)
            .color(&color),
    ))?;
    texto.draw(&Text::new(
        inf.ecuacion,
        (190, 10),
        ("sans-serif", 22).into_font().color(&TEXT),
    ))?;
    texto.draw(&Text::new(
        inf.tipo,
        (24, 48),
        ("sans-serif", 21).into_font().color(&color),
    ))?;
    texto.draw(&Text::new(
        inf.nota,
        (24, 80),
        ("sans-serif", 16).into_font().color(&DIM),
    ))?;

    // Barra de progreso del valor c
    let (x0, x1, yb) = (24, tw as i32 - 30, th as i32 - 26);
    texto.draw(&Rectangle::new([(x0, yb), (x1, yb + 6)], GRID.filled()))?;
    let xc = x0 + ((x1 - x0) as f64 * t) as i32;
    texto.draw(&Rectangle::new([(x0, yb), (xc, yb + 6)], color.filled()))?;
    texto.draw(&Circle::new((xc, yb + 3), 7, WHITE.filled()))?;
    let etiqueta = ("sans-serif", 14).into_font().color(&DIM);
    texto.draw(&Text::new(
        format!("{:.1}", sec.c_min),
        (x0, yb + 10),
        etiqueta.clone(),
    ))?;
    texto.draw(&Text::new(
        format!("{:.1}", sec.c_max),
        (x1 - 26, yb + 10),
        etiqueta,
    ))?;
    Ok(())
}

// ------------------------------------------------------------------
//  Programa principal
// ------------------------------------------------------------------
fn generar(prob: &Problema) -> Res {
    let archivo = format!("{}/problema{}.gif", CARPETA, prob.num);
    let gif = BitMapBackend::gif(&archivo, (ANCHO, ALTO), DELAY_MS)?.into_drawing_area();

    let malla = (prob.malla)();
    let generatriz = (prob.generatriz)();
    let por_seccion = CUADROS_BARRIDO + CUADROS_PAUSA;
    let total = (por_seccion * prob.secciones.len()) as f64;
    let mut cuadro = 0usize;

    for sec in &prob.secciones {
        let fantasmas = linspace(sec.c_min, sec.c_max, CURVAS_FANTASMA)
            .map(|cf| (cf, corte(prob, sec, cf)))
            .collect();
        let cache = Cache {
            malla: malla.clone(),
            generatriz: generatriz.clone(),
            fantasmas,
        };

        for k in 0..por_seccion {
            let p = (k as f64 / (CUADROS_BARRIDO - 1) as f64).min(1.0);
            let est = Estado {
                c: sec.c_min + suave(p) * (sec.c_max - sec.c_min),
                // La cámara da media vuelta durante toda la animación
                yaw: 0.55 + PI * cuadro as f64 / total,
            };
            dibujar_cuadro(&gif, prob, sec, &cache, &est)?;
            gif.present()?;
            cuadro += 1;

            // El último cuadro de cada inciso también se guarda como PNG
            if k == por_seccion - 1 {
                let png = format!("{}/problema{}_{}.png", CARPETA, prob.num, sec.inciso);
                let area = BitMapBackend::new(&png, (ANCHO, ALTO)).into_drawing_area();
                dibujar_cuadro(&area, prob, sec, &cache, &est)?;
                area.present()?;
                println!("\n   🖼️  {}", png);
            }
            print!(
                "\r   Problema {}: cuadro {}/{}",
                prob.num, cuadro, total as usize
            );
            use std::io::Write;
            std::io::stdout().flush().ok();
        }
    }
    println!("\n✅ {}", archivo);
    Ok(())
}

fn main() -> Res {
    std::fs::create_dir_all(CARPETA)?;
    let elegidos: Vec<u32> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();

    for prob in problemas() {
        if elegidos.is_empty() || elegidos.contains(&prob.num) {
            println!("🎬 Problema {}: {}", prob.num, prob.nombre);
            generar(&prob)?;
        }
    }
    println!(
        "\n🎉 Listo. Abre la carpeta '{}' para ver los resultados.",
        CARPETA
    );
    Ok(())
}
