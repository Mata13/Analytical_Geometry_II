//! Álgebra de vectores en R² y R³: lo que usan los problemas 1 a 4.
//!
//! Todo es a mano (sin librerías) para que se vea la fórmula de cada cosa.

use crate::conica::P2;

/// Punto o vector de R³: (x, y, z)
pub type P3 = [f64; 3];
/// Matriz 2×2 por renglones: [[a, b], [c, d]]
pub type M2 = [[f64; 2]; 2];

// ---------------------------------------------------------------- R²

pub fn suma2(a: P2, b: P2) -> P2 {
    (a.0 + b.0, a.1 + b.1)
}
pub fn resta2(a: P2, b: P2) -> P2 {
    (a.0 - b.0, a.1 - b.1)
}
pub fn escala2(k: f64, a: P2) -> P2 {
    (k * a.0, k * a.1)
}
pub fn punto2(a: P2, b: P2) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
pub fn norma2(a: P2) -> f64 {
    a.0.hypot(a.1)
}
/// Interpolación lineal  (1 − s)a + s b
pub fn mezcla2(a: P2, b: P2, s: f64) -> P2 {
    suma2(escala2(1.0 - s, a), escala2(s, b))
}

/// Determinante de los vectores a y b puestos como columnas:
///     | a₁  b₁ |
///     | a₂  b₂ |  = a₁b₂ − a₂b₁
/// Su valor absoluto es el área del paralelogramo con lados a y b; su signo
/// dice si para ir de a a b se gira en contra (+) o a favor (−) del reloj.
pub fn det2(a: P2, b: P2) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// Gira el vector 90° en contra del reloj: (x, y) → (−y, x)
pub fn perp(a: P2) -> P2 {
    (-a.1, a.0)
}

/// M·v
pub fn aplicar(m: &M2, v: P2) -> P2 {
    (m[0][0] * v.0 + m[0][1] * v.1, m[1][0] * v.0 + m[1][1] * v.1)
}

pub fn det_m2(m: &M2) -> f64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// (1 − s)·I + s·M: el camino recto de la identidad a M
pub fn hacia(m: &M2, s: f64) -> M2 {
    let id = [[1.0, 0.0], [0.0, 1.0]];
    let mut r = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            r[i][j] = (1.0 - s) * id[i][j] + s * m[i][j];
        }
    }
    r
}

/// Matriz de rotación de ángulo θ:
///     | cos θ   −sen θ |
///     | sen θ    cos θ |
pub fn rotacion(theta: f64) -> M2 {
    let (s, c) = theta.sin_cos();
    [[c, -s], [s, c]]
}

/// Matriz de reflexión sobre la recta que pasa por el origen con dirección u:
/// si α es el ángulo de la recta,
///     | cos 2α    sen 2α |
///     | sen 2α   −cos 2α |
/// con cos 2α = (u₁² − u₂²)/|u|²  y  sen 2α = 2u₁u₂/|u|²  (sin calcular α).
pub fn reflexion(u: P2) -> M2 {
    let n2 = punto2(u, u);
    let c = (u.0 * u.0 - u.1 * u.1) / n2;
    let s = 2.0 * u.0 * u.1 / n2;
    [[c, s], [s, -c]]
}

// ---------------------------------------------------------------- R³

pub fn suma3(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn resta3(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn escala3(k: f64, a: P3) -> P3 {
    [k * a[0], k * a[1], k * a[2]]
}
pub fn punto3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn norma3(a: P3) -> f64 {
    punto3(a, a).sqrt()
}

/// Producto cruz, desarrollando el determinante simbólico
///     | i   j   k  |
///     | a₁  a₂  a₃ |
///     | b₁  b₂  b₃ |
pub fn cruz(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Determinante 3×3 con u, v, w como renglones, desarrollado por el primer
/// renglón.  Es el triple producto  u · (v × w):  su valor absoluto es el
/// volumen del paralelepípedo con aristas u, v, w.
pub fn det3(u: P3, v: P3, w: P3) -> f64 {
    u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
        + u[2] * (v[0] * w[1] - v[1] * w[0])
}

/// Polígono donde el plano  n · X + d = 0  corta a la caja dada.
/// Se buscan los cruces del plano con las 12 aristas de la caja y se ordenan
/// por ángulo alrededor de su centro (el corte de un plano y una caja
/// siempre es un polígono convexo).
pub fn plano_en_caja(n: P3, d: f64, caja: [(f64, f64); 3]) -> Vec<P3> {
    let esquina = |i: usize| -> P3 {
        [
            if i & 1 == 0 { caja[0].0 } else { caja[0].1 },
            if i & 2 == 0 { caja[1].0 } else { caja[1].1 },
            if i & 4 == 0 { caja[2].0 } else { caja[2].1 },
        ]
    };
    let mut puntos: Vec<P3> = Vec::new();
    for i in 0..8 {
        for bit in [1, 2, 4] {
            let j = i | bit;
            if j == i {
                continue;
            }
            let (p, q) = (esquina(i), esquina(j));
            let (fp, fq) = (punto3(n, p) + d, punto3(n, q) + d);
            if fp * fq <= 0.0 && (fp - fq).abs() > 1e-12 {
                let t = fp / (fp - fq);
                puntos.push(suma3(p, escala3(t, resta3(q, p))));
            }
        }
    }
    if puntos.len() < 3 {
        return Vec::new();
    }
    let k = 1.0 / puntos.len() as f64;
    let centro = puntos
        .iter()
        .fold([0.0; 3], |s, p| suma3(s, escala3(k, *p)));
    // Base (e1, e2) del plano para medir ángulos
    let e1 = {
        let r = resta3(puntos[0], centro);
        escala3(1.0 / norma3(r), r)
    };
    let e2 = {
        let c = cruz(n, e1);
        escala3(1.0 / norma3(c), c)
    };
    puntos.sort_by(|p, q| {
        let ang = |x: &P3| {
            let r = resta3(*x, centro);
            punto3(r, e2).atan2(punto3(r, e1))
        };
        ang(p).total_cmp(&ang(q))
    });
    puntos.dedup_by(|p, q| norma3(resta3(*p, *q)) < 1e-9);
    puntos
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn determinantes() {
        assert!(cerca(det2((-5.0, 1.0), (4.0, 8.0)), -44.0));
        let (u, v, w) = ([-2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 3.0]);
        assert!(cerca(det3(u, v, w), -6.0));
        // det3 = u · (v × w): dos caminos, mismo número
        assert!(cerca(det3(u, v, w), punto3(u, cruz(v, w))));
    }

    #[test]
    fn rotacion_y_reflexion() {
        let r = rotacion(std::f64::consts::FRAC_PI_2);
        let q = aplicar(&r, (5.0, 3.0));
        assert!(cerca(q.0, -3.0) && cerca(q.1, 5.0));
        let v = reflexion((1.0, 9.0));
        let q = aplicar(&v, (-4.0, 5.0));
        assert!(cerca(q.0, 5.0) && cerca(q.1, 4.0));
        assert!(cerca(det_m2(&v), -1.0));
        // Reflejar dos veces = no hacer nada
        let qq = aplicar(&v, q);
        assert!(cerca(qq.0, -4.0) && cerca(qq.1, 5.0));
    }

    #[test]
    fn corte_de_plano_y_caja() {
        // El plano z = 0 corta al cubo [−1, 1]³ en un cuadrado
        let p = plano_en_caja([0.0, 0.0, 1.0], 0.0, [(-1.0, 1.0); 3]);
        assert_eq!(p.len(), 4);
        for q in &p {
            assert!(cerca(q[2], 0.0));
        }
    }
}
