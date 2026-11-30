//! Los puntos notables agrupados en el orden en que van apareciendo (fase 3).
//!
//! El plano dibuja las `marcas` de cada grupo y el panel de texto escribe su
//! `texto`, así los dos aparecen juntos y nunca se desincronizan.

use crate::conica::{Canonica, Elementos, Forma, Recta, P2};
use crate::formato::{num, punto};

/// Siempre hay 4 grupos (algunos pueden ir vacíos, p. ej. en el círculo)
pub const GRUPOS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoPunto {
    Centro,
    Vertice,
    Covertice,
    Foco,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoRecta {
    Eje,
    Asintota,
    Directriz,
}

#[derive(Debug, Clone)]
pub enum Marca {
    Punto {
        p: P2,
        etiqueta: &'static str,
        tipo: TipoPunto,
        /// Dirección (unitaria, en x y) hacia donde se aparta la etiqueta
        lado: P2,
    },
    Recta {
        recta: Recta,
        tipo: TipoRecta,
    },
    /// Segmento del centro a la curva (el radio del círculo)
    Radio {
        centro: P2,
        extremo: P2,
    },
}

#[derive(Debug, Clone, Default)]
pub struct Grupo {
    pub texto: Vec<String>,
    pub marcas: Vec<Marca>,
}

/// "y = 2.00x − 1.50"  (o "x = 3.00" si es vertical)
pub fn ecuacion_recta(r: &Recta) -> String {
    if r.dir.0.abs() < 1e-9 {
        return format!("x = {}", num(r.punto.0, 2));
    }
    let m = r.dir.1 / r.dir.0;
    let b = r.punto.1 - m * r.punto.0;
    let signo = if num(b, 2).starts_with('−') {
        "−"
    } else {
        "+"
    };
    format!("y = {}x {} {}", num(m, 2), signo, num(b.abs(), 2))
}

/// Hacia dónde se aparta la etiqueta de un punto para que no choquen:
/// vértices a un lado del eje focal, focos al otro, extremos del eje menor
/// a lo largo del eje focal y el centro en diagonal.
fn lado(tipo: TipoPunto, k: &Canonica) -> P2 {
    let (u, w) = (k.u, k.w);
    match (tipo, k.forma) {
        // El vértice de la parábola: detrás, hacia la directriz (fuera de la curva)
        (TipoPunto::Vertice, Forma::Parabola { p }) => (-p.signum() * u.0, -p.signum() * u.1),
        (TipoPunto::Vertice, _) => w,
        (TipoPunto::Foco, _) => (-w.0, -w.1),
        (TipoPunto::Covertice, _) => u,
        (TipoPunto::Centro, _) => ((u.0 + w.0) * 0.7, (u.1 + w.1) * 0.7),
    }
}

fn par(nombre: &str, ps: &[P2]) -> String {
    format!("{nombre}  {}  y  {}", punto(ps[0]), punto(ps[1]))
}

pub fn grupos(k: &Canonica, el: &Elementos) -> [Grupo; GRUPOS] {
    let o = k.origen;
    let pt = |p: P2, etiqueta: &'static str, tipo: TipoPunto| Marca::Punto {
        p,
        etiqueta,
        tipo,
        lado: lado(tipo, k),
    };
    let eje = |r: Recta, nombre: &str| Grupo {
        texto: vec![format!("{nombre}  {}", ecuacion_recta(&r))],
        marcas: vec![Marca::Recta {
            recta: r,
            tipo: TipoRecta::Eje,
        }],
    };
    let centro = Grupo {
        texto: vec![format!("Centro  {}", punto(o))],
        marcas: vec![pt(o, "C", TipoPunto::Centro)],
    };
    let focos = |etq: [&'static str; 2]| Grupo {
        texto: vec![par("Focos", &el.focos)],
        marcas: vec![
            pt(el.focos[0], etq[0], TipoPunto::Foco),
            pt(el.focos[1], etq[1], TipoPunto::Foco),
        ],
    };
    let eje_focal = || {
        el.eje_focal
            .expect("todas menos el círculo tienen eje focal")
    };

    match k.forma {
        Forma::Circulo { r } => [
            centro,
            Grupo {
                texto: vec![format!("Radio  r = {}", num(r, 2))],
                marcas: vec![Marca::Radio {
                    centro: o,
                    extremo: k.a_xy(r * 0.6, r * 0.8),
                }],
            },
            Grupo::default(),
            Grupo::default(),
        ],
        Forma::Elipse { .. } => [
            centro,
            Grupo {
                texto: vec![
                    par("Vértices", &el.vertices),
                    par("Eje menor", &el.covertices),
                ],
                marcas: vec![
                    pt(el.vertices[0], "V1", TipoPunto::Vertice),
                    pt(el.vertices[1], "V2", TipoPunto::Vertice),
                    pt(el.covertices[0], "B1", TipoPunto::Covertice),
                    pt(el.covertices[1], "B2", TipoPunto::Covertice),
                ],
            },
            focos(["F1", "F2"]),
            eje(eje_focal(), "Eje focal"),
        ],
        Forma::Hiperbola { .. } => [
            centro,
            Grupo {
                texto: vec![par("Vértices", &el.vertices)],
                marcas: vec![
                    pt(el.vertices[0], "V1", TipoPunto::Vertice),
                    pt(el.vertices[1], "V2", TipoPunto::Vertice),
                ],
            },
            focos(["F1", "F2"]),
            Grupo {
                texto: el
                    .asintotas
                    .iter()
                    .map(|r| format!("Asíntota  {}", ecuacion_recta(r)))
                    .collect(),
                marcas: el
                    .asintotas
                    .iter()
                    .map(|&recta| Marca::Recta {
                        recta,
                        tipo: TipoRecta::Asintota,
                    })
                    .collect(),
            },
        ],
        Forma::Parabola { p } => {
            let dz = el.directriz.expect("una parábola siempre tiene directriz");
            [
                Grupo {
                    texto: vec![format!("Vértice  {}", punto(o))],
                    marcas: vec![pt(o, "V", TipoPunto::Vertice)],
                },
                eje(eje_focal(), "Eje"),
                Grupo {
                    texto: vec![format!(
                        "Foco  {}     p = {}",
                        punto(el.focos[0]),
                        num(p, 3)
                    )],
                    marcas: vec![pt(el.focos[0], "F", TipoPunto::Foco)],
                },
                Grupo {
                    texto: vec![format!("Directriz  {}", ecuacion_recta(&dz))],
                    marcas: vec![Marca::Recta {
                        recta: dz,
                        tipo: TipoRecta::Directriz,
                    }],
                },
            ]
        }
    }
}
