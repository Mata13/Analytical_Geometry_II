use plotters::prelude::*;
use std::f64::consts::PI;

// ---------------------------------------------------------------
//  Animación: "Cónicas por excentricidad"
//
//  Todas las cónicas comparten un FOCO en el origen y se construyen
//  con la definición foco-directriz:   PF = e · PD
//
//  En polares:  r(θ) = ℓ / (1 - e cos θ)    (ℓ = semilado recto)
//  En cartesianas (sin rotar):
//      (1 - e²) x² + y² - 2eℓ x - ℓ² = 0
//
//  La excentricidad e va de 0 → 1.6 → 0:
//      e = 0      círculo
//      0 < e < 1  elipse
//      e = 1      parábola
//      e > 1      hipérbola
//  Además la figura gira un poco, para que aparezca el término Bxy.
// ---------------------------------------------------------------

const ELL: f64 = 2.0; // semilado recto ℓ
const VIEW: f64 = 8.0; // la vista va de -8 a 8 en x y en y
const FRAMES: usize = 180; // número de cuadros de la animación
const DELAY_MS: u32 = 40; // milisegundos por cuadro (25 fps)

/// Rota el punto (x, y) un ángulo phi alrededor del origen
fn rotate(x: f64, y: f64, phi: f64) -> (f64, f64) {
    let (s, c) = phi.sin_cos();
    (x * c - y * s, x * s + y * c)
}

