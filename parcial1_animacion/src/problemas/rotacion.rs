//! # Problema 4 a) · La rotación R con R(5, 3) = (−3, 5)
//!
//! Una rotación no cambia longitudes: |v| = |w| = √34, así que sí existe.
//! El ángulo sale del producto punto (coseno) y del determinante (seno):
//!
//!     cos θ = v · w / |v|² = (−15 + 15)/34 = 0
//!     sen θ = det(v, w) / |v|² = (25 + 9)/34 = 1        ⟹   θ = 90°
//!
//!     R = | cos θ  −sen θ |  =  | 0  −1 |
//!         | sen θ   cos θ |     | 1   0 |
//!
//! Fases:  1. v y w (misma longitud),  2. el plano gira θ y v llega a w,
//!         3. las columnas de R son R e1 y R e2:  R v = 5 R e1 + 3 R e2.

use crate::algebra::{aplicar, det2, norma2, punto2, rotacion, M2};
use crate::conica::P2;
use crate::estilo::{CIAN, DIM, ORO, TEXT, VERDE};
use crate::formato::{corto, exacto, grados, num, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::recorte::Ventana;
use crate::texto::{entradas, normal, nota, titulo, Barras, Linea, Renglon};

pub struct Rotacion {
    pub v: P2,
    pub w: P2,
}

impl Rotacion {
    pub fn examen() -> Rotacion {
        Rotacion {
            v: (5.0, 3.0),
            w: (-3.0, 5.0),
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![fase("Datos", 44), fase("Girar", 96), fase("Columnas", 80)]
    }

    pub fn cos(&self) -> f64 {
        punto2(self.v, self.w) / punto2(self.v, self.v)
    }
    pub fn sen(&self) -> f64 {
        det2(self.v, self.w) / punto2(self.v, self.v)
    }
    pub fn theta(&self) -> f64 {
        self.sen().atan2(self.cos())
    }
    pub fn r(&self) -> M2 {
        rotacion(self.theta())
    }

    pub fn ventana(&self) -> Ventana {
        Ventana {
            x: (-7.0, 7.0),
            y: (-2.6, 7.4),
        }
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 4 a) · Matriz de rotación".into(),
            format!(
                "Encontrar R con  R{} = {}",
                vec_corto(&[self.v.0, self.v.1]),
                vec_corto(&[self.w.0, self.w.1])
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (v, w) = (self.v, self.w);
        let n2 = punto2(v, v);
        let ent = |x: f64| corto(x, 3);
        let largo = exacto(norma2(v)).unwrap_or_else(|| num(norma2(v), 3));
        let phi = self.theta() * est.t(1);
        let vivo = entradas(&rotacion(phi), |x| num(x, 2));
        let fin = entradas(&self.r(), ent);
        let simbolico = vec![
            vec!["cos θ".to_string(), "−sen θ".to_string()],
            vec!["sen θ".to_string(), "cos θ".to_string()],
        ];
        let rv = aplicar(&self.r(), v);
        vec![
            Renglon::nuevo(17, est.tramo(0, 0.5, 1.0)).texto(
                0,
                format!("|v| = |w| = {largo}    (girar no cambia longitudes)"),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.0, 0.2)).texto(
                0,
                format!(
                    "cos θ = v · w / |v|² = {}/{} = {}",
                    ent(punto2(v, w)),
                    ent(n2),
                    ent(self.cos())
                ),
                CIAN,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.1, 0.3)).texto(
                0,
                format!(
                    "sen θ = det(v, w) / |v|² = {}/{} = {}      θ = {}",
                    ent(det2(v, w)),
                    ent(n2),
                    ent(self.sen()),
                    grados(self.theta())
                ),
                CIAN,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.2, 0.4))
                .texto(0, "R =", TEXT)
                .matriz(40, simbolico, Barras::Corchete, TEXT)
                .texto(210, format!("φ = {}", grados(phi)), DIM)
                .matriz(300, vivo, Barras::Corchete, VERDE),
            Renglon::nuevo(20, est.tramo(1, 0.85, 1.0))
                .fuerte(0, "R =", ORO)
                .matriz(46, fin, Barras::Corchete, ORO),
            Renglon::nuevo(17, est.tramo(2, 0.5, 1.0)).texto(
                0,
                format!(
                    "R{} = {}·{} + {}·{} = {}",
                    vec_corto(&[v.0, v.1]),
                    ent(v.0),
                    vec_corto(&[self.r()[0][0], self.r()[1][0]]),
                    ent(v.1),
                    vec_corto(&[self.r()[0][1], self.r()[1][1]]),
                    vec_corto(&[rv.0, rv.1])
                ),
                TEXT,
            ),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · v y su imagen w", est),
                normal(format!(
                    "v = {}  (magenta)      w = R v = {}  (cian)",
                    vec_corto(&[self.v.0, self.v.1]),
                    vec_corto(&[self.w.0, self.w.1])
                )),
                normal("Los dos están en la misma circunferencia: |v| = |w|."),
                nota("Si las longitudes fueran distintas, ninguna rotación serviría."),
            ],
            1 => {
                let phi = self.theta() * est.t(1);
                let q = aplicar(&rotacion(phi), self.v);
                vec![
                    titulo("2 · Todo el plano gira", est),
                    normal(format!(
                        "φ = {}     R(φ) v = {}",
                        grados(phi),
                        crate::formato::punto(q)
                    )),
                    normal("Los ejes, la rejilla y v giran juntos, sin deformarse."),
                    nota("Cuando φ = θ, v cae justo en w."),
                ]
            }
            _ => vec![
                titulo("3 · Las columnas de R", est),
                normal(format!(
                    "R e1 = {} (1ª columna)    R e2 = {} (2ª columna)",
                    vec_corto(&[self.r()[0][0], self.r()[1][0]]),
                    vec_corto(&[self.r()[0][1], self.r()[1][1]])
                )),
                normal("v = 5 e1 + 3 e2, así que  R v = 5 R e1 + 3 R e2."),
                nota("Una matriz queda dicha por lo que les hace a e1 y e2."),
            ],
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelto a mano: θ = 90°, R = [[0, −1], [1, 0]]
    #[test]
    fn rotacion_de_90() {
        let p = Rotacion::examen();
        assert!((p.theta() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        let r = p.r();
        assert!(r[0][0].abs() < 1e-12 && (r[0][1] + 1.0).abs() < 1e-12);
    }

    /// Prueba independiente: R v = w, y R conserva longitudes y ángulos
    /// (Rᵀ R = I, det R = 1)
    #[test]
    fn r_lleva_v_a_w_y_es_rotacion() {
        let p = Rotacion::examen();
        let r = p.r();
        let q = aplicar(&r, p.v);
        assert!((q.0 - p.w.0).abs() < 1e-12 && (q.1 - p.w.1).abs() < 1e-12);
        assert!((crate::algebra::det_m2(&r) - 1.0).abs() < 1e-12);
        let (c1, c2) = ((r[0][0], r[1][0]), (r[0][1], r[1][1]));
        assert!((punto2(c1, c1) - 1.0).abs() < 1e-12);
        assert!(punto2(c1, c2).abs() < 1e-12);
    }
}
