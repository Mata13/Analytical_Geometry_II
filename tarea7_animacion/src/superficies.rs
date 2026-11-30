//! Las 6 superficies de la Tarea 7.
//!
//! Para cada una:  la curva, el eje de giro, la ecuación deducida
//! (sustituyendo y² → y² + z²  o  x² → x² + z²), el perfil (h, r) y qué pasa
//! con los cortes perpendiculares al eje (siempre círculos, o vacío, o un punto).

use crate::revolucion::{Eje, P2, P3};

/// Lo que se escribe para el corte  eje = c
pub struct Info {
    pub ecuacion: String,
    pub tipo: String,
    pub nota: &'static str,
    /// Radio del círculo; None si el plano no toca la superficie
    pub radio: Option<f64>,
}

/// Un radio menor que esto se dibuja como punto (el plano apenas toca)
pub const RADIO_PUNTO: f64 = 0.06;

pub struct Superficie {
    /// "1a", "1b", "2a", "2b", "3", "4"
    pub id: &'static str,
    pub nombre: &'static str,
    /// La curva original, p. ej. "x²/9 + y²/4 = 1"
    pub curva: &'static str,
    pub tipo_curva: &'static str,
    pub eje: Eje,
    /// La ecuación de la superficie (resultado de la tarea)
    pub ecuacion: &'static str,
    /// La superficie como F(x, y, z) = 0
    pub f: fn(P3) -> f64,
    /// La curva como g(x, y) = 0
    pub g: fn(P2) -> f64,
    /// Ramas del perfil, puntos (h, r) con r ≥ 0
    pub perfil: fn() -> Vec<Vec<P2>>,
    /// Caja del dibujo 3D (x, y, z).  Los tres lados miden lo mismo para
    /// que no se deforme (un círculo debe verse círculo).
    pub caja: [(f64, f64); 3],
    /// Rango de c para los cortes  eje = c
    pub cortes: (f64, f64),
    /// h del punto P que se sigue durante el giro
    pub muestra: f64,
    pub info: fn(f64) -> Info,
}

impl Superficie {
    /// El punto P (h, r) del perfil a la altura `muestra`
    pub fn punto_muestra(&self) -> P2 {
        let r = (self.info)(self.muestra)
            .radio
            .expect("la muestra siempre está sobre la superficie");
        (self.muestra, r)
    }
}

const PUNTOS_PERFIL: usize = 32;

/// n valores igualmente espaciados de a hasta b (incluidos)
pub fn linspace(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| a + (b - a) * i as f64 / (n - 1) as f64)
}

fn rama(t0: f64, t1: f64, punto: impl Fn(f64) -> P2) -> Vec<P2> {
    linspace(t0, t1, PUNTOS_PERFIL).map(punto).collect()
}

fn num(v: f64) -> String {
    crate::formato::num(v, 2)
}

/// El corte es un círculo de radio² = r2 (o un punto, o vacío)
fn circulo(u: &str, v: &str, r2: f64, nota: &'static str) -> Info {
    if r2 < -RADIO_PUNTO * RADIO_PUNTO {
        Info {
            ecuacion: format!("{u}² + {v}² = {}  < 0", num(r2)),
            tipo: "Vacío: el plano no toca la superficie".into(),
            nota,
            radio: None,
        }
    } else if r2 < RADIO_PUNTO * RADIO_PUNTO {
        Info {
            ecuacion: format!("{u}² + {v}² = 0"),
            tipo: "Degenerado: un punto (el plano apenas la toca)".into(),
            nota,
            radio: Some(0.0),
        }
    } else {
        Info {
            ecuacion: format!("{u}² + {v}² = {}", num(r2)),
            tipo: format!("Circunferencia de radio {}", num(r2.sqrt())),
            nota,
            radio: Some(r2.sqrt()),
        }
    }
}

// ============================ 1a ============================
//  Elipse x²/9 + y²/4 = 1 girando sobre X:  y² → y² + z²
//      x²/9 + (y² + z²)/4 = 1        (elipsoide PROLATO: alargado)
fn e1a_f([x, y, z]: P3) -> f64 {
    x * x / 9.0 + (y * y + z * z) / 4.0 - 1.0
}
fn elipse_g((x, y): P2) -> f64 {
    x * x / 9.0 + y * y / 4.0 - 1.0
}
fn e1a_perfil() -> Vec<Vec<P2>> {
    // (h, r) = (x, y) = (3 cos t, 2 sen t), mitad de arriba
    vec![rama(0.0, std::f64::consts::PI, |t| {
        (3.0 * t.cos(), 2.0 * t.sin())
    })]
}
fn e1a_info(c: f64) -> Info {
    circulo(
        "y",
        "z",
        4.0 * (1.0 - c * c / 9.0),
        "Radio máximo 2 en x = 0; puntos en x = ±3.  c y −c: mismo círculo.",
    )
}

