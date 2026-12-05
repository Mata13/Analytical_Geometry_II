//! # Problema 5 · Traslación de ejes: llevar la ecuación a su forma canónica
//!
//! a) 4x² + 2y² − 16x + 8y − 11 = 0
//!      4(x² − 4x) + 2(y² + 4y) = 11
//!      4(x − 2)² + 2(y + 2)² = 11 + 16 + 8 = 35
//!      X = x − 2,  Y = y + 2:    X²/(35/4) + Y²/(35/2) = 1     elipse vertical
//!
//! b) 3x² − 5y² − 12x + 10y − 1 = 0
//!      3(x² − 4x) − 5(y² − 2y) = 1
//!      3(x − 2)² − 5(y − 1)² = 1 + 12 − 5 = 8
//!      X = x − 2,  Y = y − 1:    X²/(8/3) − Y²/(8/5) = 1       hipérbola horizontal
//!
//! No hay término xy (B = 0), así que no hace falta girar: el motor de
//! `tarea6_animacion` (conica.rs) se salta la fase del giro.
//! Fases:  1. el origen viaja al centro,  2. puntos notables,
//!         3. un punto P recorre la curva y comprueba su definición.

use crate::conica::{Canonica, Coeficientes, Definicion, Elementos, Forma, P2};
use crate::estilo::{CIAN, DIM, ORO, TEXT};
use crate::formato::{ecuacion, exacto_o_num, fraccion, menos, num, punto, Estilo};
use crate::guion::{fase, Estado, Fase};
use crate::notables::{grupos, Grupo, GRUPOS};
use crate::recorte::Ventana;
use crate::texto::{linea, normal, nota, titulo, Linea, Renglon};
use plotters::style::Color;

const PUNTOS_CURVA: usize = 1500;
const PUNTOS_RECORRIDO: usize = 600;

/// Fracción n/d (sin reducir; se reduce al escribirla)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q(pub i64, pub i64);

