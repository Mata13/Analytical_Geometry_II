//! # Problema 4 b) · La reflexión V con V(−4, 5) = (5, 4) y su recta
//!
//! Un espejo no cambia longitudes: |v| = |w| = √41, así que sí existe.
//! El espejo biseca a v y w, así que su dirección es u = v + w = (1, 9):
//!     recta de reflexión   y = 9x    (9x − y = 0)
//! Con α el ángulo de la recta  (sin calcular α):
//!     cos 2α = (u₁² − u₂²)/|u|² = (1 − 81)/82 = −40/41
//!     sen 2α = 2u₁u₂/|u|²       = 18/82      =   9/41
//!     V = | cos 2α   sen 2α |  =  (1/41) | −40   9 |
//!         | sen 2α  −cos 2α |            |   9  40 |
//!
//! Fases:  1. v y w (misma longitud),  2. el espejo: biseca y es mediatriz,
//!         3. el plano se refleja: (1 − s)I + sV aplasta todo en el espejo
//!            cuando s = 1/2 (det = 1 − 2s) y lo voltea.

use crate::algebra::{aplicar, det_m2, hacia, mezcla2, norma2, punto2, reflexion, suma2, M2};
use crate::conica::P2;
use crate::estilo::{CIAN, DIM, ORO, TEXT, VERDE};
use crate::formato::{corto, exacto, fraccion, lineal, num, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::recorte::Ventana;
use crate::texto::{normal, nota, titulo, Barras, Linea, Renglon};

pub struct Reflexion {
    pub v: P2,
    pub w: P2,
}

impl Reflexion {
    pub fn examen() -> Reflexion {
        Reflexion {
            v: (-4.0, 5.0),
            w: (5.0, 4.0),
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![fase("Datos", 44), fase("Espejo", 70), fase("Reflejar", 100)]
    }

    /// Dirección del espejo: la bisectriz de v y w
    pub fn u(&self) -> P2 {
        suma2(self.v, self.w)
    }

    pub fn m(&self) -> M2 {
        reflexion(self.u())
    }

    /// Punto medio de v y w: está en el espejo
    pub fn medio(&self) -> P2 {
        mezcla2(self.v, self.w, 0.5)
    }

    /// Recta de reflexión  u₂x − u₁y = 0
    pub fn recta(&self) -> String {
        let u = self.u();
        format!("{} = 0", lineal(&[(u.1, "x"), (-u.0, "y")]))
    }

    /// La figura que se refleja: una "F" (no tiene simetría, así se nota
    /// que el espejo la voltea)
    pub fn figura(&self) -> Vec<P2> {
        let f = [
            (0.0, 0.0),
            (0.6, 0.0),
            (0.6, 1.1),
            (1.5, 1.1),
            (1.5, 1.65),
            (0.6, 1.65),
            (0.6, 2.25),
            (1.9, 2.25),
            (1.9, 2.85),
            (0.0, 2.85),
        ];
        f.iter().map(|&(x, y)| (x - 5.3, y + 0.9)).collect()
    }

    pub fn ventana(&self) -> Ventana {
        Ventana {
            x: (-6.6, 6.6),
            y: (-1.6, 9.8),
        }
    }

    /// Entradas de V como fracciones con denominador común:  V = (1/den)·N
    pub fn fracciones(&self) -> (i64, [[i64; 2]; 2]) {
        let (u1, u2) = (self.u().0 as i64, self.u().1 as i64);
        let n2 = u1 * u1 + u2 * u2;
        let (c, s) = (u1 * u1 - u2 * u2, 2 * u1 * u2);
        let g = crate::formato::mcd(crate::formato::mcd(c, s), n2);
        (n2 / g, [[c / g, s / g], [s / g, -c / g]])
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 4 b) · Matriz de reflexión".into(),
            format!(
                "Encontrar V con  V{} = {}  y la recta de reflexión",
                vec_corto(&[self.v.0, self.v.1]),
                vec_corto(&[self.w.0, self.w.1])
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (u, v) = (self.u(), self.v);
        let n2 = punto2(u, u) as i64;
        let (u1, u2) = (u.0 as i64, u.1 as i64);
        let ent = |x: f64| corto(x, 3);
        let largo = exacto(norma2(v)).unwrap_or_else(|| num(norma2(v), 3));
        let (den, num_m) = self.fracciones();
        let simbolico = vec![
            vec!["cos 2α".to_string(), "sen 2α".to_string()],
            vec!["sen 2α".to_string(), "−cos 2α".to_string()],
        ];
        let numeros: Vec<Vec<String>> = num_m
            .iter()
            .map(|f| f.iter().map(|x| x.to_string().replace('-', "−")).collect())
            .collect();
        let wv = aplicar(&self.m(), v);
        vec![
            Renglon::nuevo(17, est.tramo(0, 0.5, 1.0)).texto(
                0,
                format!("|v| = |w| = {largo}  →  el espejo biseca el ángulo entre v y w"),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.0, 0.35)).texto(
                0,
                format!(
                    "Dirección  u = v + w = {}      recta  y = {}x",
                    vec_corto(&[u.0, u.1]),
                    ent(u.1 / u.0)
                ),
                VERDE,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.5, 0.9)).texto(
                0,
                format!(
                    "cos 2α = ({} − {})/{} = {}      sen 2α = 2·{}·{}/{} = {}",
                    u1 * u1,
                    u2 * u2,
                    n2,
                    fraccion(u1 * u1 - u2 * u2, n2),
                    u1,
                    u2,
                    n2,
                    fraccion(2 * u1 * u2, n2)
                )
                .replace('-', "−"),
                CIAN,
            ),
            Renglon::nuevo(18, est.tramo(2, 0.0, 0.2))
                .fuerte(0, "V =", ORO)
                .matriz(42, simbolico, Barras::Corchete, TEXT)
                .fuerte(222, format!("=  1/{den}"), ORO)
                .matriz(296, numeros, Barras::Corchete, ORO),
            Renglon::nuevo(17, est.tramo(2, 0.6, 0.85)).texto(
                0,
                format!(
                    "V{} = {}      det V = {}      V² = I",
                    vec_corto(&[v.0, v.1]),
                    vec_corto(&[wv.0, wv.1]),
                    ent(det_m2(&self.m()))
                ),
                TEXT,
            ),
            Renglon::nuevo(21, est.tramo(2, 0.8, 1.0))
                .texto(0, "Recta de reflexión:", DIM)
                .fuerte(190, self.recta(), ORO),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · v y su reflejo w", est),
                normal(format!(
                    "v = {}  (magenta)      w = V v = {}  (cian)",
                    vec_corto(&[self.v.0, self.v.1]),
                    vec_corto(&[self.w.0, self.w.1])
                )),
                normal("Un espejo no cambia longitudes: |v| = |w|."),
                nota("El espejo pasa por el origen (V es lineal: V(0) = 0)."),
            ],
            1 => vec![
                titulo("2 · ¿Dónde está el espejo?", est),
                normal("Biseca el ángulo entre v y w: su dirección es v + w."),
                normal(format!(
                    "Es la mediatriz del segmento de v a w: pasa por M = {}",
                    vec_corto(&[self.medio().0, self.medio().1])
                )),
                nota("y es perpendicular a w − v (la escuadra en M)."),
            ],
            _ => {
                let s = est.t(2);
                let d = det_m2(&hacia(&self.m(), s));
                let mut l = vec![
                    titulo("3 · El plano se refleja", est),
                    normal(format!(
                        "(1 − s)I + sV:   s = {}    det = 1 − 2s = {}",
                        num(s, 2),
                        num(d, 2)
                    )),
                    normal("Cada punto viaja en línea recta, perpendicular al espejo."),
                ];
                l.push(nota(if s < 0.5 {
                    "A la mitad (s = 1/2) todo cae sobre el espejo: det = 0."
                } else {
                    "Después de s = 1/2 la F sale volteada: det V = −1."
                }));
                l
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelto a mano: V = (1/41)[[−40, 9], [9, 40]], recta 9x − y = 0
    #[test]
    fn matriz_y_recta() {
        let p = Reflexion::examen();
        assert_eq!(p.fracciones(), (41, [[-40, 9], [9, 40]]));
        assert_eq!(p.recta(), "9x − y = 0");
    }

    /// Prueba independiente: reflejar a mano (proyectar sobre la recta y
    /// pasarse del otro lado: w = 2·proy − v) da lo mismo que V v.
    #[test]
    fn reflejar_a_mano() {
        let p = Reflexion::examen();
        let u = p.u();
        let proy = crate::algebra::escala2(punto2(p.v, u) / punto2(u, u), u);
        let w = (2.0 * proy.0 - p.v.0, 2.0 * proy.1 - p.v.1);
        let q = aplicar(&p.m(), p.v);
        assert!((w.0 - q.0).abs() < 1e-12 && (w.1 - q.1).abs() < 1e-12);
        assert!((q.0 - p.w.0).abs() < 1e-12 && (q.1 - p.w.1).abs() < 1e-12);
    }

    /// A la mitad del camino todo cae en el espejo (det = 0)
    #[test]
    fn a_la_mitad_se_aplasta() {
        let p = Reflexion::examen();
        let mitad = hacia(&p.m(), 0.5);
        assert!(det_m2(&mitad).abs() < 1e-12);
        for q in p.figura() {
            let r = aplicar(&mitad, q);
            // está sobre la recta u₂x − u₁y = 0
            assert!((p.u().1 * r.0 - p.u().0 * r.1).abs() < 1e-9);
        }
    }
}
