//! # Problema 6 · Rotar θ = π/3 la hipérbola  x²/9 − y²/4 = 1
//!
//! Se gira la CURVA (junto con sus ejes) 60° en contra del reloj.  Un punto
//! (x, y) está en la curva girada si al regresarlo −θ cae en la original:
//!     x' =  x cos θ + y sen θ = (x + √3 y)/2
//!     y' = −x sen θ + y cos θ = (−√3 x + y)/2
//!     x'²/9 − y'²/4 = 1    ⟹    23x² − 26√3 xy − 3y² + 144 = 0
//!
//! Lo que gira, gira igual: vértices (±3, 0) → ±(3/2, 3√3/2),
//! focos (±√13, 0) → ±(√13/2, √39/2),
//! asíntotas 2x' ± 3y' = 0 → (2 − 3√3)x + (3 + 2√3)y = 0  y
//!                           (2 + 3√3)x + (2√3 − 3)y = 0.
//!
//! Colores que pide el examen: antes de rotar, ejes negros y cónica azul;
//! después, ejes verdes y cónica roja.
//!
//! Fases:  1. la hipérbola original,  2. todo gira π/3,
//!         3. los elementos nuevos,  4. la definición se cumple en la roja.

use crate::conica::{rotar, Canonica, Coeficientes, Definicion, Elementos, Forma, P2};
use crate::estilo::{AZUL, CIAN, DIM, ORO, TEXT};
use crate::formato::{con_raiz3, ecuacion, exacto_o_num, grados, num, punto, Estilo};
use crate::guion::{fase, Estado, Fase};
use crate::recorte::Ventana;
use crate::texto::{linea, normal, nota, titulo, Linea, Renglon};
use std::f64::consts::FRAC_PI_3;

const PUNTOS_CURVA: usize = 1500;
const PUNTOS_RECORRIDO: usize = 600;

pub struct Giro {
    /// x²/9 − y²/4 = 1  escrita como  4x² − 9y² − 36 = 0
    pub original: Coeficientes,
    pub theta: f64,
    /// La curva original y la girada, cada una con su forma canónica
    pub k0: Canonica,
    pub k1: Canonica,
    pub el0: Elementos,
    pub el1: Elementos,
    pub ramas0: Vec<Vec<P2>>,
    pub recorrido: Vec<Vec<P2>>,
    pub ventana: Ventana,
}

