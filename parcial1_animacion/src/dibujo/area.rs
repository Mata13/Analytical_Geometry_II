//! Problema 1 i): el paralelogramo en el plano.
//!
//! Fase 2 al estilo "la matriz deforma el plano": la rejilla y el cuadrado
//! unitario se deforman con (1 − s)I + sM hasta volverse el paralelogramo;
//! el relleno cambia de color cuando el área con signo cambia de signo.

use super::lienzo::{self, Lienzo};
use super::Res;
use crate::algebra::{aplicar, det_m2, hacia, resta2, suma2};
use crate::conica::{Recta, P2};
use crate::estilo::{gradiente, CIAN, DIM, MAGENTA, ORO, TEXT, VERDE};
use crate::guion::Estado;
use crate::problemas::area::{deslizamiento, Area};
use plotters::coord::Shift;
use plotters::prelude::*;

/// Líneas de la rejilla que se deforma: x = i, y = j con |i|, |j| ≤ N
const N: i32 = 4;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Area, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(area, "Plano xy  ·  área = |det(a, b)|")?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana())?;
    lz.ejes()?;

    match est.fase {
        0 => vectores(&mut lz, p, est)?,
        1 => deformacion(&mut lz, p, est)?,
        _ => deslizar(&mut lz, p, est)?,
    }
    Ok(())
}

/// Color del relleno según el signo del área
fn color_signo(d: f64) -> RGBAColor {
    if d >= 0.0 {
        CIAN.to_rgba()
    } else {
        gradiente(0.85).to_rgba()
    }
}

fn vectores<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Area, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let (ta, tb) = (est.tramo(0, 0.0, 0.45), est.tramo(0, 0.45, 0.9));
    lz.flecha_crece((0.0, 0.0), p.a, &MAGENTA, ta)?;
    lz.flecha_crece((0.0, 0.0), p.b, &CIAN, tb)?;
    etiquetas(lz, p, p.b, ta, tb)?;
    // Los otros dos lados, punteados, para cerrar el paralelogramo
    let t = est.tramo(0, 0.85, 1.0);
    if t > 0.0 {
        let ab = suma2(p.a, p.b);
        lz.punteado(p.a, ab, DIM.mix(0.8 * t).stroke_width(1))?;
        lz.punteado(p.b, ab, DIM.mix(0.8 * t).stroke_width(1))?;
    }
    Ok(())
}

fn etiquetas<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Area, b: P2, ta: f64, tb: f64) -> Res
where
    DB::ErrorType: 'static,
{
    let mitad = |q: P2| (q.0 / 2.0, q.1 / 2.0);
    lz.texto(mitad(p.a), "a", (0, -18), 22, &MAGENTA.mix(ta))?;
    lz.texto(mitad(b), "b", (18, 0), 22, &CIAN.mix(tb))?;
    Ok(())
}

