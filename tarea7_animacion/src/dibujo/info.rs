//! Panel derecho de abajo: los renglones de `texto.rs` y la barra de avance.

use super::Res;
use crate::escena::Escena;
use crate::estilo::{DIM, GRID};
use crate::guion::{Estado, Fase};
use crate::texto::{color_actual, panel};
use plotters::coord::Shift;
use plotters::prelude::*;

const NOMBRES: [(Fase, &str); 3] = [
    (Fase::Curva, "Curva"),
    (Fase::Giro, "Giro"),
    (Fase::Cortes, "Cortes"),
];

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let mut y = 8;
    for l in panel(esc, est) {
        let fuente = ("sans-serif", l.tam).into_font();
        let fuente = if l.negrita {
            fuente.style(FontStyle::Bold)
        } else {
            fuente
        };
        area.draw(&Text::new(l.texto, (18, y), fuente.color(&l.color)))?;
        y += l.tam as i32 + 9;
    }

    // Barra de avance de toda la animación y nombres de las fases
    let (w, h) = area.dim_in_pixel();
    let color = color_actual(est);
    let (x0, x1, yb) = (18, w as i32 - 26, h as i32 - 40);
    area.draw(&Rectangle::new([(x0, yb), (x1, yb + 6)], GRID.filled()))?;
    let xc = x0 + ((x1 - x0) as f64 * est.total) as i32;
    area.draw(&Rectangle::new([(x0, yb), (xc, yb + 6)], color.filled()))?;
    area.draw(&Circle::new((xc, yb + 3), 7, WHITE.filled()))?;
    let paso = (x1 - x0) / NOMBRES.len() as i32;
    for (i, (fase, nombre)) in NOMBRES.iter().enumerate() {
        let fuente = ("sans-serif", 15).into_font();
        let fuente = if *fase == est.fase {
            fuente.style(FontStyle::Bold).color(&color)
        } else {
            fuente.color(&DIM)
        };
        let texto = format!("{} {}", fase.numero(), nombre);
        area.draw(&Text::new(texto, (x0 + i as i32 * paso, yb + 14), fuente))?;
    }
    Ok(())
}