impl Q {
    pub fn mas(self, o: Q) -> Q {
        Q(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
    pub fn entre(self, o: Q) -> Q {
        Q(self.0 * o.1, self.1 * o.0)
    }
    pub fn valor(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
    pub fn texto(self) -> String {
        fraccion(self.0, self.1)
    }
    /// Como denominador: entre paréntesis si es fracción, "(35/4)"
    pub fn denominador(self) -> String {
        let t = self.texto();
        if t.contains('/') {
            format!("({t})")
        } else {
            t
        }
    }
}

pub struct Traslacion {
    pub inciso: char,
    /// Coeficientes enteros A, C, D, E, F (B = 0)
    pub abcdef: [i64; 6],
    pub k: Canonica,
    pub el: Elementos,
    pub grupos: [Grupo; GRUPOS],
    pub ventana: Ventana,
    pub ramas: Vec<Vec<P2>>,
    pub recorrido: Vec<Vec<P2>>,
}

impl Traslacion {
    pub fn nueva(inciso: char, abcdef: [i64; 6], ventana: Ventana) -> Traslacion {
        assert_eq!(abcdef[1], 0, "el problema 5 es solo traslación (B = 0)");
        let [a, b, c, d, e, f] = abcdef.map(|x| x as f64);
        let k = Canonica::de(Coeficientes { a, b, c, d, e, f });
        assert!(
            ventana.holgura(k.origen) > 0.0,
            "La ventana del inciso {inciso} no contiene al centro {:?}",
            k.origen
        );
        let ramas = k.ramas(3.0 * ventana.alcance(k.origen), PUNTOS_CURVA);
        let recorrido = match k.forma {
            Forma::Circulo { .. } | Forma::Elipse { .. } => k.ramas(1.0, PUNTOS_RECORRIDO),
            _ => k.ramas(0.9 * ventana.holgura(k.origen), PUNTOS_RECORRIDO),
        };
        let el = k.elementos();
        Traslacion {
            inciso,
            abcdef,
            grupos: grupos(&k, &el),
            el,
            k,
            ventana,
            ramas,
            recorrido,
        }
    }

    pub fn examen() -> [Traslacion; 2] {
        [
            Traslacion::nueva(
                'a',
                [4, 0, 2, -16, 8, -11],
                Ventana {
                    x: (-3.0, 7.0),
                    y: (-7.4, 3.4),
                },
            ),
            Traslacion::nueva(
                'b',
                [3, 0, -5, -12, 10, -1],
                Ventana {
                    x: (-4.4, 8.4),
                    y: (-4.2, 6.2),
                },
            ),
        ]
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![
            fase("Traslado", 44),
            fase("Elementos", 46),
            fase("Definición", 84),
        ]
    }

    /// Origen de los ejes X, Y en el cuadro actual
    pub fn origen(&self, est: &Estado) -> P2 {
        let s = est.t(0);
        (self.k.origen.0 * s, self.k.origen.1 * s)
    }

    /// Transparencia del grupo de puntos notables `i` (van apareciendo)
    pub fn aparicion(&self, est: &Estado, i: usize) -> f64 {
        let n = self.grupos.len() as f64;
        match est.fase {
            0 => 0.0,
            1 => crate::estilo::suave((est.avance - i as f64 / n) * n * 0.8),
            _ => 1.0,
        }
    }

    /// Posición de P (fracción s del recorrido) y lo que ya dejó atrás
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
        unreachable!("s está en [0, 1], así que P siempre cae en alguna rama")
    }

    // ---------------------------------------------- completar cuadrados

    /// h = −D/(2A),  k = −E/(2C)
    pub fn centro(&self) -> (Q, Q) {
        let [a, _, c, d, e, _] = self.abcdef;
        (Q(-d, 2 * a), Q(-e, 2 * c))
    }

    /// Lo que se suma a cada lado al completar: D²/(4A) y E²/(4C)
    pub fn sumandos(&self) -> (Q, Q) {
        let [a, _, c, d, e, _] = self.abcdef;
        (Q(d * d, 4 * a), Q(e * e, 4 * c))
    }

    /// R = −F + D²/(4A) + E²/(4C):   A(x − h)² + C(y − k)² = R
    pub fn r(&self) -> Q {
        let (sx, sy) = self.sumandos();
        Q(-self.abcdef[5], 1).mas(sx).mas(sy)
    }

    /// Denominadores de la forma canónica: R/A bajo X², R/C bajo Y²
    pub fn denominadores(&self) -> (Q, Q) {
        let r = self.r();
        (r.entre(Q(self.abcdef[0], 1)), r.entre(Q(self.abcdef[2], 1)))
    }

    /// "X²/(35/4) + Y²/(35/2) = 1" con las variables dadas
    pub fn canonica(&self, x: &str, y: &str) -> String {
        let (px, py) = self.denominadores();
        let termino = |v: &str, q: Q| format!("{v}²/{}", Q(q.0.abs(), q.1.abs()).denominador());
        let (tx, ty) = (termino(x, px), termino(y, py));
        match (px.valor() > 0.0, py.valor() > 0.0) {
            (true, true) => format!("{tx} + {ty} = 1"),
            (true, false) => format!("{tx} − {ty} = 1"),
            (false, true) => format!("{ty} − {tx} = 1"),
            (false, false) => "sin puntos reales".into(),
        }
    }

    /// (a², b², c²) de la forma canónica, como fracciones
    pub fn semiejes(&self) -> (Q, Q, Q) {
        let (px, py) = self.denominadores();
        let abs = |q: Q| Q(q.0.abs(), q.1.abs());
        match self.k.forma {
            Forma::Elipse { .. } | Forma::Circulo { .. } => {
                let (a2, b2) = if px.valor() >= py.valor() {
                    (px, py)
                } else {
                    (py, px)
                };
                (a2, b2, a2.mas(Q(-b2.0, b2.1)))
            }
            _ => {
                let (a2, b2) = if px.valor() > 0.0 {
                    (px, abs(py))
                } else {
                    (py, abs(px))
                };
                (a2, b2, a2.mas(b2))
            }
        }
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            format!(
                "Parcial 1 · Problema 5 {}) · Traslación de ejes · {}",
                self.inciso,
                self.k.forma.nombre()
            ),
            format!(
                "{}        B = 0: no hay que girar",
                ecuacion(&self.k.original, ("x", "y"), Estilo::Exacto)
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let [a, _, c, d, e, f] = self.abcdef;
        let (h, k) = self.centro();
        let (sx, sy) = self.sumandos();
        let r = self.r();
        // "x² − 4x":  x² + (D/A)x
        let incompleto = |v: &str, n: i64, m: i64| {
            let q = fraccion(n.abs(), m.abs());
            let q = if q == "1" { String::new() } else { q };
            let signo = if n * m < 0 { "−" } else { "+" };
            format!("{v}² {signo} {q}{v}")
        };
        let coef = |x: i64| x.to_string().replace('-', "−");
        let sumar = |q: Q| {
            let t = q.texto();
            if let Some(t) = t.strip_prefix('−') {
                format!(" − {t}")
            } else {
                format!(" + {t}")
            }
        };
        let (a2, b2, c2) = self.semiejes();
        let es_elipse = !matches!(self.k.forma, Forma::Hiperbola { .. });
        let x_m = menos("x", h.valor());
        let y_m = menos("y", k.valor());
        vec![
            Renglon::nuevo(17, est.tramo(0, 0.0, 0.2)).texto(
                0,
                format!(
                    "{}({}) {} {}({}) = {}",
                    coef(a),
                    incompleto("x", d, a),
                    if c < 0 { "−" } else { "+" },
                    c.abs(),
                    incompleto("y", e, c),
                    coef(-f)
                ),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(0, 0.2, 0.45)).texto(
                0,
                format!(
                    "{}({x_m})² {} {}({y_m})² = {}{}{} = {}",
                    coef(a),
                    if c < 0 { "−" } else { "+" },
                    c.abs(),
                    coef(-f),
                    sumar(sx),
                    sumar(sy),
                    r.texto()
                ),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(0, 0.45, 0.7)).texto(
                0,
                format!(
                    "Dividiendo entre {}:    {}",
                    r.texto(),
                    self.canonica(&format!("({x_m})"), &format!("({y_m})"))
                ),
                TEXT,
            ),
            Renglon::nuevo(18, est.tramo(0, 0.7, 1.0))
                .texto(0, format!("X = {x_m},   Y = {y_m}"), CIAN)
                .texto(250, format!("centro  ({}, {})", h.texto(), k.texto()), CIAN),
            Renglon::nuevo(22, est.tramo(0, 0.85, 1.0)).fuerte(0, self.canonica("X", "Y"), ORO),
            Renglon::nuevo(17, est.tramo(1, 0.0, 0.3)).texto(
                0,
                format!(
                    "a² = {}    b² = {}    c² = a² {} b² = {}",
                    a2.texto(),
                    b2.texto(),
                    if es_elipse { "−" } else { "+" },
                    c2.texto()
                ),
                DIM,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.3, 0.6)).texto(
                0,
                format!(
                    "a = {}    b = {}    c = {}    e = c/a = {}",
                    exacto_o_num(a2.valor().sqrt()),
                    exacto_o_num(b2.valor().sqrt()),
                    exacto_o_num(c2.valor().sqrt()),
                    exacto_o_num(c2.valor().sqrt() / a2.valor().sqrt())
                ),
                DIM,
            ),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · Trasladar el origen al centro", est),
                normal("Completando cuadrados, el centro queda a la vista."),
                linea(format!("O' = {}", punto(self.k.origen)), 18, CIAN, true),
                nota(format!(
                    "Origen de los ejes X, Y ahora en {}",
                    punto(self.origen(est))
                )),
                nota("La curva NO se mueve: se mueven los ejes."),
            ],
            1 => {
                let mut l = vec![titulo(
                    format!(
                        "2 · Puntos notables     e = {}",
                        num(self.k.forma.excentricidad(), 3)
                    ),
                    est,
                )];
                for (i, g) in self.grupos.iter().enumerate() {
                    let alfa = self.aparicion(est, i);
                    for t in &g.texto {
                        l.push(linea(t.clone(), 16, TEXT.mix(alfa), false));
                    }
                }
                l
            }
            _ => {
                let p = self.punto_p(est.avance).0;
                let (medida, frase) = match self.k.definicion(p) {
                    Definicion::SumaFocal { pf1, pf2 } => (
                        format!(
                            "PF1 + PF2 = {} + {} = {} = 2a",
                            num(pf1, 2),
                            num(pf2, 2),
                            num(pf1 + pf2, 3)
                        ),
                        "La suma de distancias a los focos es constante",
                    ),
                    Definicion::DiferenciaFocal { pf1, pf2 } => (
                        format!(
                            "|PF1 − PF2| = |{} − {}| = {} = 2a",
                            num(pf1, 2),
                            num(pf2, 2),
                            num((pf1 - pf2).abs(), 3)
                        ),
                        "La diferencia de distancias a los focos es constante",
                    ),
                    Definicion::Radio { pc } => (
                        format!("PC = {} = r", num(pc, 3)),
                        "Todos los puntos están a la misma distancia del centro",
                    ),
                    Definicion::FocoDirectriz { pf, pd, .. } => (
                        format!("PF = {}     PD = {}", num(pf, 3), num(pd, 3)),
                        "Cada punto está igual de lejos del foco y de la directriz",
                    ),
                };
                vec![
                    titulo("3 · La definición se cumple", est),
                    linea(medida, 20, CIAN, true),
                    normal(frase),
                    nota(format!("P = {}", punto(p))),
                ]
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// a) resuelto a mano: centro (2, −2), X²/(35/4) + Y²/(35/2) = 1
    #[test]
    fn inciso_a() {
        let [a, _] = Traslacion::examen();
        assert_eq!(a.centro(), (Q(16, 8), Q(-8, 4)));
        assert_eq!(a.r().texto(), "35");
        assert_eq!(a.canonica("X", "Y"), "X²/(35/4) + Y²/(35/2) = 1");
        assert!(matches!(a.k.forma, Forma::Elipse { .. }));
        let (a2, b2, c2) = a.semiejes();
        assert_eq!(
            (a2.texto(), b2.texto(), c2.texto()),
            ("35/2".into(), "35/4".into(), "35/4".into())
        );
    }

    /// b) resuelto a mano: centro (2, 1), X²/(8/3) − Y²/(8/5) = 1
    #[test]
    fn inciso_b() {
        let [_, b] = Traslacion::examen();
        assert_eq!(b.r().texto(), "8");
        assert_eq!(b.canonica("X", "Y"), "X²/(8/3) − Y²/(8/5) = 1");
        assert!(matches!(b.k.forma, Forma::Hiperbola { .. }));
        assert_eq!(b.semiejes().2.texto(), "64/15");
    }

    /// Prueba independiente: el centro de la pizarra (fracciones) es el
    /// mismo que calcula conica.rs (con flotantes, por otro camino), y la
    /// forma canónica evaluada en X = x − h, Y = y − k da la ecuación original
    /// multiplicada por una constante.
    #[test]
    fn pizarra_y_motor_coinciden() {
        for t in Traslacion::examen() {
            let (h, k) = t.centro();
            assert!((h.valor() - t.k.origen.0).abs() < 1e-12);
            assert!((k.valor() - t.k.origen.1).abs() < 1e-12);
            let (px, py) = t.denominadores();
            for rama in &t.ramas {
                for &(x, y) in rama.iter().step_by(50) {
                    let (xx, yy) = (x - h.valor(), y - k.valor());
                    let canon = xx * xx / px.valor() + yy * yy / py.valor();
                    assert!((canon - 1.0).abs() < 1e-8, "canónica = {canon}");
                }
            }
        }
    }
}
