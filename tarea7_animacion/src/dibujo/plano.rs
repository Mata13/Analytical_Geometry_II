//! Panel derecho de arriba, un plano 2D que cambia según la fase:
//! 1. **Curva**: el plano xy con la curva, el eje de giro y la distancia r de P.
//! 2. **Giro**: el plano perpendicular al eje que pasa por P; P y P' dibujan el círculo.
//! 3. **Cortes**: el mismo tipo de plano, para cada  eje = c.

use super::{neon, Halo, Res};
use crate::escena::Escena;
use crate::estilo::{gradiente, CIAN, DIM, GRID, ORO, ORO_NUCLEO, PANEL, TEXT, VERDE};
use crate::formato::num;
use crate::guion::{Estado, Fase};
use crate::revolucion::{Eje, P2};
use crate::superficies::{linspace, RADIO_PUNTO};
use plotters::coord::types::RangedCoordf64;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use std::f64::consts::{PI, TAU};

type Plano<'a, DB> = ChartContext<'a, DB, Cartesian2d<RangedCoordf64, RangedCoordf64>>;
type Rango = (f64, f64);

const NOMBRE_EJE: [&str; 3] = ["x", "y", "z"];

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let s = esc.sup;
    let eje = s.eje.nombre();
    let (titulo, ejes_uv) = match est.fase {
        Fase::Curva => ("Plano xy: la curva y el eje de giro".to_string(), (0, 1)),
        Fase::Giro => (
            format!(
                "Plano {eje} = {}, perpendicular al eje: P dibuja un círculo",
                num(esc.muestra.0, 2)
            ),
            s.eje.perpendiculares(),
        ),
        Fase::Cortes => (
            format!("Cortes con {eje} = c, vistos de frente"),
            s.eje.perpendiculares(),
        ),
    };
    area.draw(&Text::new(
        titulo,
        (18, 6),
        ("sans-serif", 17).into_font().color(&DIM),
    ))?;
    let cuerpo = area.margin(30, 4, 6, 18);
    let (iu, iv) = ejes_uv;
    let mut ch = construir_cuadrado(&cuerpo, s.caja[iu], s.caja[iv])?;
    ch.plotting_area().fill(&PANEL)?;
    ch.configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(GRID.mix(0.35))
        .axis_style(DIM)
        .label_style(("sans-serif", 13).into_font().color(&DIM))
        .x_desc(NOMBRE_EJE[iu])
        .y_desc(NOMBRE_EJE[iv])
        .axis_desc_style(("sans-serif", 16).into_font().color(&TEXT))
        .draw()?;
    let (ur, vr) = (ch.x_range(), ch.y_range());
    ch.draw_series([
        PathElement::new(
            vec![(ur.start, 0.0), (ur.end, 0.0)],
            DIM.mix(0.6).stroke_width(1),
        ),
        PathElement::new(
            vec![(0.0, vr.start), (0.0, vr.end)],
            DIM.mix(0.6).stroke_width(1),
        ),
    ])?;

    match est.fase {
        Fase::Curva => curva(&mut ch, esc, (ur.start, ur.end), (vr.start, vr.end))?,
        Fase::Giro => circulo_de_p(&mut ch, esc, est.alfa())?,
        Fase::Cortes => cortes(&mut ch, esc, est)?,
    }
    Ok(())
}

/// Gráfica con aspecto 1:1: se construye una vez para medir el área en
/// pixeles, se agranda el rango corto y se construye la definitiva
fn construir_cuadrado<'a, DB: DrawingBackend>(
    area: &'a DrawingArea<DB, Shift>,
    u: Rango,
    v: Rango,
) -> Res<Plano<'a, DB>>
where
    DB::ErrorType: 'static,
{
    let construir = |u: Rango, v: Rango| {
        ChartBuilder::on(area)
            .x_label_area_size(42)
            .y_label_area_size(46)
            .build_cartesian_2d(u.0..u.1, v.0..v.1)
    };
    let (w, h) = construir(u, v)?.plotting_area().dim_in_pixel();
    let aspecto = w as f64 / h as f64;
    let (su, sv) = (u.1 - u.0, v.1 - v.0);
    let (u, v) = if su / sv < aspecto {
        let m = (u.0 + u.1) / 2.0;
        let half = sv * aspecto / 2.0;
        ((m - half, m + half), v)
    } else {
        let m = (v.0 + v.1) / 2.0;
        let half = su / aspecto / 2.0;
        (u, (m - half, m + half))
    };
    Ok(construir(u, v)?)
}

fn punto<DB: DrawingBackend>(ch: &mut Plano<DB>, p: P2, color: RGBAColor, nombre: &str) -> Res
where
    DB::ErrorType: 'static,
{
    ch.draw_series([
        Circle::new(p, 11, color.mix(0.35).filled()),
        Circle::new(p, 5, WHITE.filled()),
    ])?;
    ch.draw_series(std::iter::once(
        EmptyElement::at(p)
            + Text::new(
                nombre.to_string(),
                (9, -24),
                ("sans-serif", 17)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(&color),
            ),
    ))?;
    Ok(())
}

