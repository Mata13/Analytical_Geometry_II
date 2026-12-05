//! Un cuadro completo (1120 × 630):
//!
//! ┌──────────────── cabecera: problema y enunciado ──────────────┐
//! │  la figura: plano xy o         │  pizarra: la cuenta, que se  │
//! │  espacio 3D (cada problema     │  va escribiendo              │
//! │  tiene la suya)                ├──────────────────────────────┤
//! │                                │  texto de la fase + avance   │
//! └────────────────────────────────┴──────────────────────────────┘
//!
//! Es genérico sobre el backend: el mismo código pinta el GIF y los PNG.

mod area;
mod espacio;
mod giro;
mod lienzo;
mod plano3d;
mod rectas;
mod reflexion;
mod rotacion;
mod traslacion;
mod volumen;

use crate::estilo::{gradiente, sobre_panel, BG, DIM, GRID, PANEL, TEXT};
use crate::guion::Estado;
use crate::problemas::Escena;
use crate::texto::{color_actual, Barras, Contenido, Renglon};
use plotters::coord::{CoordTranslate, Shift};
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use std::error::Error;

pub type Res<T = ()> = Result<T, Box<dyn Error>>;

const ALTO_CABECERA: u32 = 80;
const ANCHO_FIGURA: u32 = 600;
const ALTO_PIZARRA: u32 = 296;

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
    let (izq, der) = cuerpo.split_horizontally(ANCHO_FIGURA);
    let (pizarra, info) = der.split_vertically(ALTO_PIZARRA);

    dibujar_cabecera(&arriba, esc)?;
    match esc {
        Escena::Area(p) => area::dibujar(&izq, p, est)?,
        Escena::Volumen(p) => volumen::dibujar(&izq, p, est)?,
        Escena::Recta(p) => rectas::dibujar(&izq, p, est)?,
        Escena::Plano(p) => plano3d::dibujar(&izq, p, est)?,
        Escena::Rotacion(p) => rotacion::dibujar(&izq, p, est)?,
        Escena::Reflexion(p) => reflexion::dibujar(&izq, p, est)?,
        Escena::Traslacion(p) => traslacion::dibujar(&izq, p, est)?,
        Escena::Giro(p) => giro::dibujar(&izq, p, est)?,
    }
    dibujar_pizarra(&pizarra, &esc.pizarra(est))?;
    dibujar_info(&info, esc, est)?;
    Ok(())
}

fn dibujar_cabecera<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena) -> Res
where
    DB::ErrorType: 'static,
{
    let (titulo, sub) = esc.cabecera();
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

// ------------------------------------------------------------------ pizarra

/// Ancho de una columna de matriz.  Se calcula con una regla fija (no se
/// mide el texto) para que salga igual en Windows y en la vista previa.
fn ancho_columna(filas: &[Vec<String>], tam: u32) -> i32 {
    let mas_larga = filas
        .iter()
        .flatten()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(1);
    (0.56 * tam as f64 * mas_larga as f64) as i32 + 18
}

fn dibujar_pizarra<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, renglones: &[Renglon]) -> Res
where
    DB::ErrorType: 'static,
{
    area.draw(&Text::new(
        "Pizarra  ·  la cuenta paso a paso",
        (16, 6),
        ("sans-serif", 17).into_font().color(&DIM),
    ))?;
    let (w, h) = area.dim_in_pixel();
    let (x0, y0, x1, y1) = (8, 30, w as i32 - 14, h as i32 - 4);
    area.draw(&Rectangle::new([(x0, y0), (x1, y1)], PANEL.filled()))?;
    area.draw(&Rectangle::new([(x0, y0), (x1, y1)], GRID.stroke_width(1)))?;

    let mut y = y0 + 10;
    for r in renglones {
        let paso = r.tam as i32 + 9;
        let alto = if r.alto() > 1 {
            r.alto() as i32 * paso + 4
        } else {
            r.tam as i32 + 12
        };
        let medio = y + alto / 2;
        if r.alfa > 0.0 {
            for p in &r.piezas {
                let color = p.color.mix(r.alfa * p.color.alpha());
                let x = x0 + 12 + p.x;
                match &p.contenido {
                    Contenido::Texto { texto, negrita } => {
                        let fuente = ("sans-serif", r.tam).into_font();
                        let fuente = if *negrita {
                            fuente.style(FontStyle::Bold)
                        } else {
                            fuente
                        };
                        area.draw(&Text::new(
                            texto.clone(),
                            (x, medio),
                            fuente.color(&color).pos(Pos::new(HPos::Left, VPos::Center)),
                        ))?;
                    }
                    Contenido::Matriz { filas, barras } => {
                        matriz(area, (x, medio), filas, *barras, r.tam, paso, &color)?;
                    }
                }
            }
        }
        y += alto;
    }
    Ok(())
}

