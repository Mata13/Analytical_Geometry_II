//! Problema 5: traslación de ejes (el plano de `tarea6_animacion`, sin giro).
//! La curva NUNCA se mueve; lo que se mueve son los ejes: el origen viaja al
//! centro.  Después aparecen los puntos notables y un punto P recorre la
//! curva comprobando su definición.

use super::lienzo::{self, Lienzo};
use super::Res;
use crate::conica::{Definicion, Recta, P2};
use crate::estilo::{gradiente, suave, CIAN, DIM, ORO, ORO_NUCLEO, TEXT, VERDE};
use crate::guion::Estado;
use crate::notables::{Marca, TipoPunto, TipoRecta};
use crate::problemas::traslacion::Traslacion;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;

pub fn dibujar<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    p: &Traslacion,
    est: &Estado,
) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(
        area,
        "Plano xy  ·  la curva no se mueve: se mueven los ejes",
    )?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana)?;
    lz.ejes()?;

    let o = p.origen(est);
    let color_ejes = gradiente(0.15 + 0.4 * est.t(0));

    // La cónica: neón dorado, fija toda la animación
    lz.curva(&p.ramas, &ORO, &ORO_NUCLEO, 10, 1.0)?;

    // Camino del origen (0, 0) → O'
    lz.ch.draw_series(std::iter::once(DashedPathElement::new(
        vec![(0.0, 0.0), o],
        8,
        6,
        color_ejes.mix(0.9).stroke_width(2),
    )))?;
    lz.ch
        .draw_series([Circle::new((0.0, 0.0), 4, color_ejes.filled())])?;

    // Ejes X, Y que viajan
    for (dir, nombre) in [((1.0, 0.0), "X"), ((0.0, 1.0), "Y")] {
        if let Some((a, b)) = lz.v.recta(&Recta { punto: o, dir }) {
            lz.ch.draw_series([
                PathElement::new(vec![a, b], color_ejes.mix(0.25).stroke_width(7)),
                PathElement::new(vec![a, b], color_ejes.mix(0.95).stroke_width(2)),
            ])?;
        }
        lz.nombre_eje(o, dir, nombre, &color_ejes.to_rgba())?;
    }
    if est.fase == 0 {
        lz.ch.draw_series([
            Circle::new(o, 11, color_ejes.mix(0.35).filled()),
            Circle::new(o, 5, WHITE.filled()),
        ])?;
        lz.texto(o, "O'", (18, -14), 18, &WHITE.to_rgba())?;
    }

    // Puntos notables (fase 2 en adelante)
    for (i, grupo) in p.grupos.iter().enumerate() {
        let alfa = p.aparicion(est, i);
        if alfa > 0.0 {
            for m in &grupo.marcas {
                marca(&mut lz, m, alfa)?;
            }
        }
    }

    if est.fase == 2 {
        definicion(&mut lz, p, est)?;
    }
    Ok(())
}

fn color_punto(t: TipoPunto) -> RGBAColor {
    match t {
        TipoPunto::Centro => WHITE.to_rgba(),
        TipoPunto::Vertice => gradiente(0.25).to_rgba(),
        TipoPunto::Covertice => gradiente(0.7).to_rgba(),
        TipoPunto::Foco => CIAN.to_rgba(),
    }
}

fn marca<DB: DrawingBackend>(lz: &mut Lienzo<DB>, m: &Marca, alfa: f64) -> Res
where
    DB::ErrorType: 'static,
{
    match m {
        Marca::Punto {
            p,
            etiqueta,
            tipo,
            lado,
        } => lz.punto(*p, &color_punto(*tipo), etiqueta, *lado, alfa),
        Marca::Recta { recta, tipo } => match tipo {
            TipoRecta::Directriz => lz.recta_neon(recta, &CIAN, 0.85 * alfa),
            TipoRecta::Eje => lz.recta_punteada(recta, DIM.mix(0.7 * alfa).stroke_width(1)),
            TipoRecta::Asintota => lz.recta_punteada(recta, CIAN.mix(0.65 * alfa).stroke_width(2)),
        },
        Marca::Radio { centro, extremo } => {
            let s = suave(alfa);
            let q = (
                centro.0 + s * (extremo.0 - centro.0),
                centro.1 + s * (extremo.1 - centro.1),
            );
            lz.flecha(*centro, q, &CIAN, alfa)
        }
    }
}

/// Fase 3: P recorre la curva y se trazan las distancias de la definición
fn definicion<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Traslacion, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let (q, estela) = p.punto_p(est.avance);
    lz.ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), ORO_NUCLEO.stroke_width(5))),
    )?;
    lz.ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), WHITE.stroke_width(2))),
    )?;
    let destinos: Vec<(P2, RGBAColor)> = match p.k.definicion(q) {
        Definicion::Radio { .. } => vec![(p.k.origen, CIAN.to_rgba())],
        Definicion::FocoDirectriz { pie, .. } => {
            vec![
                (p.el.focos[0], gradiente(0.2).to_rgba()),
                (pie, VERDE.to_rgba()),
            ]
        }
        _ => vec![
            (p.el.focos[0], gradiente(0.2).to_rgba()),
            (p.el.focos[1], VERDE.to_rgba()),
        ],
    };
    for (f, col) in &destinos {
        lz.ch.draw_series([
            PathElement::new(vec![q, *f], col.mix(0.25).stroke_width(8)),
            PathElement::new(vec![q, *f], col.mix(0.95).stroke_width(3)),
        ])?;
    }
    lz.ch.draw_series([
        Circle::new(q, 14, WHITE.mix(0.25).filled()),
        Circle::new(q, 6, WHITE.filled()),
    ])?;
    lz.texto(q, "P", (14, -22), 20, &TEXT.to_rgba())
}
