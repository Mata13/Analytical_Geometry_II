//! # Problema 2 · Rectas: ecuación vectorial, paramétrica y general
//!
//! a) Pasa por P₀ = (3, −1) y es ortogonal a n = (2, 1):
//!      dirección d = (−1, 2)  (n girado 90°, así n · d = 0)
//!      vectorial   (x, y) = (3, −1) + t(−1, 2)
//!      paramétrica x = 3 − t,  y = −1 + 2t
//!      general     2(x − 3) + 1(y + 1) = 0   ⟹   2x + y − 5 = 0
//!
//! b) Pasa por P₀ = (4, 5) y es paralela a d = (−3, 4):
//!      normal n = (4, 3)  (d girado −90°)
//!      vectorial   (x, y) = (4, 5) + t(−3, 4)
//!      paramétrica x = 4 − 3t,  y = 5 + 4t
//!      general     4(x − 4) + 3(y − 5) = 0   ⟹   4x + 3y − 31 = 0
//!
//! Fases:  1. los datos (P₀ y el vector dado; se deduce el otro),
//!         2. X(t) = P₀ + t·d recorre la recta (vectorial y paramétrica),
//!         3. n · X = c son rectas paralelas; la de c = n · P₀ es la nuestra.

use crate::algebra::{escala2, norma2, perp, punto2, resta2, suma2};
use crate::conica::P2;
use crate::estilo::{CIAN, DIM, ORO, TEXT, VERDE};
use crate::formato::{corto, lineal, menos, num, punto, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::recorte::Ventana;
use crate::texto::{normal, nota, titulo, Linea, Renglon};

/// Qué vector da el enunciado
#[derive(Clone, Copy, PartialEq)]
pub enum Dado {
    /// "ortogonal a": el vector es normal a la recta
    Normal,
    /// "paralela a": el vector es la dirección de la recta
    Direccion,
}

pub struct Recta {
    pub inciso: char,
    pub p0: P2,
    pub dado: Dado,
    /// La dirección d y la normal n (una dada, la otra deducida)
    pub d: P2,
    pub n: P2,
    pub ventana: Ventana,
}

impl Recta {
    pub fn nueva(inciso: char, p0: P2, dado: Dado, vector: P2, ventana: Ventana) -> Recta {
        let (d, n) = match dado {
            // d = n girado +90°: (n₁, n₂) → (−n₂, n₁)
            Dado::Normal => (perp(vector), vector),
            // n = d girado −90°: (d₁, d₂) → (d₂, −d₁)
            Dado::Direccion => (vector, (vector.1, -vector.0)),
        };
        assert!(
            punto2(d, n).abs() < 1e-12,
            "d y n deben ser perpendiculares"
        );
        Recta {
            inciso,
            p0,
            dado,
            d,
            n,
            ventana,
        }
    }

    pub fn examen() -> [Recta; 2] {
        [
            Recta::nueva(
                'a',
                (3.0, -1.0),
                Dado::Normal,
                (2.0, 1.0),
                Ventana {
                    x: (-3.0, 7.0),
                    y: (-3.6, 6.6),
                },
            ),
            Recta::nueva(
                'b',
                (4.0, 5.0),
                Dado::Direccion,
                (-3.0, 4.0),
                Ventana {
                    x: (-1.6, 9.6),
                    y: (-1.2, 10.4),
                },
            ),
        ]
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![
            fase("Datos", 44),
            fase("Vectorial", 84),
            fase("General", 88),
        ]
    }

    /// c = n · P₀:  la general es  n₁x + n₂y − c = 0
    pub fn c(&self) -> f64 {
        punto2(self.n, self.p0)
    }

    /// Punto de la recta para el parámetro t
    pub fn x_de(&self, t: f64) -> P2 {
        suma2(self.p0, escala2(t, self.d))
    }

    /// Valores de t con los que la recta cruza el 90 % de la ventana
    pub fn rango_t(&self) -> (f64, f64) {
        let r = crate::conica::Recta {
            punto: self.p0,
            dir: escala2(1.0 / norma2(self.d), self.d),
        };
        let v = self.ventana;
        let (a, b) = v.recta(&r).expect("la recta cruza la ventana");
        let t = |q: P2| punto2(resta2(q, self.p0), self.d) / punto2(self.d, self.d);
        let (ta, tb) = (t(a), t(b));
        let (lo, hi) = (ta.min(tb), ta.max(tb));
        let m = 0.06 * (hi - lo);
        (lo + m, hi - m)
    }

    pub fn general(&self) -> String {
        format!(
            "{} = 0",
            lineal(&[(self.n.0, "x"), (self.n.1, "y"), (-self.c(), "")])
        )
    }

    pub fn vectorial(&self) -> String {
        format!(
            "(x, y) = {} + t{}",
            vec_corto(&[self.p0.0, self.p0.1]),
            vec_corto(&[self.d.0, self.d.1])
        )
    }

    pub fn parametrica(&self) -> String {
        format!(
            "x = {},   y = {}",
            lineal(&[(self.p0.0, ""), (self.d.0, "t")]),
            lineal(&[(self.p0.1, ""), (self.d.1, "t")])
        )
    }

    pub fn punto_normal(&self) -> String {
        format!(
            "{}({}) + {}({}) = 0",
            corto(self.n.0, 3),
            menos("x", self.p0.0),
            corto(self.n.1, 3),
            menos("y", self.p0.1)
        )
        .replace("+ −", "− ")
    }

    pub fn cabecera(&self) -> (String, String) {
        let p0 = vec_corto(&[self.p0.0, self.p0.1]);
        let sub = match self.dado {
            Dado::Normal => format!(
                "La recta que pasa por {p0} ortogonal a {}",
                vec_corto(&[self.n.0, self.n.1])
            ),
            Dado::Direccion => format!(
                "La recta que pasa por {p0} paralela a {}",
                vec_corto(&[self.d.0, self.d.1])
            ),
        };
        (
            format!(
                "Parcial 1 · Problema 2 {}) · Ecuaciones de la recta",
                self.inciso
            ),
            sub,
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (d, n) = (self.d, self.n);
        let dv = vec_corto(&[d.0, d.1]);
        let nv = vec_corto(&[n.0, n.1]);
        let (dado, deducido) = match self.dado {
            Dado::Normal => (
                format!("normal  n = {nv}  (dado)"),
                format!("dirección  d = {dv}"),
            ),
            Dado::Direccion => (
                format!("dirección  d = {dv}  (dado)"),
                format!("normal  n = {nv}"),
            ),
        };
        let ent = |x: f64| corto(x, 3);
        vec![
            Renglon::nuevo(18, est.tramo(0, 0.0, 0.4))
                .texto(
                    0,
                    format!("P₀ = {}", vec_corto(&[self.p0.0, self.p0.1])).replace('₀', "0"),
                    TEXT,
                )
                .texto(150, dado, CIAN),
            Renglon::nuevo(18, est.tramo(0, 0.5, 1.0)).texto(
                0,
                format!(
                    "{deducido}  porque  n · d = ({})({}) + ({})({}) = 0",
                    ent(n.0),
                    ent(d.0),
                    ent(n.1),
                    ent(d.1)
                ),
                VERDE,
            ),
            Renglon::nuevo(18, est.tramo(1, 0.0, 0.3))
                .texto(0, "Vectorial:", DIM)
                .fuerte(118, self.vectorial(), ORO),
            Renglon::nuevo(18, est.tramo(1, 0.3, 0.6))
                .texto(0, "Paramétrica:", DIM)
                .fuerte(118, self.parametrica(), ORO),
            Renglon::nuevo(18, est.tramo(2, 0.0, 0.35))
                .texto(0, "n · (X − P0) = 0:", DIM)
                .texto(160, self.punto_normal(), TEXT),
            Renglon::nuevo(22, est.tramo(2, 0.45, 0.8))
                .texto(0, "General:", DIM)
                .fuerte(118, self.general(), ORO),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · Los datos", est),
                normal(match self.dado {
                    Dado::Normal => "\"Ortogonal a n\": n es perpendicular a la recta.",
                    Dado::Direccion => "\"Paralela a d\": d apunta a lo largo de la recta.",
                }),
                normal("El otro vector sale de girar 90°:  (a, b) → (−b, a)."),
                nota("Con un punto y una dirección la recta queda determinada."),
            ],
            1 => {
                let (t0, t1) = self.rango_t();
                let t = t0 + (t1 - t0) * est.t(1);
                vec![
                    titulo("2 · X(t) = P0 + t·d recorre la recta", est),
                    normal(format!("t = {}    X = {}", num(t, 2), punto(self.x_de(t)))),
                    normal(format!("Vectorial:  {}", self.vectorial())),
                    nota("Cada valor de t da un punto; con todos los t se dibuja la recta."),
                    nota("Separando las coordenadas sale la paramétrica."),
                ]
            }
            _ => {
                let c = self.c();
                let ci = self.c_barrido(est.t(2));
                vec![
                    titulo("3 · La ecuación general:  n · X = c", est),
                    normal(format!(
                        "{} = c  con  c = {}",
                        lineal(&[(self.n.0, "x"), (self.n.1, "y")]),
                        num(ci, 2)
                    )),
                    normal(format!("Pasa por P0 cuando  c = n · P0 = {}", corto(c, 3))),
                    nota("Cambiar c mueve la recta sin girarla: todas son paralelas,"),
                    nota("todas perpendiculares a n."),
                ]
            }
        }
    }

    /// Valor de c durante el barrido de la fase 3: de c − 3|n|²... a c
    pub fn c_barrido(&self, s: f64) -> f64 {
        let c = self.c();
        let ancho = 1.6 * punto2(self.n, self.n);
        c - ancho * (1.0 - s)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelto a mano: 2x + y − 5 = 0  y  4x + 3y − 31 = 0
    #[test]
    fn generales() {
        let [a, b] = Recta::examen();
        assert_eq!(a.general(), "2x + y − 5 = 0");
        assert_eq!(b.general(), "4x + 3y − 31 = 0");
        assert_eq!(a.parametrica(), "x = 3 − t,   y = −1 + 2t");
        assert_eq!(b.parametrica(), "x = 4 − 3t,   y = 5 + 4t");
        assert_eq!(a.punto_normal(), "2(x − 3) + 1(y + 1) = 0");
        assert_eq!(b.punto_normal(), "4(x − 4) + 3(y − 5) = 0");
    }

    /// Prueba independiente: cada punto de la paramétrica cumple la general
    /// y P₀ + d·t es ortogonal a n (inciso a) / paralelo a d (inciso b).
    #[test]
    fn la_parametrica_cumple_la_general() {
        for r in Recta::examen() {
            for i in -20..=20 {
                let (x, y) = r.x_de(i as f64 * 0.37);
                assert!((r.n.0 * x + r.n.1 * y - r.c()).abs() < 1e-9);
            }
        }
        let [a, b] = Recta::examen();
        assert!(punto2(a.d, (2.0, 1.0)).abs() < 1e-12);
        assert!(crate::algebra::det2(b.d, (-3.0, 4.0)).abs() < 1e-12);
    }
}
