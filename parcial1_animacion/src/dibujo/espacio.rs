//! El espacio 3D, listo para dibujar (como en `tarea7_animacion`):
//! z hacia arriba, xy es el "piso" y la cámara da vueltas despacio.
//!
//! plotters pone su segundo eje vertical, así que (x, y, z) se dibuja como
//! (x, z, y).  Las caras translúcidas se pintan de atrás hacia adelante
//! (algoritmo del pintor); en plotters, profundidad mayor = más lejos.

use super::{brillo, etiqueta, flecha, Res};
use crate::algebra::{escala3, resta3, suma3, P3};
use crate::estilo::{DIM, GRID, PANEL, TEXT};
use plotters::coord::ranged3d::Cartesian3d;
use plotters::coord::types::RangedCoordf64;
use plotters::coord::Shift;
use plotters::prelude::*;

pub type Grafica3<'a, DB> =
    ChartContext<'a, DB, Cartesian3d<RangedCoordf64, RangedCoordf64, RangedCoordf64>>;
pub type P3d = (f64, f64, f64);

/// De (x, y, z) a las coordenadas de plotters: (x, z, y)
pub fn a3(p: &P3) -> P3d {
    (p[0], p[2], p[1])
}

pub struct Espacio<'a, DB: DrawingBackend> {
    pub ch: Grafica3<'a, DB>,
    pub caja: [(f64, f64); 3],
}

/// La caja debe ser CÚBICA (mismo largo en x, y, z): si no, plotters estira
/// un eje más que otro y los ángulos rectos se ven chuecos.
pub fn nuevo<'a, DB: DrawingBackend>(
    area: &'a DrawingArea<DB, Shift>,
    caja: [(f64, f64); 3],
    yaw: f64,
) -> Res<Espacio<'a, DB>>
where
    DB::ErrorType: 'static,
{
    let r = caja;
    let mut ch = ChartBuilder::on(area).margin(14).build_cartesian_3d(
        r[0].0..r[0].1,
        r[2].0..r[2].1,
        r[1].0..r[1].1,
    )?;
    ch.with_projection(|mut pb| {
        pb.yaw = yaw;
        pb.pitch = 0.32;
        pb.scale = 0.82;
        pb.into_matrix()
    });
    ch.configure_axes()
        .light_grid_style(GRID.mix(0.5))
        .bold_grid_style(GRID)
        .axis_panel_style(PANEL)
        .max_light_lines(1)
        .label_style(("sans-serif", 12).into_font().color(&DIM))
        .x_labels(5)
        .y_labels(5)
        .z_labels(5)
        .draw()?;
    Ok(Espacio { ch, caja })
}

impl<DB: DrawingBackend> Espacio<'_, DB>
where
    DB::ErrorType: 'static,
{
    /// Ejes x, y, z por el origen, con su nombre en el extremo positivo
    pub fn ejes(&mut self) -> Res {
        for (e, nombre) in ["x", "y", "z"].iter().enumerate() {
            let (mut a, mut b) = ([0.0; 3], [0.0; 3]);
            a[e] = self.caja[e].0;
            b[e] = self.caja[e].1;
            self.ch.draw_series(std::iter::once(PathElement::new(
                vec![a3(&a), a3(&b)],
                DIM.mix(0.75).stroke_width(1),
            )))?;
            etiqueta(
                &mut self.ch,
                a3(&b),
                nombre,
                (8, -10),
                (20, &TEXT.to_rgba()),
            )?;
        }
        Ok(())
    }

    /// Profundidad proyectada de un punto (mayor = más lejos de la cámara)
    pub fn profundidad(&self, p: &P3) -> i32 {
        let (x, y, z) = a3(p);
        self.ch.as_coord_spec().projected_depth(&x, &y, &z)
    }

    pub fn flecha(&mut self, a: P3, b: P3, color: &impl Color, alfa: f64) -> Res {
        flecha(&mut self.ch, a3(&a), a3(&b), color, (3, alfa))
    }

    /// Flecha que crece de a hacia b (t de 0 a 1)
    pub fn flecha_crece(&mut self, a: P3, b: P3, color: &impl Color, t: f64) -> Res {
        if t <= 0.0 {
            return Ok(());
        }
        let fin = suma3(a, escala3(t, resta3(b, a)));
        flecha(
            &mut self.ch,
            a3(&a),
            a3(&fin),
            color,
            (3, t.min(1.0).sqrt()),
        )
    }

    pub fn punto(&mut self, p: P3, color: &impl Color, nombre: &str, alfa: f64) -> Res {
        brillo(&mut self.ch, a3(&p), color, alfa)?;
        etiqueta(
            &mut self.ch,
            a3(&p),
            nombre,
            (14, -18),
            (19, &color.mix(alfa)),
        )
    }

    pub fn texto(&mut self, p: P3, texto: &str, d: (i32, i32), tam: u32, color: &RGBAColor) -> Res {
        etiqueta(&mut self.ch, a3(&p), texto, d, (tam, color))
    }

    /// Polilínea en 3D
    pub fn linea(&mut self, puntos: &[P3], estilo: ShapeStyle) -> Res {
        self.ch.draw_series(std::iter::once(PathElement::new(
            puntos.iter().map(a3).collect::<Vec<_>>(),
            estilo,
        )))?;
        Ok(())
    }

    /// Polígonos translúcidos, del más lejano al más cercano
    pub fn caras(&mut self, caras: &[(Vec<P3>, RGBAColor)]) -> Res {
        let mut orden: Vec<(i64, usize)> = caras
            .iter()
            .enumerate()
            .map(|(i, (c, _))| {
                let d: i64 = c.iter().map(|p| self.profundidad(p) as i64).sum();
                (d / c.len() as i64, i)
            })
            .collect();
        orden.sort_by_key(|(d, _)| std::cmp::Reverse(*d));
        for (_, i) in orden {
            let (c, color) = &caras[i];
            self.ch.draw_series(std::iter::once(Polygon::new(
                c.iter().map(a3).collect::<Vec<_>>(),
                color.filled(),
            )))?;
        }
        Ok(())
    }
}
