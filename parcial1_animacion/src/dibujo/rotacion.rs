//! Problema 4 a): la rotación.
//!   Fase 1: v y w en la misma circunferencia.
//!   Fase 2: TODO el plano (rejilla, e1, e2, v) gira φ de 0 a θ.
//!   Fase 3: R v = 5·R e1 + 3·R e2, punta con cola.

use super::lienzo;
use super::Res;
use crate::algebra::{aplicar, escala2, norma2, rotacion, suma2};
use crate::estilo::{gradiente, CIAN, DIM, MAGENTA, ORO, TEXT, VERDE};
use crate::guion::Estado;
use crate::problemas::rotacion::Rotacion;
use plotters::coord::Shift;
use plotters::prelude::*;

/// Rejilla que gira: rectas x = i, y = j con |i|, |j| ≤ N
const N: i32 = 9;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Rotacion, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(area, "Plano xy  ·  girar todo el plano un ángulo θ")?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana())?;
    lz.ejes()?;
    let o = (0.0, 0.0);
    let theta = p.theta();
    let phi = theta * est.t(1);
    let r = rotacion(phi);
    let radio = norma2(p.v);

    // La circunferencia de radio |v|
    lz.circulo(
        o,
        radio,
        DIM.mix(0.55 * est.tramo(0, 0.6, 1.0)).stroke_width(1),
    )?;

    // Fase 2: la rejilla girada
    if est.desde(1) {
        let col = gradiente(0.15 + 0.4 * est.t(1)).mix(0.2);
        let n = N as f64;
        let mut lineas = Vec::new();
        for i in -N..=N {
            let i = i as f64;
            lineas.push(vec![aplicar(&r, (i, -n)), aplicar(&r, (i, n))]);
            lineas.push(vec![aplicar(&r, (-n, i)), aplicar(&r, (n, i))]);
        }
        lz.trazo(&lineas, col.stroke_width(1))?;
        // El arco que recorre v
        if phi > 0.01 {
            let a0 = p.v.1.atan2(p.v.0);
            lz.arco(o, radio, a0, a0 + phi, &gradiente(0.6), 1.0)?;
            let am = a0 + phi / 2.0;
            lz.texto(
                (0.55 * radio * am.cos(), 0.55 * radio * am.sin()),
                "φ",
                (0, 0),
                22,
                &gradiente(0.6).to_rgba(),
            )?;
        }
    }

    // v y w
    let tv = est.tramo(0, 0.0, 0.45);
    let tw = est.tramo(0, 0.4, 0.85);
    lz.flecha_crece(o, p.w, &CIAN, tw)?;
    lz.texto(escala2(1.1, p.w), "w", (0, -14), 22, &CIAN.mix(tw))?;
    lz.flecha_crece(
        o,
        p.v,
        &MAGENTA.mix(if est.desde(1) { 0.45 } else { 1.0 }),
        tv,
    )?;
    lz.texto(escala2(1.1, p.v), "v", (10, -10), 22, &MAGENTA.mix(tv))?;

    // La imagen de v mientras gira
    if est.desde(1) {
        let q = aplicar(&r, p.v);
        lz.flecha(o, q, &MAGENTA, 1.0)?;
        lz.texto(escala2(0.62, q), "R v", (-22, -12), 18, &MAGENTA.to_rgba())?;
        // e1, e2 girados (las columnas de R)
        let (c1, c2) = (aplicar(&r, (1.0, 0.0)), aplicar(&r, (0.0, 1.0)));
        lz.flecha(o, c1, &ORO, 1.0)?;
        lz.flecha(o, c2, &VERDE, 1.0)?;
        lz.texto(escala2(1.6, c1), "R e1", (0, 0), 16, &ORO.to_rgba())?;
        lz.texto(escala2(1.6, c2), "R e2", (0, 0), 16, &VERDE.to_rgba())?;
    } else {
        let a = est.tramo(0, 0.6, 1.0);
        lz.flecha_crece(o, (1.0, 0.0), &ORO, a)?;
        lz.flecha_crece(o, (0.0, 1.0), &VERDE, a)?;
        lz.texto((1.6, 0.0), "e1", (0, 12), 16, &ORO.mix(a))?;
        lz.texto((0.0, 1.6), "e2", (14, 0), 16, &VERDE.mix(a))?;
    }

    // Fase 3: 5·R e1 + 3·R e2 = R v
    if est.desde(2) {
        let rf = p.r();
        let (c1, c2) = (aplicar(&rf, (1.0, 0.0)), aplicar(&rf, (0.0, 1.0)));
        let paso1 = escala2(p.v.0, c1);
        let paso2 = escala2(p.v.1, c2);
        let t1 = est.tramo(2, 0.0, 0.45);
        let t2 = est.tramo(2, 0.45, 0.9);
        lz.flecha_crece(o, paso1, &ORO, t1)?;
        lz.flecha_crece(paso1, suma2(paso1, paso2), &VERDE, t2)?;
        lz.texto(
            escala2(0.5, paso1),
            &format!("{}·R e1", crate::formato::corto(p.v.0, 2)),
            (-48, 0),
            17,
            &ORO.mix(t1),
        )?;
        lz.texto(
            suma2(paso1, escala2(0.5, paso2)),
            &format!("{}·R e2", crate::formato::corto(p.v.1, 2)),
            (0, -16),
            17,
            &VERDE.mix(t2),
        )?;
        if t2 > 0.99 {
            lz.punto(p.w, &TEXT, "", (1.0, 0.0), 1.0)?;
        }
    }
    Ok(())
}
