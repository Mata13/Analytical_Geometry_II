//! Un cuadro completo (1120 × 630):
//!
//! ┌──────────────── cabecera: ecuación original ────────────────┐
//! │  plano xy (ejes que giran,    │  gráfica A'(φ), B'(φ), C'(φ) │
//! │  se trasladan, puntos         ├──────────────────────────────┤
//! │  notables, P recorriendo)     │  texto de la fase + avance   │
//! └───────────────────────────────┴──────────────────────────────┘
//!
//! Es genérico sobre el backend: el mismo código pinta el GIF y los PNG.

mod coeficientes;
mod info;
mod plano;
pub mod recorte;

use crate::escena::Escena;
use crate::estilo::{gradiente, BG, DIM, TEXT};
use crate::guion::Estado;
use crate::texto::cabecera;
use plotters::coord::Shift;
use plotters::prelude::*;
use std::error::Error;

pub type Res<T = ()> = Result<T, Box<dyn Error>>;

const ALTO_CABECERA: u32 = 80;
const ANCHO_PLANO: u32 = 600;
const ALTO_COEFICIENTES: u32 = 250;

pub fn dibujar_cuadro<DB: DrawingBackend>(
    root: &DrawingArea<DB, Shift>,
    esc: &Escena,
    est: &Estado,
) -> Res
where
    DB::ErrorType: 'static,
{
    root.fill(&BG)?;
    let (arriba, cuerpo) = root.split_vertically(ALTO_CABECERA);
    let (izq, der) = cuerpo.split_horizontally(ANCHO_PLANO);
    let (graf, info) = der.split_vertically(ALTO_COEFICIENTES);

    dibujar_cabecera(&arriba, esc)?;
    plano::dibujar(&izq, esc, est)?;
    coeficientes::dibujar(&graf, esc, est)?;
    info::dibujar(&info, esc, est)?;
    Ok(())
}

fn dibujar_cabecera<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena) -> Res
where
    DB::ErrorType: 'static,
{
    let (titulo, sub) = cabecera(esc);
    area.draw(&Text::new(
        titulo,
        (24, 10),
        ("sans-serif", 30)
            .into_font()
            .style(FontStyle::Bold)
            .color(&TEXT),
    ))?;
    area.draw(&Text::new(
        sub,
        (24, 48),
        ("sans-serif", 19).into_font().color(&DIM),
    ))?;
    // Filo con el gradiente plasma bajo la cabecera
    let (w, h) = area.dim_in_pixel();
    let pasos = 112;
    for i in 0..pasos {
        let x0 = (w as i32 * i) / pasos;
        let x1 = (w as i32 * (i + 1)) / pasos;
        let col = gradiente(i as f64 / (pasos - 1) as f64);
        area.draw(&Rectangle::new(
            [(x0, h as i32 - 3), (x1, h as i32 - 1)],
            col.mix(0.8).filled(),
        ))?;
    }
    Ok(())
}
