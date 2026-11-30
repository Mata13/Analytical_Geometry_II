//! Un cuadro completo (1120 × 630):
//!
//! ┌──────────────── cabecera: curva → superficie ────────────────┐
//! │  espacio 3D: la curva gira y   │  plano 2D: la curva, el      │
//! │  la superficie va naciendo;    │  círculo de P o los cortes   │
//! │  luego el plano de corte       ├──────────────────────────────┤
//! │                                │  texto de la fase + avance   │
//! └────────────────────────────────┴──────────────────────────────┘
//!
//! Es genérico sobre el backend: el mismo código pinta el GIF y los PNG.

mod espacio;
mod info;
mod plano;

use crate::escena::Escena;
use crate::estilo::{gradiente, sobre_panel, BG, DIM, TEXT};
use crate::guion::Estado;
use crate::texto::cabecera;
use plotters::coord::{CoordTranslate, Shift};
use plotters::prelude::*;
use std::error::Error;

pub type Res<T = ()> = Result<T, Box<dyn Error>>;

const ALTO_CABECERA: u32 = 80;
const ANCHO_ESPACIO: u32 = 560;
const ALTO_PLANO: u32 = 330;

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
    let (izq, der) = cuerpo.split_horizontally(ANCHO_ESPACIO);
    let (plano_2d, texto) = der.split_vertically(ALTO_PLANO);

    dibujar_cabecera(&arriba, esc)?;
    espacio::dibujar(&izq, esc, est)?;
    plano::dibujar(&plano_2d, esc, est)?;
    info::dibujar(&texto, esc, est)?;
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

/// Cómo pintar el halo del neón
#[derive(Clone, Copy)]
enum Halo {
    /// Opaco, mezclado con el fondo del panel: en 2D las curvas de muchos
    /// segmentos cortos no se ven "peludas"
    Opaco,
    /// Translúcido: en 3D deja ver la superficie que queda detrás
    Translucido,
}

/// Línea con efecto neón (halo ancho, capa media y núcleo), en 2D o 3D.
fn neon<DB: DrawingBackend, CT: CoordTranslate>(
    ch: &mut ChartContext<DB, CT>,
    lineas: &[Vec<CT::From>],
    color: &impl Color,
    nucleo: &impl Color,
    (ancho, halo): (u32, Halo),
) -> Res
where
    DB::ErrorType: 'static,
    CT::From: Clone + 'static,
{
    let capas = match halo {
        Halo::Opaco => [
            sobre_panel(color, 0.3).stroke_width(ancho),
            sobre_panel(color, 0.85).stroke_width(ancho / 2),
        ],
        Halo::Translucido => [
            color.mix(0.25).stroke_width(ancho),
            color.mix(0.75).stroke_width(ancho / 2),
        ],
    };
    for estilo in [capas[0], capas[1], nucleo.stroke_width(2)] {
        ch.draw_series(lineas.iter().map(|l| PathElement::new(l.clone(), estilo)))?;
    }
    Ok(())
}
