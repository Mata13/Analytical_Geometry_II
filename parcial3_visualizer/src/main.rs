//! Diagramas de fase (trazas) del elipsoide de revolución — Problema 3
//!
//! Elipse:     x²/4 + (y-2)²/16 = 1
//! Elipsoide:  (x² + z²)/4 + (y-2)²/16 = 1     (rotación alrededor del eje Y)
//!
//!   y = c  →  x² + z² = (16 - (c-2)²) / 4          circunferencias
//!   z = c  →  x²/4 + (y-2)²/16 = 1 - c²/4          elipses

use plotters::prelude::*;
use std::f64::consts::TAU;
use std::ops::Range;

// Tema oscuro
const BG: RGBColor = RGBColor(10, 10, 18);
const GRID: RGBColor = RGBColor(38, 38, 58);
const TEXT: RGBColor = RGBColor(225, 225, 240);

/// Gradiente tipo "plasma": violeta → magenta → naranja.  t ∈ [0, 1]
fn gradiente(t: f64) -> HSLColor {
    let h = (0.78 + 0.34 * t) % 1.0;
    HSLColor(h, 0.95, 0.58)
}

/// Puntos de una elipse con centro (cx, cy) y semiejes a (horizontal), b (vertical)
fn elipse(centro: (f64, f64), a: f64, b: f64) -> Vec<(f64, f64)> {
    (0..=360)
        .map(|i| {
            let t = TAU * i as f64 / 360.0;
            (centro.0 + a * t.cos(), centro.1 + b * t.sin())
        })
        .collect()
}

/// Dibuja una familia de cónicas centradas en `centro`.
/// `semiejes(c)` devuelve Some((a, b)) si el corte existe, None si es vacío.
#[allow(clippy::too_many_arguments)]
fn render_familia(
    archivo: &str,
    titulo: &str,
    ejes: (&str, &str),
    rango_x: Range<f64>,
    rango_y: Range<f64>,
    cs: &[f64],
    centro: (f64, f64),
    semiejes: impl Fn(f64) -> Option<(f64, f64)>,
    etiqueta_degenerada: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(archivo, (1000, 1060)).into_drawing_area();
    root.fill(&BG)?;

    let mut chart = ChartBuilder::on(&root)
        .caption(titulo, ("sans-serif", 26).into_font().color(&TEXT))
        .margin(30)
        .x_label_area_size(50)
        .y_label_area_size(50)
        .build_cartesian_2d(rango_x, rango_y)?;

    chart
        .configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(BG)
        .axis_style(TEXT.mix(0.5))
        .label_style(("sans-serif", 15).into_font().color(&TEXT))
        .axis_desc_style(("sans-serif", 20).into_font().color(&TEXT))
        .x_desc(ejes.0)
        .y_desc(ejes.1)
        .draw()?;

    let n = cs.len().max(2) - 1;
    for (i, &c) in cs.iter().enumerate() {
        let Some((a, b)) = semiejes(c) else { continue };
        let color = gradiente(i as f64 / n as f64);
        let pts = elipse(centro, a, b);

        // Efecto "glow": trazo ancho y tenue + trazo medio + trazo nítido
        chart.draw_series(LineSeries::new(pts.clone(), color.mix(0.10).stroke_width(9)))?;
        chart.draw_series(LineSeries::new(pts.clone(), color.mix(0.30).stroke_width(4)))?;
        let serie = chart.draw_series(LineSeries::new(pts, color.stroke_width(2)))?;

        // Solo etiquetamos valores enteros de c para no saturar la leyenda
        if (c - c.round()).abs() < 1e-9 {
            serie
                .label(format!("c = {:>4.1}   a = {:.2}, b = {:.2}", c, a, b))
                .legend(move |(x, y)| {
                    PathElement::new(vec![(x, y), (x + 24, y)], color.stroke_width(3))
                });
        }
    }

    // Cónica degenerada: el punto donde la superficie toca el plano tangente
    chart
        .draw_series(std::iter::once(Circle::new(centro, 6, TEXT.filled())))?
        .label(etiqueta_degenerada)
        .legend(|(x, y)| Circle::new((x + 12, y), 5, TEXT.filled()));

    chart
        .configure_series_labels()
        .background_style(BG.mix(0.85))
        .border_style(GRID)
        .label_font(("sans-serif", 15).into_font().color(&TEXT))
        .position(SeriesLabelPosition::UpperRight)
        .draw()?;

    root.present()?;
    println!("Diagrama guardado en: {archivo}");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ── Corte y = c ─────────────────────────────────────────────
    // Existe para c ∈ (-2, 6). Es simétrico respecto a y = 2:
    // c y 4 - c dan la MISMA circunferencia, así que basta c ∈ [2, 6).
    let cs_y: Vec<f64> = (0..40).map(|i| 2.0 + 0.1 * i as f64).collect();
    render_familia(
        "elipsoide_fase_y.png",
        "Elipsoide · cortes y = c :  x² + z² = (16 − (c−2)²) / 4",
        ("x", "z"),
        -3.2..3.2,
        -3.2..3.2,
        &cs_y,
        (0.0, 0.0),
        |c| {
            let k = (16.0 - (c - 2.0).powi(2)) / 4.0;
            (k > 0.0).then(|| (k.sqrt(), k.sqrt()))
        },
        "c = −2, 6  →  punto (degenerada)",
    )?;

    // ── Corte z = c ─────────────────────────────────────────────
    // Existe para c ∈ (-2, 2). Simétrico: c y −c dan la misma elipse.
    let cs_z: Vec<f64> = (0..40).map(|i| 0.05 * i as f64).collect();
    render_familia(
        "elipsoide_fase_z.png",
        "Elipsoide · cortes z = c :  x²/4 + (y−2)²/16 = 1 − c²/4",
        ("x", "y"),
        -5.0..5.0,
        -3.0..7.0,
        &cs_z,
        (0.0, 2.0),
        |c| {
            let k = 1.0 - c * c / 4.0;
            (k > 0.0).then(|| (2.0 * k.sqrt(), 4.0 * k.sqrt()))
        },
        "c = ±2  →  punto (0, 2) (degenerada)",
    )?;

    Ok(())
}