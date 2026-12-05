//! # Problema 1 i) · Área del paralelogramo con lados a = (−5, 1), b = (4, 8)
//!
//! El área es el valor absoluto del determinante con a y b como columnas:
//!
//!     | −5   4 |
//!     |  1   8 |  = (−5)(8) − (1)(4) = −44   ⟹   Área = 44
//!
//! La animación cuenta el porqué en tres fases:
//!   1. los vectores a y b,
//!   2. la matriz M = [a b] deforma el cuadrado unitario (área 1) hasta el
//!      paralelogramo: el determinante es el factor de área (con signo),
//!   3. base × altura: deslizar b paralelo a a no cambia el área
//!      (el paralelogramo se vuelve rectángulo y regresa).

use crate::algebra::{det2, det_m2, escala2, hacia, norma2, punto2, suma2, M2};
use crate::conica::P2;
use crate::estilo::{CIAN, DIM, ORO, TEXT};
use crate::formato::{corto, exacto, num, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::recorte::Ventana;
use crate::texto::{entradas, normal, nota, titulo, Barras, Linea, Renglon};

pub struct Area {
    pub a: P2,
    pub b: P2,
}

impl Area {
    /// Datos del examen
    pub fn examen() -> Area {
        Area {
            a: (-5.0, 1.0),
            b: (4.0, 8.0),
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![
            fase("Vectores", 40),
            fase("Área con signo", 84),
            fase("Base × altura", 88),
        ]
    }

    /// M = [a b]: a y b son las COLUMNAS (M e1 = a,  M e2 = b)
    pub fn matriz(&self) -> M2 {
        [[self.a.0, self.b.0], [self.a.1, self.b.1]]
    }

    pub fn det(&self) -> f64 {
        det2(self.a, self.b)
    }

    /// Área con signo del cuadrado unitario deformado por (1 − s)I + sM
    pub fn det_en(&self, s: f64) -> f64 {
        det_m2(&hacia(&self.matriz(), s))
    }

    /// Dónde se aplasta el cuadrado (det = 0) al ir de I a M, si pasa.
    /// det((1 − s)I + sM) = (1 − s)² + (1 − s)s·tr M + s² det M
    ///                    = 1 + (tr M − 2)s + (det M − tr M + 1)s²
    pub fn s_aplastado(&self) -> Option<f64> {
        let m = self.matriz();
        let tr = m[0][0] + m[1][1];
        let (c0, c1, c2) = (1.0, tr - 2.0, self.det() - tr + 1.0);
        let disc = c1 * c1 - 4.0 * c2 * c0;
        if disc < 0.0 {
            return None;
        }
        [1.0, -1.0]
            .iter()
            .map(|sg| (-c1 + sg * disc.sqrt()) / (2.0 * c2))
            .find(|s| (0.0..=1.0).contains(s))
    }

    /// k tal que b + k·a es perpendicular a a:  k = −(a·b)/|a|²
    pub fn k_rectangulo(&self) -> f64 {
        -punto2(self.a, self.b) / punto2(self.a, self.a)
    }

    /// b deslizado paralelo a a:  b + σ·k·a  (σ = 1 da el rectángulo)
    pub fn b_deslizado(&self, sigma: f64) -> P2 {
        suma2(self.b, escala2(sigma * self.k_rectangulo(), self.a))
    }

    /// Altura sobre la base a:  h = |det| / |a|
    pub fn altura(&self) -> f64 {
        self.det().abs() / norma2(self.a)
    }

    /// Pie de la perpendicular desde la punta de q a la recta de a
    pub fn pie(&self, q: P2) -> P2 {
        escala2(punto2(q, self.a) / punto2(self.a, self.a), self.a)
    }

    /// Los cuatro vértices: 0, a, a + b, b
    pub fn vertices(&self, b: P2) -> [P2; 4] {
        [(0.0, 0.0), self.a, suma2(self.a, b), b]
    }

    /// Ventana que contiene todo lo que se dibuja (con holgura)
    pub fn ventana(&self) -> Ventana {
        let mut pts: Vec<P2> = self.vertices(self.b).to_vec();
        pts.extend(self.vertices(self.b_deslizado(1.0)));
        pts.extend([(1.0, 1.0), (-1.0, -1.0)]);
        let (mut x0, mut x1, mut y0, mut y1) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for p in pts {
            x0 = x0.min(p.0);
            x1 = x1.max(p.0);
            y0 = y0.min(p.1);
            y1 = y1.max(p.1);
        }
        let m = 1.2;
        Ventana {
            x: (x0 - m, x1 + m),
            y: (y0 - m, y1 + m),
        }
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 1 i) · Área del paralelogramo".into(),
            format!(
                "Lados  a = {}   b = {}        Área = |det(a, b)|",
                vec_corto(&[self.a.0, self.a.1]),
                vec_corto(&[self.b.0, self.b.1])
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (a, b) = (self.a, self.b);
        let d = self.det();
        let n = norma2(a);
        let ent = |x: f64| corto(x, 3);
        let m = entradas(&self.matriz(), ent);
        vec![
            Renglon::nuevo(19, est.tramo(0, 0.5, 1.0))
                .texto(0, "Área =", TEXT)
                .matriz(78, m, Barras::Det, ORO)
                .texto(200, "← a y b en columnas", DIM),
            Renglon::nuevo(18, est.tramo(1, 0.0, 0.4)).texto(
                0,
                format!(
                    "= ({})({}) − ({})({}) = {} − {} = {}",
                    ent(a.0),
                    ent(b.1),
                    ent(a.1),
                    ent(b.0),
                    ent(a.0 * b.1),
                    ent(a.1 * b.0).replace('−', "(−") + if a.1 * b.0 < 0.0 { ")" } else { "" },
                    ent(d)
                ),
                TEXT,
            ),
            Renglon::nuevo(22, est.tramo(1, 0.75, 1.0)).fuerte(
                0,
                format!("Área = |{}| = {} u²", ent(d), ent(d.abs())),
                ORO,
            ),
            Renglon::nuevo(17, est.tramo(2, 0.0, 0.3)).texto(
                0,
                format!(
                    "Base  |a| = {} ≈ {}      altura  h = {}/{} ≈ {}",
                    exacto(n).unwrap_or_else(|| num(n, 3)),
                    num(n, 2),
                    ent(d.abs()),
                    exacto(n).unwrap_or_else(|| num(n, 3)),
                    num(self.altura(), 2)
                ),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(2, 0.3, 0.6)).texto(
                0,
                format!(
                    "|a| · h = {} · {} = {}   (mismo número)",
                    num(n, 2),
                    num(self.altura(), 2),
                    corto(n * self.altura(), 2)
                ),
                CIAN,
            ),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        let ent = |x: f64| corto(x, 3);
        match est.fase {
            0 => vec![
                titulo("1 · Los lados a y b", est),
                normal(format!(
                    "a = {}  (magenta)      b = {}  (cian)",
                    vec_corto(&[self.a.0, self.a.1]),
                    vec_corto(&[self.b.0, self.b.1])
                )),
                normal(format!(
                    "Vértices:  0,  a,  b  y  a + b = {}",
                    vec_corto(&[self.a.0 + self.b.0, self.a.1 + self.b.1])
                )),
                nota("Un paralelogramo queda fijo con dos lados que salen del mismo punto."),
            ],
            1 => {
                let s = est.t(1);
                let ds = self.det_en(s);
                let mut l = vec![
                    titulo("2 · El determinante es el factor de área", est),
                    normal("M = [a b] lleva el cuadrado unitario (área 1) al paralelogramo"),
                    normal(format!(
                        "Camino (1 − s)I + sM:   s = {}    área con signo = {}",
                        num(s, 2),
                        num(ds, 2)
                    )),
                ];
                if let Some(s0) = self.s_aplastado() {
                    l.push(nota(format!(
                        "En s = {} el área con signo es 0: el cuadrado se aplasta y se voltea.",
                        num(s0, 3)
                    )));
                }
                l.push(nota(format!(
                    "Signo {}: para ir de a a b se gira {} del reloj.",
                    if self.det() < 0.0 { "−" } else { "+" },
                    if self.det() < 0.0 {
                        "a favor"
                    } else {
                        "en contra"
                    }
                )));
                l
            }
            _ => {
                let av = est.avance;
                let sigma = deslizamiento(av);
                let bs = self.b_deslizado(sigma);
                vec![
                    titulo("3 · Base × altura", est),
                    normal(format!(
                        "b se desliza paralelo a a:   b + {}·a = {}",
                        num(sigma * self.k_rectangulo(), 2),
                        crate::formato::punto(bs)
                    )),
                    normal(format!(
                        "det(a, b + k·a) = det(a, b) + k·det(a, a) = {}   siempre",
                        ent(det2(self.a, bs))
                    )),
                    nota("La cima corre sobre una paralela a la base: la altura no cambia,"),
                    nota("y en el rectángulo se ve que el área es base × altura."),
                ]
            }
        }
    }

    /// Diferencia b' − b cuando ya es rectángulo (para pruebas)
    #[cfg(test)]
    pub fn desliz_total(&self) -> P2 {
        crate::algebra::resta2(self.b_deslizado(1.0), self.b)
    }
}

/// Cuánto se ha deslizado b en la fase 3: va al rectángulo y regresa
/// (0 → 1 en la primera mitad, 1 → 0 en la segunda).
pub fn deslizamiento(avance: f64) -> f64 {
    use crate::estilo::suave;
    if avance < 0.5 {
        suave(2.0 * avance / 0.85)
    } else {
        suave((2.0 - 2.0 * avance) / 0.85)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::algebra::resta2;

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    /// Resuelto a mano: det = −40 − 4 = −44, área 44
    #[test]
    fn area_44() {
        let p = Area::examen();
        assert!(cerca(p.det(), -44.0));
        assert!(cerca(p.det_en(1.0), -44.0));
        assert!(cerca(p.det_en(0.0), 1.0));
    }

    /// Prueba independiente: el área por base × altura (sin determinante),
    /// midiendo la distancia de b a la recta de a con el pie de la perpendicular.
    #[test]
    fn base_por_altura() {
        let p = Area::examen();
        let h = norma2(resta2(p.b, p.pie(p.b)));
        assert!(cerca(norma2(p.a) * h, 44.0));
    }

    /// Deslizar no cambia el área y el rectángulo sí es rectángulo
    #[test]
    fn deslizar_conserva_el_area() {
        let p = Area::examen();
        for i in 0..=10 {
            let bs = p.b_deslizado(i as f64 / 10.0);
            assert!(cerca(det2(p.a, bs), p.det()));
        }
        assert!(cerca(punto2(p.a, p.b_deslizado(1.0)), 0.0));
        // lo que se deslizó es paralelo a a
        assert!(cerca(det2(p.a, p.desliz_total()), 0.0));
    }

    /// El cuadrado se aplasta en s = (1 + √185)/92 (de 1 + s − 46s² = 0)
    #[test]
    fn se_aplasta() {
        let p = Area::examen();
        let s0 = p.s_aplastado().unwrap();
        assert!(cerca(s0, (1.0 + 185f64.sqrt()) / 92.0));
        assert!(p.det_en(s0).abs() < 1e-9);
    }
}