impl Giro {
    pub fn examen() -> Giro {
        let original = Coeficientes {
            a: 4.0,
            b: 0.0,
            c: -9.0,
            d: 0.0,
            e: 0.0,
            f: -36.0,
        };
        let theta = FRAC_PI_3;
        let ventana = Ventana {
            x: (-7.5, 7.5),
            y: (-7.5, 7.5),
        };
        let k0 = Canonica::de(original);
        let k1 = Canonica::de(girada(&original, theta));
        let alcance = 3.0 * ventana.alcance((0.0, 0.0));
        Giro {
            ramas0: k0.ramas(alcance, PUNTOS_CURVA),
            recorrido: k1.ramas(0.92 * ventana.holgura((0.0, 0.0)), PUNTOS_RECORRIDO),
            el0: k0.elementos(),
            el1: k1.elementos(),
            k0,
            k1,
            original,
            theta,
            ventana,
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![
            fase("Original", 44),
            fase("Rotar π/3", 96),
            fase("Elementos", 52),
            fase("Definición", 84),
        ]
    }

    /// Ángulo girado en este cuadro
    pub fn phi(&self, est: &Estado) -> f64 {
        self.theta * est.t(1)
    }

    /// Ecuación de la curva girada φ, multiplicada por −4 para que al final
    /// queden enteros (23x² − 26√3 xy − 3y² + 144 = 0)
    pub fn ecuacion_en(&self, phi: f64) -> Coeficientes {
        let g = girada(&self.original, phi);
        let k = -4.0;
        Coeficientes {
            a: k * g.a,
            b: k * g.b,
            c: k * g.c,
            d: k * g.d,
            e: k * g.e,
            f: k * g.f,
        }
    }

    pub fn punto_p(&self, s: f64) -> (P2, Vec<Vec<P2>>) {
        let total: usize = self.recorrido.iter().map(Vec::len).sum();
        let mut falta = ((total - 1) as f64 * s.clamp(0.0, 1.0)).round() as usize;
        let mut estela = Vec::new();
        for rama in &self.recorrido {
            if falta < rama.len() {
                estela.push(rama[..=falta].to_vec());
                return (rama[falta], estela);
            }
            estela.push(rama.clone());
            falta -= rama.len();
        }
        unreachable!("s está en [0, 1]")
    }

    /// "(2 − 3√3)x + (3 + 2√3)y = 0": asíntota de la curva girada, exacta.
    /// La original  X/a = ±Y/b  tiene normal (b, ∓a); la normal gira θ.
    pub fn asintotas_exactas(&self) -> Vec<String> {
        let (a, b) = self.semiejes();
        [1.0, -1.0]
            .iter()
            .map(|s| {
                let n = rotar((b, -s * a), self.theta);
                // Se escala para que los coeficientes salgan  p + q√3  enteros
                for k in 1..=6 {
                    let (x, y) = (k as f64 * n.0, k as f64 * n.1);
                    if let (Some(px), Some(py)) = (con_raiz3(x), con_raiz3(y)) {
                        let par = |t: String| {
                            if t.contains(' ') {
                                format!("({t})")
                            } else {
                                t
                            }
                        };
                        return format!("{}x + {}y = 0", par(px), par(py)).replace("+ −", "− ");
                    }
                }
                format!("y = {}x", num(-n.0 / n.1, 3))
            })
            .collect()
    }

    /// Semiejes (a, b) de la hipérbola original
    pub fn semiejes(&self) -> (f64, f64) {
        match self.k0.forma {
            Forma::Hiperbola { a, b } => (a, b),
            _ => unreachable!("el problema 6 es una hipérbola"),
        }
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 6 · Rotar la hipérbola θ = π/3".into(),
            "x²/9 − y²/4 = 1      antes: ejes negros y cónica azul  ·  después: ejes verdes y cónica roja".into(),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let phi = self.phi(est);
        let viva = self.ecuacion_en(phi);
        let fin = self.ecuacion_en(self.theta);
        let disc = fin.discriminante();
        let (a, b) = self.semiejes();
        vec![
            Renglon::nuevo(18, est.tramo(0, 0.0, 0.4))
                .texto(0, "Original:", DIM)
                .fuerte(
                    96,
                    format!(
                        "x²/{} − y²/{} = 1",
                        exacto_o_num(a * a),
                        exacto_o_num(b * b)
                    ),
                    AZUL,
                )
                .texto(
                    300,
                    format!("a = {},  b = {}", exacto_o_num(a), exacto_o_num(b)),
                    DIM,
                ),
            Renglon::nuevo(15, est.tramo(0, 0.5, 1.0)).texto(
                0,
                "(x, y) está en la girada si al girarlo −θ cae en la original:",
                DIM,
            ),
            Renglon::nuevo(18, est.tramo(1, 0.0, 0.15))
                .texto(0, "x' =  x cos θ + y sen θ", TEXT)
                .texto(250, "= (x + √3 y)/2", CIAN),
            Renglon::nuevo(18, est.tramo(1, 0.05, 0.2))
                .texto(0, "y' = −x sen θ + y cos θ", TEXT)
                .texto(250, "= (−√3 x + y)/2", CIAN),
            Renglon::nuevo(18, est.tramo(1, 0.1, 0.25))
                .texto(0, "x'²/9 − y'²/4 = 1", TEXT)
                .texto(250, format!("con  φ = {}", grados(phi)), DIM),
            Renglon::nuevo(16, est.tramo(1, 0.15, 0.3)).texto(
                0,
                ecuacion(&viva, ("x", "y"), Estilo::Vivo),
                TEXT,
            ),
            Renglon::nuevo(21, est.tramo(1, 0.85, 1.0)).fuerte(
                0,
                ecuacion(&fin, ("x", "y"), Estilo::Exacto),
                ORO,
            ),
            Renglon::nuevo(16, est.tramo(2, 0.0, 0.3)).texto(
                0,
                format!(
                    "B² − 4AC = {} > 0: sigue siendo hipérbola,  e = {}",
                    num(disc, 0),
                    exacto_o_num(self.k1.forma.excentricidad())
                ),
                DIM,
            ),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        let par = |ps: &[P2]| {
            format!(
                "({}, {})  y  ({}, {})",
                exacto_o_num(ps[1].0),
                exacto_o_num(ps[1].1),
                exacto_o_num(ps[0].0),
                exacto_o_num(ps[0].1)
            )
        };
        let (a, b) = self.semiejes();
        match est.fase {
            0 => vec![
                titulo("1 · La hipérbola original (azul)", est),
                normal(format!(
                    "a = {},  b = {},  c = √(a² + b²) = {}",
                    exacto_o_num(a),
                    exacto_o_num(b),
                    exacto_o_num(a.hypot(b))
                )),
                normal(format!(
                    "Vértices (±{}, 0)    Focos (±{}, 0)",
                    exacto_o_num(a),
                    exacto_o_num(a.hypot(b))
                )),
                normal(format!(
                    "Asíntotas  y = ±({}/{})x",
                    exacto_o_num(b),
                    exacto_o_num(a)
                )),
                nota("Ejes x, y en negro (con un halo para que se vean en el fondo oscuro)."),
            ],
            1 => {
                let phi = self.phi(est);
                let v = rotar(self.el0.vertices[1], phi);
                vec![
                    titulo("2 · Todo gira junto", est),
                    normal(format!("φ = {}  →  θ = 60°", grados(phi))),
                    normal(format!("El vértice (3, 0) va en {}", punto(v))),
                    nota("Los ejes de la curva (x', y') pasan de negro a verde,"),
                    nota("la curva de azul a rojo. Su forma no cambia: solo gira."),
                ]
            }
            2 => {
                let asin = self.asintotas_exactas();
                vec![
                    titulo("3 · Los elementos nuevos (rojo)", est),
                    linea(
                        format!("Vértices  {}", par(&self.el1.vertices)),
                        16,
                        TEXT,
                        false,
                    ),
                    linea(format!("Focos  {}", par(&self.el1.focos)), 16, TEXT, false),
                    linea(format!("Asíntota  {}", asin[0]), 16, CIAN, false),
                    linea(format!("Asíntota  {}", asin[1]), 16, CIAN, false),
                ]
            }
            _ => {
                let p = self.punto_p(est.avance).0;
                let medida = match self.k1.definicion(p) {
                    Definicion::DiferenciaFocal { pf1, pf2 } => format!(
                        "|PF1 − PF2| = |{} − {}| = {} = 2a",
                        num(pf1, 2),
                        num(pf2, 2),
                        num((pf1 - pf2).abs(), 3)
                    ),
                    _ => unreachable!("es hipérbola"),
                };
                vec![
                    titulo("4 · La definición se cumple en la roja", est),
                    linea(medida, 20, CIAN, true),
                    normal("Girar no cambia distancias: 2a = 6 sigue igual."),
                    nota(format!("P = {}", punto(p))),
                ]
            }
        }
    }
}

/// Ecuación de la curva girada φ en contra del reloj.  (x, y) está en la
/// girada  ⇔  rotar((x, y), −φ) está en la original; `Coeficientes::girar(ψ)`
/// sustituye  x = x' cos ψ − y' sen ψ, ...  así que basta ψ = −φ.
pub fn girada(original: &Coeficientes, phi: f64) -> Coeficientes {
    original.girar(-phi)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    /// Resuelto a mano: 23x² − 26√3 xy − 3y² + 144 = 0
    #[test]
    fn ecuacion_girada() {
        let g = Giro::examen();
        let k = g.ecuacion_en(g.theta);
        assert!(cerca(k.a, 23.0));
        assert!(cerca(k.b, -26.0 * 3f64.sqrt()));
        assert!(cerca(k.c, -3.0));
        assert!(cerca(k.f, 144.0));
        assert_eq!(
            ecuacion(&k, ("x", "y"), Estilo::Exacto),
            "23x² − 26√3 xy − 3y² + 144 = 0"
        );
    }

    /// Prueba independiente: girar a mano los vértices y focos originales
    /// da lo mismo que leer la ecuación NUEVA con conica.rs (otro camino:
    /// ángulo de giro, completar cuadrados...).
    #[test]
    fn elementos_girados_coinciden() {
        let g = Giro::examen();
        for (orig, nuevos) in [
            (&g.el0.vertices, &g.el1.vertices),
            (&g.el0.focos, &g.el1.focos),
        ] {
            for p in orig {
                let q = rotar(*p, g.theta);
                assert!(
                    nuevos.iter().any(|r| cerca(r.0, q.0) && cerca(r.1, q.1)),
                    "{q:?} no está en {nuevos:?}"
                );
            }
        }
        assert!(cerca(g.el1.vertices[1].0.abs(), 1.5));
        assert!(cerca(g.el1.focos[1].1.abs(), 39f64.sqrt() / 2.0));
    }

    /// Cada punto girado de la original cumple la ecuación girada
    #[test]
    fn la_curva_girada_cumple_la_ecuacion() {
        let g = Giro::examen();
        let k = g.ecuacion_en(g.theta);
        for rama in &g.ramas0 {
            for p in rama.iter().step_by(25) {
                let q = rotar(*p, g.theta);
                let escala = 1.0 + q.0 * q.0 + q.1 * q.1;
                assert!(k.evaluar(q).abs() < 1e-8 * 100.0 * escala);
            }
        }
    }

    /// Asíntotas exactas: resueltas a mano
    #[test]
    fn asintotas() {
        let g = Giro::examen();
        let a = g.asintotas_exactas();
        assert!(
            a.contains(&"(2 − 3√3)x + (3 + 2√3)y = 0".to_string()),
            "{a:?}"
        );
        assert!(
            a.contains(&"(2 + 3√3)x + (2√3 − 3)y = 0".to_string()),
            "{a:?}"
        );
    }
}