// ============================ 1b ============================
//  La misma elipse girando sobre Y:  x² → x² + z²
//      (x² + z²)/9 + y²/4 = 1        (elipsoide OBLATO: achatado)
fn e1b_f([x, y, z]: P3) -> f64 {
    (x * x + z * z) / 9.0 + y * y / 4.0 - 1.0
}
fn e1b_perfil() -> Vec<Vec<P2>> {
    // (h, r) = (y, x) = (2 sen t, 3 cos t), mitad derecha
    vec![rama(
        -std::f64::consts::FRAC_PI_2,
        std::f64::consts::FRAC_PI_2,
        |t| (2.0 * t.sin(), 3.0 * t.cos()),
    )]
}
fn e1b_info(c: f64) -> Info {
    circulo(
        "x",
        "z",
        9.0 * (1.0 - c * c / 4.0),
        "Radio máximo 3 en y = 0; puntos en y = ±2.  c y −c: mismo círculo.",
    )
}

// ============================ 2a ============================
//  Hipérbola x²/4 − y²/4 = 1 girando sobre X (su eje focal):  y² → y² + z²
//      x²/4 − (y² + z²)/4 = 1   ⟺   x² − y² − z² = 4   (DOS hojas)
fn e2a_f([x, y, z]: P3) -> f64 {
    x * x - y * y - z * z - 4.0
}
fn hiperbola_g((x, y): P2) -> f64 {
    x * x / 4.0 - y * y / 4.0 - 1.0
}
/// Hasta dónde se dibujan las ramas de las hipérbolas (parámetro t)
const T_2A: f64 = 1.425; // x = 2 cosh t llega a ±4.4
const T_2B: f64 = 1.398; // y = 2 senh t llega a ±3.8
fn e2a_perfil() -> Vec<Vec<P2>> {
    // (h, r) = (±2 cosh t, 2 senh t): mitad de arriba de cada rama
    [1.0, -1.0]
        .iter()
        .map(|s| rama(0.0, T_2A, |t| (s * 2.0 * t.cosh(), 2.0 * t.sinh())))
        .collect()
}
fn e2a_info(c: f64) -> Info {
    circulo(
        "y",
        "z",
        c * c - 4.0,
        "No hay superficie entre x = −2 y x = 2: entre las dos hojas.",
    )
}

// ============================ 2b ============================
//  La misma hipérbola girando sobre Y (su eje conjugado):  x² → x² + z²
//      (x² + z²)/4 − y²/4 = 1   ⟺   x² + z² − y² = 4   (UNA hoja)
fn e2b_f([x, y, z]: P3) -> f64 {
    x * x + z * z - y * y - 4.0
}
fn e2b_perfil() -> Vec<Vec<P2>> {
    // (h, r) = (y, x) = (2 senh t, 2 cosh t): la rama derecha
    vec![rama(-T_2B, T_2B, |t| (2.0 * t.sinh(), 2.0 * t.cosh()))]
}
fn e2b_info(c: f64) -> Info {
    circulo(
        "x",
        "z",
        4.0 + c * c,
        "Nunca vacío: la cintura más angosta (radio 2) está en y = 0.",
    )
}

// ============================ 3 ============================
//  Parábola y = x² girando sobre Y (su propio eje):  x² → x² + z²
//      y = x² + z²        (paraboloide circular que abre hacia +y)
fn e3_f([x, y, z]: P3) -> f64 {
    x * x + z * z - y
}
fn e3_g((x, y): P2) -> f64 {
    x * x - y
}
/// Hasta dónde se dibuja la parábola (r máximo)
const S_MAX: f64 = 2.05;
fn parabola_perfil() -> Vec<Vec<P2>> {
    // (h, r) = (s², s): sirve igual para y = x² (eje Y) y x = y² (eje X)
    vec![rama(0.0, S_MAX, |s| (s * s, s))]
}
fn e3_info(c: f64) -> Info {
    circulo(
        "x",
        "z",
        c,
        "Radio √c: crece cada vez más despacio. Vacío si c < 0.",
    )
}

// ============================ 4 ============================
//  Parábola x = y² girando sobre X (su propio eje):  y² → y² + z²
//      x = y² + z²        (paraboloide circular que abre hacia +x)
fn e4_f([x, y, z]: P3) -> f64 {
    y * y + z * z - x
}
fn e4_g((x, y): P2) -> f64 {
    y * y - x
}
fn e4_info(c: f64) -> Info {
    circulo(
        "y",
        "z",
        c,
        "Radio √c: crece cada vez más despacio. Vacío si c < 0.",
    )
}

