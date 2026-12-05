//! Problema 6: rotar π/3 la hipérbola x²/9 − y²/4 = 1.
//!
//! Colores del enunciado: ANTES, ejes negros y cónica azul; DESPUÉS, ejes
//! verdes y cónica roja.  Aquí sí se mueve la curva (a diferencia de la
//! Tarea 6): gira junto con sus ejes x', y', sus focos y sus asíntotas.
//! La azul se queda en su lugar para comparar.

use super::lienzo::{self, Lienzo};
use super::Res;
use crate::conica::{rotar, Recta, P2};
use crate::estilo::{
    gradiente, sobre_panel, AZUL, AZUL_NUCLEO, CIAN, HALO_NEGRO, NEGRO, ROJO, ROJO_NUCLEO, TEXT,
    VERDE,
};
use crate::guion::Estado;
use crate::problemas::giro::Giro;
use plotters::coord::Shift;
use plotters::prelude::*;
use std::f64::consts::FRAC_PI_2;

/// Copias fantasma que deja el giro
const FANTASMAS: usize = 5;

/// Mezcla de dos colores: t = 0 da `a`, t = 1 da `b`
fn entre(a: RGBColor, b: RGBColor, t: f64) -> RGBColor {
    let m = |x: u8, y: u8| (x as f64 + t * (y as f64 - x as f64)).round() as u8;
    RGBColor(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Giro, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(
        area,
        "Plano xy  ·  antes: azul y ejes negros  ·  después: roja y ejes verdes",
    )?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana)?;
    let phi = p.phi(est);
    let t = est.t(1);

    // Ejes x, y: NEGROS con halo claro (si no, no se verían en el fondo)
    for (dir, nombre) in [((1.0, 0.0), "x"), ((0.0, 1.0), "y")] {
        eje_negro(&mut lz, dir, nombre, NEGRO, &TEXT.to_rgba())?;
    }

    // Fantasmas del giro
    for j in 1..FANTASMAS {
        let f = j as f64 / FANTASMAS as f64;
        if f > t {
            break;
        }
        let copia = girar_ramas(&p.ramas0, p.theta * f);
        lz.trazo(&copia, gradiente(f).mix(0.35).stroke_width(1))?;
    }

    // La original azul (con sus asíntotas), siempre a la vista
    let alfa_azul = if est.desde(1) { 0.75 } else { 1.0 };
    for r in &p.el0.asintotas {
        lz.recta_punteada(r, AZUL.mix(0.55 * alfa_azul).stroke_width(1))?;
    }
    lz.curva(&p.ramas0, &AZUL, &AZUL_NUCLEO, 9, alfa_azul)?;
    if est.fase == 0 {
        let a = est.tramo(0, 0.3, 0.9);
        for (q, n) in p.el0.vertices.iter().zip(["V2", "V1"]) {
            lz.punto(*q, &AZUL, n, (0.0, -1.0), a)?;
        }
        for (q, n) in p.el0.focos.iter().zip(["F2", "F1"]) {
            lz.punto(*q, &CIAN, n, (0.0, 1.0), a)?;
        }
    }

    // Lo que gira: ejes x', y' (de negro a verde) y la curva (de azul a roja)
    if est.desde(1) {
        let col_ejes = entre(NEGRO, VERDE, t);
        for (ang, nombre) in [(phi, "x'"), (phi + FRAC_PI_2, "y'")] {
            eje_negro(
                &mut lz,
                (ang.cos(), ang.sin()),
                nombre,
                col_ejes,
                &entre(TEXT, VERDE, t).to_rgba(),
            )?;
        }
        let col = entre(AZUL, ROJO, t);
        let nucleo = entre(AZUL_NUCLEO, ROJO_NUCLEO, t);
        for r in &p.el0.asintotas {
            let girada = Recta {
                punto: (0.0, 0.0),
                dir: rotar(r.dir, phi),
            };
            lz.recta_punteada(&girada, col.mix(0.75).stroke_width(2))?;
        }
        lz.curva(&girar_ramas(&p.ramas0, phi), &col, &nucleo, 10, 1.0)?;
        // El ángulo
        if phi > 0.02 {
            let r = lz.unidad(0.14);
            lz.arco((0.0, 0.0), r, 0.0, phi, &VERDE, 1.0)?;
            let m = phi / 2.0;
            lz.texto(
                (1.4 * r * m.cos(), 1.4 * r * m.sin()),
                "θ",
                (0, 0),
                22,
                &VERDE.to_rgba(),
            )?;
        }
        // El vértice viaja (para seguirlo con la vista)
        if est.fase == 1 {
            let v = rotar(p.el0.vertices[1], phi);
            lz.punto(v, &col, "V", (0.0, -1.0), 1.0)?;
        }
    }

    // Fase 3 en adelante: los elementos nuevos
    let te = est.tramo(2, 0.0, 0.6);
    if te > 0.0 {
        for r in &p.el1.asintotas {
            lz.recta_punteada(r, CIAN.mix(0.8 * te).stroke_width(2))?;
        }
        let w = p.k1.w;
        for (q, n) in p.el1.vertices.iter().zip(["V2'", "V1'"]) {
            lz.punto(*q, &ROJO, n, w, te)?;
        }
        for (q, n) in p.el1.focos.iter().zip(["F2'", "F1'"]) {
            lz.punto(*q, &CIAN, n, (-w.0, -w.1), te)?;
        }
    }

    if est.fase == 3 {
        definicion(&mut lz, p, est)?;
    }
    Ok(())
}

/// Un eje por el origen con "neón invertido": halo claro y núcleo del color
fn eje_negro<DB: DrawingBackend>(
    lz: &mut Lienzo<DB>,
    dir: P2,
    nombre: &str,
    color: RGBColor,
    color_texto: &RGBAColor,
) -> Res
where
    DB::ErrorType: 'static,
{
    let r = Recta {
        punto: (0.0, 0.0),
        dir,
    };
    lz.recta(&r, sobre_panel(&HALO_NEGRO, 0.55).stroke_width(7))?;
    lz.recta(&r, color.stroke_width(3))?;
    lz.nombre_eje((0.0, 0.0), dir, nombre, color_texto)
}

fn girar_ramas(ramas: &[Vec<P2>], phi: f64) -> Vec<Vec<P2>> {
    ramas
        .iter()
        .map(|r| r.iter().map(|q| rotar(*q, phi)).collect())
        .collect()
}

/// Fase 4: P recorre la roja;  |PF1 − PF2| = 2a
fn definicion<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Giro, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let (q, estela) = p.punto_p(est.avance);
    lz.ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), ROJO_NUCLEO.stroke_width(5))),
    )?;
    lz.ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), WHITE.stroke_width(2))),
    )?;
    for (f, col) in [
        (p.el1.focos[0], gradiente(0.2).to_rgba()),
        (p.el1.focos[1], CIAN.to_rgba()),
    ] {
        lz.ch.draw_series([
            PathElement::new(vec![q, f], col.mix(0.25).stroke_width(8)),
            PathElement::new(vec![q, f], col.mix(0.95).stroke_width(3)),
        ])?;
    }
    lz.ch.draw_series([
        Circle::new(q, 14, WHITE.mix(0.25).filled()),
        Circle::new(q, 6, WHITE.filled()),
    ])?;
    lz.texto(q, "P", (14, -22), 20, &TEXT.to_rgba())
}