/// Fase 1: la curva en el plano xy con el eje de giro y la distancia r de P
fn curva<DB: DrawingBackend>(ch: &mut Plano<DB>, esc: &Escena, ur: Rango, vr: Rango) -> Res
where
    DB::ErrorType: 'static,
{
    let s = esc.sup;
    let eje_linea = match s.eje {
        Eje::X => vec![(ur.0, 0.0), (ur.1, 0.0)],
        Eje::Y => vec![(0.0, vr.0), (0.0, vr.1)],
    };
    ch.draw_series([
        PathElement::new(eje_linea.clone(), CIAN.mix(0.25).stroke_width(8)),
        PathElement::new(eje_linea, CIAN.mix(0.95).stroke_width(2)),
    ])?;
    // La curva completa: el perfil y su reflejo respecto al eje
    let lineas: Vec<Vec<P2>> = esc
        .perfil
        .iter()
        .flat_map(|rama| {
            [1.0, -1.0].map(|signo| {
                rama.iter()
                    .map(|&(h, r)| s.eje.a_plano((h, signo * r)))
                    .collect()
            })
        })
        .collect();
    neon(ch, &lineas, &ORO, &ORO_NUCLEO, (10, Halo::Opaco))?;

    let (h, r) = esc.muestra;
    let p = s.eje.a_plano((h, r));
    let pie = s.eje.a_plano((h, 0.0));
    ch.draw_series(std::iter::once(DashedPathElement::new(
        vec![pie, p],
        6,
        4,
        CIAN.stroke_width(2),
    )))?;
    let medio = s.eje.a_plano((h, r / 2.0));
    ch.draw_series(std::iter::once(
        EmptyElement::at(medio)
            + Text::new(
                format!("r = {}", num(r, 2)),
                (8, -10),
                ("sans-serif", 16)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(&CIAN),
            ),
    ))?;
    punto(ch, p, CIAN.to_rgba(), "P")
}

/// Fase 2: en el plano perpendicular, P y P' recorren media vuelta cada uno
fn circulo_de_p<DB: DrawingBackend>(ch: &mut Plano<DB>, esc: &Escena, alfa: f64) -> Res
where
    DB::ErrorType: 'static,
{
    let r = esc.muestra.1;
    let en = |a: f64| (r * a.cos(), r * a.sin());
    // El círculo completo, punteado: a donde van a llegar
    ch.draw_series(std::iter::once(DashedPathElement::new(
        linspace(0.0, TAU, 121).map(en).collect::<Vec<_>>(),
        5,
        5,
        DIM.mix(0.7).stroke_width(1),
    )))?;
    for (base, color, nombre) in [(0.0, CIAN.to_rgba(), "P"), (PI, VERDE.to_rgba(), "P'")] {
        if alfa > 0.0 {
            let arco: Vec<P2> = linspace(base, base + alfa, 90).map(en).collect();
            neon(ch, &[arco], &color, &WHITE, (8, Halo::Opaco))?;
        }
        let p = en(base + alfa);
        ch.draw_series(std::iter::once(PathElement::new(
            vec![(0.0, 0.0), p],
            color.mix(0.9).stroke_width(2),
        )))?;
        punto(ch, p, color, nombre)?;
    }
    ch.draw_series(std::iter::once(Circle::new((0.0, 0.0), 5, CIAN.filled())))?;
    ch.draw_series(std::iter::once(
        EmptyElement::at((0.0, 0.0))
            + Text::new("eje", (-14, 8), ("sans-serif", 15).into_font().color(&CIAN)),
    ))?;
    Ok(())
}

/// Fase 3: los círculos de cada corte, como en un diagrama de fase
fn cortes<DB: DrawingBackend>(ch: &mut Plano<DB>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let s = esc.sup;
    let c = est.c(s);
    let (a, b) = s.cortes;
    let tono = |cf: f64| gradiente((cf - a) / (b - a));
    let circulo = |rad: f64| -> Vec<P2> {
        linspace(0.0, TAU, 121)
            .map(|t| (rad * t.cos(), rad * t.sin()))
            .collect()
    };
    for (cf, inf) in esc.fantasmas.iter().filter(|(cf, _)| *cf <= c + 1e-9) {
        if let Some(rad) = inf.radio.filter(|&rad| rad > RADIO_PUNTO) {
            ch.draw_series(std::iter::once(PathElement::new(
                circulo(rad),
                tono(*cf).mix(0.75).stroke_width(2),
            )))?;
        }
    }
    let color = tono(c);
    match (s.info)(c).radio {
        Some(rad) if rad > RADIO_PUNTO => {
            neon(ch, &[circulo(rad)], &color, &WHITE, (10, Halo::Opaco))?
        }
        Some(_) => {
            ch.draw_series([
                Circle::new((0.0, 0.0), 12, color.mix(0.35).filled()),
                Circle::new((0.0, 0.0), 5, WHITE.filled()),
            ])?;
        }
        None => {
            ch.draw_series(std::iter::once(Text::new(
                "vacío: el plano no toca la superficie",
                (0.0, 0.0),
                ("sans-serif", 17)
                    .into_font()
                    .color(&color)
                    .pos(Pos::new(HPos::Center, VPos::Center)),
            )))?;
        }
    }
    Ok(())
}
