//! # Geometría de una superficie de revolución
//!
//! Una curva del plano xy gira alrededor de un eje (X o Y).  Cada punto de la
//! curva se queda a la MISMA distancia r del eje y dibuja un círculo:
//!
//! * Alrededor de X, el punto (x, y) está a distancia r = |y| del eje, así que
//!   cada punto de la superficie cumple  y² + z² = r² = y²_original.
//!   → en la ecuación de la curva se cambia  **y² por y² + z²**.
//! * Alrededor de Y, la distancia es r = |x|  →  se cambia  **x² por x² + z²**.
//!
//! Aquí se describe la curva por su **perfil**: puntos (h, r) con
//! h = coordenada a lo largo del eje y r = distancia al eje (r ≥ 0).

use std::f64::consts::PI;

/// Punto del espacio [x, y, z]
pub type P3 = [f64; 3];
/// Punto de un plano: (h, r) en el perfil, (x, y) en el plano xy,
/// o (u, v) en un plano perpendicular al eje
pub type P2 = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Eje {
    X,
    Y,
}

impl Eje {
    pub fn nombre(self) -> &'static str {
        match self {
            Eje::X => "x",
            Eje::Y => "y",
        }
    }

    /// Índice en [x, y, z]
    pub fn indice(self) -> usize {
        match self {
            Eje::X => 0,
            Eje::Y => 1,
        }
    }

    /// Los dos ejes del plano perpendicular (u, v): X → (y, z),  Y → (x, z)
    pub fn perpendiculares(self) -> (usize, usize) {
        match self {
            Eje::X => (1, 2),
            Eje::Y => (0, 2),
        }
    }

    /// Qué se sustituye en la ecuación de la curva
    pub fn sustitucion(self) -> &'static str {
        match self {
            Eje::X => "y²  →  y² + z²",
            Eje::Y => "x²  →  x² + z²",
        }
    }

    /// Punto del perfil (h, r) en el plano xy: alrededor de X, h = x y r = y;
    /// alrededor de Y, h = y y r = x.
    pub fn a_plano(self, (h, r): P2) -> P2 {
        match self {
            Eje::X => (h, r),
            Eje::Y => (r, h),
        }
    }

    /// El punto (h, r) del perfil girado un ángulo α alrededor del eje.
    ///   Eje X:  (h, r cos α, r sen α)
    ///   Eje Y:  (r cos α, h, r sen α)
    /// Con α = 0 queda en el plano xy (la curva original) y con α = π en su
    /// reflejo: r negativo equivale a girar media vuelta más.
    pub fn girar(self, (h, r): P2, alfa: f64) -> P3 {
        let (s, c) = alfa.sin_cos();
        match self {
            Eje::X => [h, r * c, r * s],
            Eje::Y => [r * c, h, r * s],
        }
    }
}

/// Lo barrido después de girar la curva COMPLETA un ángulo α:
/// el perfil (r ≥ 0) cubre los ángulos [0, α] y su reflejo (r ≤ 0) cubre
/// [π, π + α].  Con α = π la superficie queda completa.
///
/// Devuelve los intervalos de ángulo de la columna [b0, b1] que ya se
/// barrieron (0, 1 o 2 pedazos).
pub fn barrido(b0: f64, b1: f64, alfa: f64) -> Vec<(f64, f64)> {
    let mut pedazos = Vec::new();
    for base in [0.0, PI] {
        let (a, b) = (b0.max(base), b1.min(base + alfa));
        if a < b {
            pedazos.push((a, b));
        }
    }
    pedazos
}

/// Normal (sin normalizar) del cuadrilátero p0 p1 p2 p3: (p1 − p0) × (p3 − p0)
pub fn normal(c: &[P3; 4]) -> P3 {
    let a = [c[1][0] - c[0][0], c[1][1] - c[0][1], c[1][2] - c[0][2]];
    let b = [c[3][0] - c[0][0], c[3][1] - c[0][1], c[3][2] - c[0][2]];
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn girar_conserva_la_distancia_al_eje() {
        for eje in [Eje::X, Eje::Y] {
            let (u, v) = eje.perpendiculares();
            for k in 0..12 {
                let p = eje.girar((0.7, 1.9), k as f64 * 0.5);
                assert!((p[u].hypot(p[v]) - 1.9).abs() < 1e-12);
                assert!((p[eje.indice()] - 0.7).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn alfa_cero_es_el_plano_xy() {
        for eje in [Eje::X, Eje::Y] {
            let p = eje.girar((0.7, 1.9), 0.0);
            let (x, y) = eje.a_plano((0.7, 1.9));
            assert_eq!(p, [x, y, 0.0]);
        }
    }

    #[test]
    fn barrido_media_vuelta_cubre_todo() {
        let n = 48;
        let paso = 2.0 * PI / n as f64;
        let total: f64 = (0..n)
            .flat_map(|j| barrido(j as f64 * paso, (j + 1) as f64 * paso, PI))
            .map(|(a, b)| b - a)
            .sum();
        assert!((total - 2.0 * PI).abs() < 1e-12);
    }
}