pub fn superficies() -> Vec<Superficie> {
    let cubo = |l: f64| [(-l, l), (-l, l), (-l, l)];
    vec![
        Superficie {
            id: "1a",
            nombre: "Elipsoide prolato (alargado)",
            curva: "x²/9 + y²/4 = 1",
            tipo_curva: "Elipse horizontal",
            eje: Eje::X,
            ecuacion: "x²/9 + (y² + z²)/4 = 1",
            f: e1a_f,
            g: elipse_g,
            perfil: e1a_perfil,
            caja: cubo(3.4),
            cortes: (-3.0, 3.0),
            muestra: 1.2,
            info: e1a_info,
        },
        Superficie {
            id: "1b",
            nombre: "Elipsoide oblato (achatado)",
            curva: "x²/9 + y²/4 = 1",
            tipo_curva: "Elipse horizontal",
            eje: Eje::Y,
            ecuacion: "(x² + z²)/9 + y²/4 = 1",
            f: e1b_f,
            g: elipse_g,
            perfil: e1b_perfil,
            caja: cubo(3.4),
            cortes: (-2.0, 2.0),
            muestra: 0.8,
            info: e1b_info,
        },
        Superficie {
            id: "2a",
            nombre: "Hiperboloide de dos hojas",
            curva: "x²/4 − y²/4 = 1",
            tipo_curva: "Hipérbola horizontal",
            eje: Eje::X,
            ecuacion: "x²/4 − (y² + z²)/4 = 1",
            f: e2a_f,
            g: hiperbola_g,
            perfil: e2a_perfil,
            caja: cubo(4.6),
            cortes: (-4.4, 4.4),
            muestra: 3.0,
            info: e2a_info,
        },
        Superficie {
            id: "2b",
            nombre: "Hiperboloide de una hoja",
            curva: "x²/4 − y²/4 = 1",
            tipo_curva: "Hipérbola horizontal",
            eje: Eje::Y,
            ecuacion: "(x² + z²)/4 − y²/4 = 1",
            f: e2b_f,
            g: hiperbola_g,
            perfil: e2b_perfil,
            caja: cubo(4.6),
            cortes: (-3.8, 3.8),
            muestra: 1.5,
            info: e2b_info,
        },
        Superficie {
            id: "3",
            nombre: "Paraboloide circular",
            curva: "y = x²",
            tipo_curva: "Parábola vertical",
            eje: Eje::Y,
            ecuacion: "y = x² + z²",
            f: e3_f,
            g: e3_g,
            perfil: parabola_perfil,
            caja: [(-2.4, 2.4), (-0.4, 4.4), (-2.4, 2.4)],
            cortes: (-0.4, 4.2),
            muestra: 2.25,
            info: e3_info,
        },
        Superficie {
            id: "4",
            nombre: "Paraboloide circular",
            curva: "x = y²",
            tipo_curva: "Parábola horizontal",
            eje: Eje::X,
            ecuacion: "x = y² + z²",
            f: e4_f,
            g: e4_g,
            perfil: parabola_perfil,
            caja: [(-0.4, 4.4), (-2.4, 2.4), (-2.4, 2.4)],
            cortes: (-0.4, 4.2),
            muestra: 2.25,
            info: e4_info,
        },
    ]
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::f64::consts::TAU;

    /// LA prueba importante: girar la curva (sin usar la ecuación deducida)
    /// produce puntos que SÍ cumplen la ecuación deducida.
    #[test]
    fn girar_la_curva_cumple_la_ecuacion_deducida() {
        for s in superficies() {
            for rama in (s.perfil)() {
                for &(h, r) in &rama {
                    assert!(r >= 0.0, "{}: el perfil debe tener r ≥ 0", s.id);
                    // El perfil está sobre la curva original...
                    assert!((s.g)(s.eje.a_plano((h, r))).abs() < 1e-9, "{}", s.id);
                    // ...y también su reflejo (la curva es simétrica respecto al eje)
                    assert!((s.g)(s.eje.a_plano((h, -r))).abs() < 1e-9, "{}", s.id);
                    for alfa in super::linspace(0.0, TAU, 25) {
                        let p = s.eje.girar((h, r), alfa);
                        assert!((s.f)(p).abs() < 1e-9, "{}: F{:?} = {}", s.id, p, (s.f)(p));
                    }
                }
            }
        }
    }

    /// El radio que dice cada corte es el de verdad (y "vacío" es vacío)
    #[test]
    fn radios_de_los_cortes() {
        for s in superficies() {
            for c in linspace(s.cortes.0, s.cortes.1, 101) {
                let inf = (s.info)(c);
                let en = |rad: f64| s.eje.girar((c, rad), 0.7);
                match inf.radio {
                    Some(r) if r > 0.0 => assert!((s.f)(en(r)).abs() < 1e-9, "{} c = {c}", s.id),
                    Some(_) => assert!((s.f)(en(0.0)).abs() < RADIO_PUNTO, "{} c = {c}", s.id),
                    None => {
                        // Sin raíces: F no cambia de signo al alejarse del eje
                        let signo = (s.f)(en(0.0)).signum();
                        for rad in linspace(0.0, 10.0, 200) {
                            assert_eq!((s.f)(en(rad)).signum(), signo, "{} c = {c}", s.id);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn muestra_en_la_curva_y_caja_cubica() {
        for s in superficies() {
            let p = s.punto_muestra();
            assert!((s.g)(s.eje.a_plano(p)).abs() < 1e-9, "{}", s.id);
            let l = s.caja[0].1 - s.caja[0].0;
            for (a, b) in s.caja {
                assert!(
                    ((b - a) - l).abs() < 1e-12,
                    "{}: la caja no es cúbica",
                    s.id
                );
            }
        }
    }
}