fn deformacion<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Area, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let s = est.t(1);
    let m = hacia(&p.matriz(), s);
    let d = det_m2(&m);

    // La meta: el paralelogramo, punteado
    let meta = p.vertices(p.b);
    lz.contorno(&meta, DIM.mix(0.5).stroke_width(1))?;

    // La rejilla deformada (imagen de las rectas x = i, y = j)
    let color_rejilla = gradiente(0.15).mix(0.35);
    let mut lineas = Vec::new();
    for i in -N..=N {
        let i = i as f64;
        let n = N as f64;
        lineas.push(vec![aplicar(&m, (i, -n)), aplicar(&m, (i, n))]);
        lineas.push(vec![aplicar(&m, (-n, i)), aplicar(&m, (n, i))]);
    }
    lz.trazo(&lineas, color_rejilla.stroke_width(1))?;

    // El cuadrado unitario deformado, coloreado por el signo del área
    let cuadro: Vec<P2> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .iter()
        .map(|q| aplicar(&m, *q))
        .collect();
    let col = color_signo(d);
    lz.relleno(&cuadro, &col, 0.33)?;
    lz.contorno(&cuadro, col.mix(0.95).stroke_width(2))?;

    // Las columnas de la matriz: M e1 → a,  M e2 → b
    let (c1, c2) = (aplicar(&m, (1.0, 0.0)), aplicar(&m, (0.0, 1.0)));
    lz.flecha((0.0, 0.0), c1, &MAGENTA, 1.0)?;
    lz.flecha((0.0, 0.0), c2, &CIAN, 1.0)?;
    let (n1, n2) = if s < 0.5 { ("e1", "e2") } else { ("a", "b") };
    let mitad = |q: P2| (q.0 / 2.0, q.1 / 2.0);
    lz.texto(mitad(c1), n1, (0, -18), 20, &MAGENTA.to_rgba())?;
    lz.texto(mitad(c2), n2, (18, 0), 20, &CIAN.to_rgba())?;

    // El área con signo, en un lugar fijo arriba (cuando el cuadro se
    // aplasta no cabe adentro)
    let arriba = ((lz.v.x.0 + lz.v.x.1) / 2.0, lz.v.y.1 - lz.unidad(0.06));
    lz.texto(
        arriba,
        &format!("área con signo = {}", crate::formato::num(d, 2)),
        (0, 0),
        22,
        &col,
    )?;
    Ok(())
}

fn deslizar<DB: DrawingBackend>(lz: &mut Lienzo<DB>, p: &Area, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let sigma = deslizamiento(est.avance);
    let bs = p.b_deslizado(sigma);
    let col = color_signo(p.det());

    // La recta de la base (a) y su paralela por la punta de b: la cima del
    // paralelogramo corre sobre ella
    let dir = {
        let n = crate::algebra::norma2(p.a);
        (p.a.0 / n, p.a.1 / n)
    };
    lz.recta_punteada(
        &Recta {
            punto: (0.0, 0.0),
            dir,
        },
        MAGENTA.mix(0.35).stroke_width(1),
    )?;
    lz.recta_punteada(&Recta { punto: p.b, dir }, CIAN.mix(0.45).stroke_width(1))?;

    // Fantasma del rectángulo (aparece en cuanto se llega a él)
    let llego = est.tramo(2, 0.3, 0.45);
    if llego > 0.0 {
        let rect = p.vertices(p.b_deslizado(1.0));
        lz.contorno(&rect, VERDE.mix(0.6 * llego).stroke_width(2))?;
    }

    // El paralelogramo actual
    let v = p.vertices(bs);
    lz.relleno(&v, &col, 0.3)?;
    lz.curva(
        &[vec![v[0], v[1], v[2], v[3], v[0]]],
        &ORO,
        &crate::estilo::ORO_NUCLEO,
        8,
        1.0,
    )?;
    lz.flecha((0.0, 0.0), p.a, &MAGENTA, 1.0)?;
    lz.flecha((0.0, 0.0), bs, &CIAN, 1.0)?;
    etiquetas(lz, p, bs, 1.0, 1.0)?;

    // La altura: de la punta de b a la recta de a
    let pie = p.pie(bs);
    lz.ch.draw_series([
        PathElement::new(vec![bs, pie], VERDE.mix(0.25).stroke_width(7)),
        PathElement::new(vec![bs, pie], VERDE.stroke_width(2)),
    ])?;
    lz.angulo_recto(pie, resta2(bs, pie), p.a, &VERDE, 1.0)?;
    let medio = ((bs.0 + pie.0) / 2.0, (bs.1 + pie.1) / 2.0);
    lz.texto(
        medio,
        &format!("h = {}", crate::formato::num(p.altura(), 2)),
        (44, 0),
        18,
        &VERDE.to_rgba(),
    )?;
    let centro = suma2((p.a.0 / 2.0, p.a.1 / 2.0), (bs.0 / 2.0, bs.1 / 2.0));
    lz.texto(
        centro,
        &format!("Área {}", crate::formato::corto(p.det().abs(), 2)),
        (0, 0),
        22,
        &TEXT.to_rgba(),
    )?;
    Ok(())
}