/// Genera la cónica como varios tramos de línea (para no unir
/// las dos ramas de la hipérbola con una recta).
fn conic_segments(e: f64, phi: f64) -> Vec<Vec<(f64, f64)>> {
    let n = 1500;
    let lim = 14.0; // más grande que la vista, para que no se corte al girar
    let mut segments = Vec::new();
    let mut current: Vec<(f64, f64)> = Vec::new();

    for i in 0..=n {
        let th = 2.0 * PI * (i as f64) / (n as f64);
        let den = 1.0 - e * th.cos();

        let mut inside = false;
        if den.abs() > 1e-4 {
            let r = ELL / den;
            let (x, y) = (r * th.cos(), r * th.sin());
            if x.abs() < lim && y.abs() < lim {
                current.push(rotate(x, y, phi));
                inside = true;
            }
        }

        if !inside && !current.is_empty() {
            if current.len() > 1 {
                segments.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
        }
    }
    if current.len() > 1 {
        segments.push(current);
    }
    segments
}

/// Nombre y color según la excentricidad
fn conic_type(e: f64) -> (&'static str, RGBColor) {
    if e < 0.02 {
        ("Círculo", RGBColor(20, 160, 120))
    } else if (e - 1.0).abs() < 0.025 {
        ("Parábola", RGBColor(240, 140, 0))
    } else if e < 1.0 {
        ("Elipse", RGBColor(30, 110, 230))
    } else {
        ("Hipérbola", RGBColor(220, 40, 60))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filename = "conicas.gif";
    let root = BitMapBackend::gif(filename, (720, 880), DELAY_MS)?.into_drawing_area();

    for k in 0..FRAMES {
        let u = k as f64 / FRAMES as f64; // de 0 a 1

        // Excentricidad: sube de 0 a 1.6 y regresa a 0 (suave)
        let e = 0.8 * (1.0 - (2.0 * PI * u).cos());
        // Ángulo de giro: oscila entre -0.6 y 0.6 radianes
        let phi = 0.6 * (2.0 * PI * u).sin();

        let (type_name, color) = conic_type(e);

        root.fill(&WHITE)?;
        let (upper, lower) = root.split_vertically(720);

        let mut chart = ChartBuilder::on(&upper)
            .caption("Cónicas por excentricidad", ("sans-serif", 30))
            .margin(15)
            .x_label_area_size(30)
            .y_label_area_size(40)
            .build_cartesian_2d(-VIEW..VIEW, -VIEW..VIEW)?;

        chart.configure_mesh().draw()?;

        // Ejes x, y
        let axis = BLACK.mix(0.4).stroke_width(1);
        chart.draw_series(LineSeries::new(vec![(-VIEW, 0.0), (VIEW, 0.0)], axis))?;
        chart.draw_series(LineSeries::new(vec![(0.0, -VIEW), (0.0, VIEW)], axis))?;

        // Cónicas "fantasma" de referencia (e = 0.5, 1, 1.5)
        for ghost_e in [0.5, 1.0, 1.5] {
            for seg in conic_segments(ghost_e, phi) {
                chart.draw_series(LineSeries::new(seg, RGBColor(205, 205, 205).stroke_width(1)))?;
            }
        }

        // Directriz: recta x = -ℓ/e (antes de rotar)
        let show_directrix = e > 0.12 && ELL / e < 12.0;
        if show_directrix {
            let xd = -ELL / e;
            let p1 = rotate(xd, -20.0, phi);
            let p2 = rotate(xd, 20.0, phi);
            chart.draw_series(LineSeries::new(
                vec![p1, p2],
                RGBColor(60, 170, 80).mix(0.8).stroke_width(2),
            ))?;
        }

        // La cónica principal
        for seg in conic_segments(e, phi) {
            chart.draw_series(LineSeries::new(seg, color.stroke_width(4)))?;
        }

        // Punto P que se mueve sobre la cónica, con PF y PD
        let th_p = PI + 1.3 * (2.0 * PI * u * 3.0).sin();
        let r_p = ELL / (1.0 - e * th_p.cos());
        let (px0, py0) = (r_p * th_p.cos(), r_p * th_p.sin());
        let p = rotate(px0, py0, phi);

        let mut ratio_text = String::new();
        if show_directrix {
            let foot = rotate(-ELL / e, py0, phi);
            let pf = r_p;
            let pd = px0 + ELL / e;

            // Segmento P → Foco (azul) y P → Directriz (verde)
            chart.draw_series(LineSeries::new(
                vec![p, (0.0, 0.0)],
                RGBColor(90, 60, 200).stroke_width(2),
            ))?;
            chart.draw_series(LineSeries::new(
                vec![p, foot],
                RGBColor(60, 170, 80).stroke_width(2),
            ))?;
            chart.draw_series(std::iter::once(Circle::new(
                foot,
                4,
                RGBColor(60, 170, 80).filled(),
            )))?;

            ratio_text = format!(
                "PF = {:.2}   PD = {:.2}   PF / PD = {:.3} = e",
                pf,
                pd,
                pf / pd
            );
        } else {
            ratio_text.push_str("Con e ≈ 0 la directriz se va al infinito: es un círculo");
        }

        chart.draw_series(std::iter::once(Circle::new(p, 7, color.filled())))?;
        // Foco
        chart.draw_series(std::iter::once(Circle::new((0.0, 0.0), 6, BLACK.filled())))?;

        // ---- Ecuación general A x² + B xy + C y² + D x + E y + F = 0 ----
        let (s, c) = phi.sin_cos();
        let a0 = 1.0 - e * e;
        let c0 = 1.0;
        let d0 = -2.0 * e * ELL;
        let f0 = -ELL * ELL;

        let a = a0 * c * c + c0 * s * s;
        let b = 2.0 * c * s * (a0 - c0);
        let cc = a0 * s * s + c0 * c * c;
        let d = d0 * c;
        let ee = d0 * s;
        let f = f0;
        let disc = b * b - 4.0 * a * cc;

        let line1 = format!("e = {:.3}    →    {}", e, type_name);
        let line2 = format!(
            "{:.2}x² {:+.2}xy {:+.2}y² {:+.2}x {:+.2}y {:+.2} = 0",
            a, b, cc, d, ee, f
        );
        let sign = if (e - 1.0).abs() < 0.025 {
            "≈ 0"
        } else if disc < 0.0 {
            "< 0"
        } else {
            "> 0"
        };
        let line3 = format!("B² - 4AC = {:.3}   ({})", disc, sign);

        lower.draw(&Text::new(line1, (25, 5), ("sans-serif", 28).into_font().color(&color)))?;
        lower.draw(&Text::new(line2, (25, 45), ("sans-serif", 20).into_font().color(&BLACK)))?;
        lower.draw(&Text::new(line3, (25, 75), ("sans-serif", 20).into_font().color(&BLACK)))?;
        lower.draw(&Text::new(
            ratio_text,
            (25, 105),
            ("sans-serif", 20).into_font().color(&RGBColor(90, 90, 90)),
        ))?;

        root.present()?;
        print!("\rCuadro {}/{}", k + 1, FRAMES);
    }

    println!("\n✅ Animación generada: {}", filename);
    Ok(())
}