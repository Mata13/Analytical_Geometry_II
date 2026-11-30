//! Panel derecho de arriba: A'(φ), B'(φ) y C'(φ) mientras los ejes giran.
//!
//! Se ve la matemática del giro: B' es una senoide que cruza el cero
//! justo en φ = θ, y A', C' son espejos uno del otro alrededor de (A + C)/2
//! porque A' + C' = A + C no cambia (invariante).

use super::Res;
use crate::conica::Coeficientes;
use crate::escena::Escena;
use crate::estilo::{gradiente, sobre_panel, CIAN, DIM, GRID, PANEL, TEXT};
use crate::guion::Estado;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

/// (nombre, cómo sacar el coeficiente, color)
type Serie = (&'static str, fn(&Coeficientes) -> f64, RGBAColor);

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    area.draw(&Text::new(
        "Coeficientes al girar los ejes un ángulo φ",
        (16, 6),
        ("sans-serif", 17).into_font().color(&DIM),
    ))?;
    // Leyenda de la línea punteada, fuera de la gráfica para no tapar curvas
    area.draw(&DashedPathElement::new(
        vec![(388, 16), (416, 16)],
        5,
        4,
        DIM.mix(0.8).stroke_width(1),
    ))?;
    area.draw(&Text::new(
        "(A + C)/2",
        (422, 8),
        ("sans-serif", 14).into_font().color(&DIM),
    ))?;
    let cuerpo = area.margin(30, 4, 4, 22);

    let k = &esc.k;
    let phi = est.phi(k).to_degrees();
    let theta = k.theta.to_degrees();
    let (mut lo, mut hi) = (0.0_f64, 0.0_f64);
    for (_, c) in &esc.muestras {
        for y in [c.a, c.b, c.c] {
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    let pad = 0.12 * (hi - lo);
    let mut ch = ChartBuilder::on(&cuerpo)
        .x_label_area_size(30)
        .y_label_area_size(42)
        .build_cartesian_2d(0.0..90.0, (lo - pad)..(hi + pad))?;
    ch.plotting_area().fill(&PANEL)?;
    ch.configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(GRID.mix(0.3))
        .axis_style(DIM)
        .x_labels(7)
        .y_labels(6)
        .x_label_formatter(&|g| format!("{g:.0}°"))
        .label_style(("sans-serif", 13).into_font().color(&DIM))
        .draw()?;

    // Cero y el eje de simetría (A + C)/2
    let mitad = k.original.traza() / 2.0;
    ch.draw_series(std::iter::once(PathElement::new(
        vec![(0.0, 0.0), (90.0, 0.0)],
        DIM.mix(0.7).stroke_width(1),
    )))?;
    ch.draw_series(std::iter::once(DashedPathElement::new(
        vec![(0.0, mitad), (90.0, mitad)],
        6,
        6,
        DIM.mix(0.6).stroke_width(1),
    )))?;

    let series: [Serie; 3] = [
        ("A'", |c| c.a, gradiente(0.0).to_rgba()),
        ("C'", |c| c.c, gradiente(1.0).to_rgba()),
        ("B'", |c| c.b, CIAN.to_rgba()),
    ];
    let alturas = alturas_etiquetas(
        series.map(|(_, valor, _)| valor(&esc.muestras.last().expect("hay muestras").1)),
        0.11 * (hi - lo + 2.0 * pad),
    );
    for ((nombre, valor, color), altura) in series.into_iter().zip(alturas) {
        let todo: Vec<(f64, f64)> = esc.muestras.iter().map(|(g, c)| (*g, valor(c))).collect();
        let recorrido: Vec<(f64, f64)> = todo
            .iter()
            .copied()
            .filter(|(g, _)| *g <= phi + 1e-9)
            .collect();
        ch.draw_series(std::iter::once(PathElement::new(
            todo.clone(),
            sobre_panel(&color, 0.4).stroke_width(2),
        )))?;
        if recorrido.len() > 1 {
            ch.draw_series([
                PathElement::new(recorrido.clone(), sobre_panel(&color, 0.3).stroke_width(7)),
                PathElement::new(recorrido, color.stroke_width(3)),
            ])?;
        }
        let ahora = (phi, valor(&k.original.girar(phi.to_radians())));
        ch.draw_series([
            Circle::new(ahora, 8, color.mix(0.35).filled()),
            Circle::new(ahora, 4, WHITE.filled()),
        ])?;
        ch.draw_series(std::iter::once(
            EmptyElement::at((90.0, altura))
                + Text::new(
                    nombre,
                    (4, -9),
                    ("sans-serif", 16)
                        .into_font()
                        .style(FontStyle::Bold)
                        .color(&color),
                ),
        ))?;
    }

    // Línea vertical en el ángulo actual y la marca de θ (donde B' = 0)
    ch.draw_series(std::iter::once(PathElement::new(
        vec![(phi, lo - pad), (phi, hi + pad)],
        WHITE.mix(0.45).stroke_width(1),
    )))?;
    if k.theta == 0.0 {
        ch.draw_series(std::iter::once(Text::new(
            "B = 0: no hay término xy, no hace falta girar",
            (45.0, (lo + hi) / 2.0),
            ("sans-serif", 15)
                .into_font()
                .color(&CIAN)
                .pos(Pos::new(HPos::Center, VPos::Center)),
        )))?;
        return Ok(());
    }
    ch.draw_series([
        Circle::new((theta, 0.0), 11, CIAN.mix(0.3).filled()),
        Circle::new((theta, 0.0), 4, CIAN.filled()),
    ])?;
    ch.draw_series(std::iter::once(
        EmptyElement::at((theta, 0.0))
            + Text::new(
                format!("θ = {:.2}°", theta),
                (8, 6),
                ("sans-serif", 15)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(&TEXT),
            ),
    ))?;
    Ok(())
}

/// Alturas para los nombres A', C', B' al final de sus curvas, separadas al
/// menos `hueco` para que no se encimen (cuando dos curvas terminan juntas).
fn alturas_etiquetas(valores: [f64; 3], hueco: f64) -> [f64; 3] {
    let mut orden = [0, 1, 2];
    orden.sort_by(|&i, &j| valores[i].total_cmp(&valores[j]));
    let mut alturas = valores;
    for par in orden.windows(2) {
        let (abajo, arriba) = (par[0], par[1]);
        alturas[arriba] = alturas[arriba].max(alturas[abajo] + hueco);
    }
    alturas
}
