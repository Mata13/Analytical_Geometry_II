//! Las seis ecuaciones de la Tarea 6 (Hasser, tomo 1, pág. 259).
//!
//! Para cada una solo se escriben sus coeficientes y la ventana del dibujo.
//! Todo lo demás (ángulo, centro, focos...) lo calcula `conica.rs`.

use crate::conica::Coeficientes;

pub struct Ecuacion {
    pub num: u32,
    pub coef: Coeficientes,
    /// Rango de x y de y del plano (se agranda solo para que el aspecto sea 1:1).
    /// Se eligió para que se vean el origen, la curva y todos sus puntos notables.
    pub ventana: ((f64, f64), (f64, f64)),
}

const fn ec(num: u32, [a, b, c, d, e, f]: [f64; 6], ventana: ((f64, f64), (f64, f64))) -> Ecuacion {
    Ecuacion {
        num,
        coef: Coeficientes { a, b, c, d, e, f },
        ventana,
    }
}

pub fn ecuaciones() -> Vec<Ecuacion> {
    vec![
        // 2x² + 4xy + 5y² + 4x + 16y + 2 = 0
        ec(
            1,
            [2.0, 4.0, 5.0, 4.0, 16.0, 2.0],
            ((-3.4, 5.4), (-4.8, 1.8)),
        ),
        // 8x² + 8xy − 7y² + 36y + 36 = 0
        ec(
            2,
            [8.0, 8.0, -7.0, 0.0, 36.0, 36.0],
            ((-7.0, 5.0), (-3.5, 7.5)),
        ),
        // 4x² + 4y² − 8x − 16y − 5 = 0
        ec(
            3,
            [4.0, 0.0, 4.0, -8.0, -16.0, -5.0],
            ((-2.2, 4.2), (-1.2, 5.2)),
        ),
        // 3x² + 2xy + 2y² + 10x = 0
        ec(
            4,
            [3.0, 2.0, 2.0, 10.0, 0.0, 0.0],
            ((-5.0, 1.6), (-2.4, 4.4)),
        ),
        // 2x² − 3xy − 2y² + 3x + y = 0
        ec(
            5,
            [2.0, -3.0, -2.0, 3.0, 1.0, 0.0],
            ((-2.0, 1.4), (-1.2, 2.2)),
        ),
        // x² + 2xy + y² − 4x + y − 2 = 0
        ec(
            6,
            [1.0, 2.0, 1.0, -4.0, 1.0, -2.0],
            ((-2.6, 5.0), (-3.6, 2.6)),
        ),
    ]
}