/// Una matriz centrada verticalmente en `(x, medio)`.  Las columnas se
/// centran, como se escriben a mano.
fn matriz<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    (x, medio): (i32, i32),
    filas: &[Vec<String>],
    barras: Barras,
    tam: u32,
    paso: i32,
    color: &RGBAColor,
) -> Res
where
    DB::ErrorType: 'static,
{
    let n = filas.len() as i32;
    let cols = filas.first().map_or(0, Vec::len) as i32;
    let ancho = ancho_columna(filas, tam);
    let arriba = medio - n * paso / 2;
    let (izq, der) = (x, x + 8 + cols * ancho);
    let (ya, yb) = (arriba - 2, arriba + n * paso + 2);
    let trazo = color.stroke_width(2);
    for xb in [izq, der] {
        area.draw(&PathElement::new(vec![(xb, ya), (xb, yb)], trazo))?;
    }
    if barras == Barras::Corchete {
        for (xb, d) in [(izq, 6), (der, -6)] {
            for yy in [ya, yb] {
                area.draw(&PathElement::new(vec![(xb, yy), (xb + d, yy)], trazo))?;
            }
        }
    }
    for (i, fila) in filas.iter().enumerate() {
        for (j, e) in fila.iter().enumerate() {
            area.draw(&Text::new(
                e.clone(),
                (
                    izq + 4 + j as i32 * ancho + ancho / 2,
                    arriba + i as i32 * paso + paso / 2,
                ),
                ("sans-serif", tam)
                    .into_font()
                    .color(color)
                    .pos(Pos::new(HPos::Center, VPos::Center)),
            ))?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ info

fn dibujar_info<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    esc: &Escena,
    est: &Estado,
) -> Res
where
    DB::ErrorType: 'static,
{
    let mut y = 12;
    for l in esc.info(est) {
        let fuente = ("sans-serif", l.tam).into_font();
        let fuente = if l.negrita {
            fuente.style(FontStyle::Bold)
        } else {
            fuente
        };
        area.draw(&Text::new(l.texto, (18, y), fuente.color(&l.color)))?;
        y += l.tam as i32 + 10;
    }

    // Barra de avance de toda la animación
    let (w, h) = area.dim_in_pixel();
    let color = color_actual(est);
    let (x0, x1, yb) = (18, w as i32 - 26, h as i32 - 40);
    area.draw(&Rectangle::new([(x0, yb), (x1, yb + 6)], GRID.filled()))?;
    let xc = x0 + ((x1 - x0) as f64 * est.total) as i32;
    area.draw(&Rectangle::new([(x0, yb), (xc, yb + 6)], color.filled()))?;
    area.draw(&Circle::new((xc, yb + 3), 7, WHITE.filled()))?;

    // Nombres de las fases (la actual resaltada)
    let fases = esc.fases();
    let paso = (x1 - x0) / fases.len() as i32;
    for (i, f) in fases.iter().enumerate() {
        let fuente = ("sans-serif", 15).into_font();
        let fuente = if i == est.fase {
            fuente.style(FontStyle::Bold).color(&color)
        } else {
            fuente.color(&DIM)
        };
        let texto = format!("{} {}", i + 1, f.nombre);
        area.draw(&Text::new(texto, (x0 + i as i32 * paso, yb + 14), fuente))?;
    }
    Ok(())
}

// ------------------------------------------------------------------ comunes

/// Cómo pintar el halo del neón
#[derive(Clone, Copy)]
pub enum Halo {
    /// Opaco, mezclado con el fondo del panel: en 2D las curvas de muchos
    /// segmentos cortos no se ven "peludas"
    Opaco,
    /// Translúcido: en 3D deja ver lo que queda detrás
    Translucido,
}

/// Línea con efecto neón (halo ancho, capa media y núcleo), en 2D o 3D.
/// `alfa` desvanece todo junto (para que las cosas "aparezcan").
pub fn neon<DB: DrawingBackend, CT: CoordTranslate>(
    ch: &mut ChartContext<DB, CT>,
    lineas: &[Vec<CT::From>],
    color: &impl Color,
    nucleo: &impl Color,
    (ancho, halo, alfa): (u32, Halo, f64),
) -> Res
where
    DB::ErrorType: 'static,
    CT::From: Clone + 'static,
{
    if alfa <= 0.0 {
        return Ok(());
    }
    let capas = match halo {
        Halo::Opaco => [
            sobre_panel(color, 0.3 * alfa).stroke_width(ancho),
            sobre_panel(color, 0.85 * alfa).stroke_width(ancho / 2),
            sobre_panel(nucleo, alfa).stroke_width(2),
        ],
        Halo::Translucido => [
            color.mix(0.25 * alfa).stroke_width(ancho),
            color.mix(0.75 * alfa).stroke_width(ancho / 2),
            nucleo.mix(alfa).stroke_width(2),
        ],
    };
    for estilo in capas {
        ch.draw_series(lineas.iter().map(|l| PathElement::new(l.clone(), estilo)))?;
    }
    Ok(())
}

/// Flecha de `a` a `b` con efecto neón y punta triangular.  La punta se
/// calcula en PIXELES (después de proyectar), así sirve igual en 2D y en 3D.
pub fn flecha<DB: DrawingBackend, CT: CoordTranslate>(
    ch: &mut ChartContext<DB, CT>,
    a: CT::From,
    b: CT::From,
    color: &impl Color,
    (ancho, alfa): (u32, f64),
) -> Res
where
    DB::ErrorType: 'static,
    CT::From: Clone + 'static,
{
    if alfa <= 0.0 {
        return Ok(());
    }
    let (pa, pb) = {
        let c = ch.as_coord_spec();
        (c.translate(&a), c.translate(&b))
    };
    let (dx, dy) = ((pb.0 - pa.0) as f64, (pb.1 - pa.1) as f64);
    let largo = dx.hypot(dy);
    if largo < 2.0 {
        return Ok(());
    }
    let (ux, uy) = (dx / largo, dy / largo);
    // La punta no puede ser más larga que media flecha
    let lp = (5.0 + 3.0 * ancho as f64).min(0.5 * largo);
    let ap = 0.55 * lp;
    let base = (-lp * ux, -lp * uy);
    let punta = vec![
        (0, 0),
        ((base.0 - ap * uy) as i32, (base.1 + ap * ux) as i32),
        ((base.0 + ap * uy) as i32, (base.1 - ap * ux) as i32),
    ];
    // El cuerpo termina donde empieza la punta, para que no la tape
    neon(
        ch,
        &[vec![a, b.clone()]],
        color,
        &WHITE,
        (ancho + 6, Halo::Translucido, alfa),
    )?;
    ch.draw_series(std::iter::once(
        EmptyElement::at(b.clone()) + Polygon::new(punta.clone(), color.mix(alfa).filled()),
    ))?;
    ch.draw_series(std::iter::once(
        EmptyElement::at(b) + PathElement::new(punta_cerrada(punta), WHITE.mix(0.8 * alfa)),
    ))?;
    Ok(())
}

fn punta_cerrada(mut p: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    p.push(p[0]);
    p
}

/// Etiqueta en negritas junto a un punto, desplazada `(dx, dy)` pixeles y
/// centrada en ese lugar.
pub fn etiqueta<DB: DrawingBackend, CT: CoordTranslate>(
    ch: &mut ChartContext<DB, CT>,
    p: CT::From,
    texto: &str,
    (dx, dy): (i32, i32),
    (tam, color): (u32, &RGBAColor),
) -> Res
where
    DB::ErrorType: 'static,
    CT::From: Clone + 'static,
{
    if color.alpha() <= 0.0 {
        return Ok(());
    }
    ch.draw_series(std::iter::once(
        EmptyElement::at(p)
            + Text::new(
                texto.to_string(),
                (dx, dy),
                ("sans-serif", tam)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(color)
                    .pos(Pos::new(HPos::Center, VPos::Center)),
            ),
    ))?;
    Ok(())
}

/// Un punto que "brota": un anillo que se encoge mientras aparece
pub fn brillo<DB: DrawingBackend, CT: CoordTranslate>(
    ch: &mut ChartContext<DB, CT>,
    p: CT::From,
    color: &impl Color,
    alfa: f64,
) -> Res
where
    DB::ErrorType: 'static,
    CT::From: Clone + 'static,
{
    if alfa <= 0.0 {
        return Ok(());
    }
    let anillo = 11 + (22.0 * (1.0 - alfa)) as i32;
    ch.draw_series([
        Circle::new(p.clone(), anillo, color.mix(0.8 * alfa).stroke_width(2)),
        Circle::new(p.clone(), 11, color.mix(0.3 * alfa).filled()),
        Circle::new(p.clone(), 5, color.mix(alfa).filled()),
        Circle::new(p, 2, WHITE.mix(alfa).filled()),
    ])?;
    Ok(())
}
