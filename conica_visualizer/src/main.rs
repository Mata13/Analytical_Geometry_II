use plotters::prelude::*;
use std::f64::consts::PI;

/// Representa la ecuación general: A x^2 + B xy + C y^2 + D x + E y + F = 0
#[derive(Debug, Clone, Copy)]
pub struct Conic {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
    pub name: &'static str,
}

impl Conic {
    pub fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, name: &'static str) -> Self {
        Self { a, b, c, d, e, f, name }
    }

    /// Discriminante B^2 - 4AC
    pub fn discriminant(&self) -> f64 {
        self.b * self.b - 4.0 * self.a * self.c
    }

    /// Ángulo de rotación theta para eliminar el término xy: tan(2 theta) = B / (A - C)
    pub fn rotation_angle(&self) -> f64 {
        if self.b.abs() < 1e-9 {
            0.0
        } else {
            0.5 * self.b.atan2(self.a - self.c)
        }
    }

    /// Calcula las coordenadas del Centro (h, k) en el sistema cartesiano original
    pub fn center(&self) -> Option<(f64, f64)> {
        let disc = self.discriminant();
        if disc.abs() < 1e-7 {
            None // La parábola no tiene un centro único finito
        } else {
            let h = (2.0 * self.c * self.d - self.b * self.e) / disc;
            let k = (2.0 * self.a * self.e - self.b * self.d) / disc;
            Some((h, k))
        }
    }

    /// Genera los puntos (x, y) de la cónica para graficar
    pub fn generate_points(&self, num_points: usize) -> Vec<(f64, f64)> {
        let theta = self.rotation_angle();
        let cos_t = theta.cos();
        let sin_t = theta.sin();

        // Coeficientes en el sistema rotado (x', y')
        let a_p = self.a * cos_t * cos_t + self.b * sin_t * cos_t + self.c * sin_t * sin_t;
        let c_p = self.a * sin_t * sin_t - self.b * sin_t * cos_t + self.c * cos_t * cos_t;
        let d_p = self.d * cos_t + self.e * sin_t;
        let e_p = -self.d * sin_t + self.e * cos_t;
        let f_p = self.f;

        // Traslación completando cuadrados
        let h_p = if a_p.abs() > 1e-7 { -d_p / (2.0 * a_p) } else { 0.0 };
        let k_p = if c_p.abs() > 1e-7 { -e_p / (2.0 * c_p) } else { 0.0 };

        let rhs = -f_p + a_p * h_p * h_p + c_p * k_p * k_p;

        let mut points = Vec::new();

        // Muestreo según el tipo de cónica
        if a_p * c_p > 1e-7 && rhs / a_p > 0.0 {
            // 1. ELIPSE
            let a_semi = (rhs / a_p).sqrt();
            let b_semi = (rhs / c_p).sqrt();

            for i in 0..=num_points {
                let t = 2.0 * PI * (i as f64) / (num_points as f64);
                let x_dp = a_semi * t.cos();
                let y_dp = b_semi * t.sin();
                let x_p = x_dp + h_p;
                let y_p = y_dp + k_p;
                let x = x_p * cos_t - y_p * sin_t;
                let y = x_p * sin_t + y_p * cos_t;
                points.push((x, y));
            }
        } else if a_p * c_p < -1e-7 {
            // 2. HIPÉRBOLA (Dos ramas)
            let t_max = 2.0;
            let is_horizontal = rhs / a_p > 0.0;
            let a_semi = if is_horizontal {
                (rhs / a_p).sqrt()
            } else {
                ((-rhs) / a_p).sqrt()
            };
            let b_semi = if is_horizontal {
                ((-rhs) / c_p).sqrt()
            } else {
                (rhs / c_p).sqrt()
            };

            for branch in [-1.0, 1.0] {
                for i in 0..=num_points {
                    let t = -t_max + 2.0 * t_max * (i as f64) / (num_points as f64);
                    let (x_dp, y_dp) = if is_horizontal {
                        (branch * a_semi * t.cosh(), b_semi * t.sinh())
                    } else {
                        (b_semi * t.sinh(), branch * a_semi * t.cosh())
                    };
                    let x_p = x_dp + h_p;
                    let y_p = y_dp + k_p;
                    let x = x_p * cos_t - y_p * sin_t;
                    let y = x_p * sin_t + y_p * cos_t;
                    points.push((x, y));
                }
            }
        } else {
            // 3. PARÁBOLA
            let t_max = 2.0;

            for i in 0..=num_points {
                let t = -t_max + 2.0 * t_max * (i as f64) / (num_points as f64);
                let (x_dp, y_dp) = if a_p.abs() < 1e-7 {
                    let p_factor = -d_p / (2.0 * c_p);
                    (p_factor * t * t, t)
                } else {
                    let p_factor = -e_p / (2.0 * a_p);
                    (t, p_factor * t * t)
                };
                let x_p = x_dp + h_p;
                let y_p = y_dp + k_p;
                let x = x_p * cos_t - y_p * sin_t;
                let y = x_p * sin_t + y_p * cos_t;
                points.push((x, y));
            }
        }

        points
    }

    /// Renderiza la gráfica de la cónica a un archivo PNG
    pub fn render_to_file(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let num_points = 800;
        let raw_points = self.generate_points(num_points);

        // Filtrar puntos inválidos (NaN / Infinito)
        let valid_points: Vec<(f64, f64)> = raw_points
            .into_iter()
            .filter(|(x, y)| x.is_finite() && y.is_finite())
            .collect();

        if valid_points.is_empty() {
            return Err("No se generaron puntos válidos para graficar".into());
        }

        // Calcular límites robustos usando percentiles (evita que las asíntotas
        // de la hipérbola dominen la escala)
        let mut xs: Vec<f64> = valid_points.iter().map(|(x, _)| *x).collect();
        let mut ys: Vec<f64> = valid_points.iter().map(|(_, y)| *y).collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let percentile = |v: &[f64], q: f64| -> f64 {
            let i = ((v.len() - 1) as f64 * q).round() as usize;
            v[i]
        };

        let mut min_x = percentile(&xs, 0.02);
        let mut max_x = percentile(&xs, 0.98);
        let mut min_y = percentile(&ys, 0.02);
        let mut max_y = percentile(&ys, 0.98);

        // Margen del 10%
        let margin_x = (max_x - min_x).max(1.0) * 0.1;
        let margin_y = (max_y - min_y).max(1.0) * 0.1;
        min_x -= margin_x;
        max_x += margin_x;
        min_y -= margin_y;
        max_y += margin_y;

        // Forzar vista cuadrada (proporción 1:1) para no deformar la cónica
        let side = (max_x - min_x).max(max_y - min_y);
        let cx = (min_x + max_x) / 2.0;
        let cy = (min_y + max_y) / 2.0;
        min_x = cx - side / 2.0;
        max_x = cx + side / 2.0;
        min_y = cy - side / 2.0;
        max_y = cy + side / 2.0;

        let root = BitMapBackend::new(filename, (900, 900)).into_drawing_area();
        root.fill(&WHITE)?;

        let mut chart = ChartBuilder::on(&root)
            .caption(self.name, ("sans-serif", 32))
            .margin(20)
            .x_label_area_size(40)
            .y_label_area_size(50)
            .build_cartesian_2d(min_x..max_x, min_y..max_y)?;

        chart
            .configure_mesh()
            .x_desc("x")
            .y_desc("y")
            .axis_desc_style(("sans-serif", 16))
            .label_style(("sans-serif", 12))
            .draw()?;

        // Dividir en segmentos para no unir las dos ramas de la hipérbola
        // con una línea recta en medio
        let jump_threshold = side * 0.15;
        let mut segments: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut current: Vec<(f64, f64)> = Vec::new();

        for pt in valid_points.iter().copied() {
            if let Some(&(px, py)) = current.last() {
                let dx = pt.0 - px;
                let dy = pt.1 - py;
                if dx * dx + dy * dy > jump_threshold * jump_threshold {
                    if current.len() > 1 {
                        segments.push(std::mem::take(&mut current));
                    } else {
                        current.clear();
                    }
                }
            }
            current.push(pt);
        }
        if current.len() > 1 {
            segments.push(current);
        }

        for seg in &segments {
            chart.draw_series(LineSeries::new(
                seg.iter().copied(),
                RED.mix(0.9).stroke_width(2),
            ))?;
        }

        // Marcar el centro (si existe)
        if let Some((h, k)) = self.center() {
            if h >= min_x && h <= max_x && k >= min_y && k <= max_y {
                chart.draw_series(std::iter::once(Circle::new(
                    (h, k),
                    5,
                    BLUE.filled(),
                )))?;
            }
        }

        root.present()?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. ELIPSE: 9x² + 25y² - 225 = 0  →  x²/25 + y²/9 = 1
    let elipse = Conic::new(9.0, 0.0, 25.0, 0.0, 0.0, -225.0, "Elipse");
    elipse.render_to_file("elipse.png")?;
    println!("✅ Imagen generada: elipse.png");

    // 2. HIPÉRBOLA: x² - y² - 1 = 0
    let hiperbola = Conic::new(1.0, 0.0, -1.0, 0.0, 0.0, -1.0, "Hipérbola");
    hiperbola.render_to_file("hiperbola.png")?;
    println!("✅ Imagen generada: hiperbola.png");

    // 3. PARÁBOLA: y² - 4x = 0
    let parabola = Conic::new(0.0, 0.0, 1.0, -4.0, 0.0, 0.0, "Parábola");
    parabola.render_to_file("parabola.png")?;
    println!("✅ Imagen generada: parabola.png");

    Ok(())
}