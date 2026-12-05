//! Problema 2: la recta en el plano.
//!   Fase 1: P₀ y el vector dado; el otro vector sale de girar 90°.
//!   Fase 2: X(t) = P₀ + t·d corre por la recta y la va dibujando.
//!   Fase 3: las rectas n · X = c (todas paralelas) barren el plano hasta
//!           la que pasa por P₀.

use super::lienzo;
use super::Res;
use crate::algebra::{escala2, norma2, punto2, suma2};
use crate::conica::{Recta as RectaInf, P2};
use crate::estilo::{gradiente, CIAN, DIM, MAGENTA, ORO, ORO_NUCLEO, TEXT, VERDE};
use crate::guion::Estado;
use crate::problemas::rectas::{Dado, Recta};
use plotters::coord::Shift;
use plotters::prelude::*;

/// Rectas fantasma que deja el barrido de la fase 3
const FANTASMAS: usize = 9;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Recta, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(area, "Plano xy  ·  un punto y un vector bastan")?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana)?;
    lz.ejes()?;

    let unit = escala2(1.0 / norma2(p.d), p.d);
    let recta = RectaInf {
        punto: p.p0,
        dir: unit,
    };
    let (t0, t1) = p.rango_t();

    // Fase 3: barrido de rectas paralelas  n · X = c
    if est.desde(2) {
        let s = est.t(2);
        let n2 = punto2(p.n, p.n);
        for j in 0..FANTASMAS {
            let f = j as f64 / FANTASMAS as f64;
            if f > s {
                break;
            }
            let c = p.c_barrido(f);
            let q = escala2(c / n2, p.n); // punto de n · X = c más cerca del origen
            lz.recta(
                &RectaInf {
                    punto: q,
                    dir: unit,
                },
                gradiente(f).mix(0.45).stroke_width(2),
            )?;
        }
        let c = p.c_barrido(s);
        let q = escala2(c / n2, p.n);
        lz.recta_neon(
            &RectaInf {
                punto: q,
                dir: unit,
            },
            &gradiente(s),
            1.0,
        )?;
        // El valor de c junto a la recta que se mueve (un poco más allá
        // del punto más cercano al origen, para no tapar los vectores)
        lz.texto(
            suma2(q, escala2(3.0, unit)),
            &format!("c = {}", crate::formato::num(c, 1)),
            (-54, 0),
            17,
            &gradiente(s).to_rgba(),
        )?;
    }

    // Fase 2 en adelante: la recta que dibuja X(t)
    if est.desde(1) {
        let t = t0 + (t1 - t0) * est.t(1);
        let trazo: Vec<P2> = (0..=200)
            .map(|i| p.x_de(t0 + (t - t0) * i as f64 / 200.0))
            .collect();
        lz.curva(&[trazo], &ORO, &ORO_NUCLEO, 10, 1.0)?;
        // Marcas en los t enteros
        let mut k = t0.ceil() as i32;
        while k as f64 <= t {
            let q = p.x_de(k as f64);
            lz.ch
                .draw_series([Circle::new(q, 4, ORO_NUCLEO.filled())])?;
            if est.fase == 1 && k != 0 {
                lz.texto(q, &format!("t={k}"), (-26, 14), 13, &DIM.to_rgba())?;
            }
            k += 1;
        }
        if est.fase == 1 {
            let x = p.x_de(t);
            lz.flecha(p.p0, x, &VERDE, 1.0)?;
            lz.ch.draw_series([
                Circle::new(x, 13, WHITE.mix(0.25).filled()),
                Circle::new(x, 6, WHITE.filled()),
            ])?;
            lz.texto(x, "X(t)", (30, -16), 19, &TEXT.to_rgba())?;
            let medio = suma2(p.p0, escala2(0.5, (x.0 - p.p0.0, x.1 - p.p0.1)));
            lz.texto(medio, "t·d", (-24, 16), 17, &VERDE.to_rgba())?;
        }
    } else {
        // Fase 1: la recta todavía no existe, apenas se insinúa
        lz.recta(&recta, DIM.mix(0.25 * est.t(0)).stroke_width(1))?;
    }

    // Los datos: P₀, el vector dado y el deducido (siempre al frente)
    let (dado, deducido, c_dado, c_deducido, n_dado, n_deducido) = match p.dado {
        Dado::Normal => (p.n, p.d, CIAN, MAGENTA, "n", "d"),
        Dado::Direccion => (p.d, p.n, MAGENTA, CIAN, "d", "n"),
    };
    let t_dado = est.tramo(0, 0.15, 0.5);
    let t_ded = est.tramo(0, 0.55, 0.95);
    lz.flecha_crece(p.p0, suma2(p.p0, dado), &c_dado, t_dado)?;
    lz.flecha_crece(p.p0, suma2(p.p0, deducido), &c_deducido, t_ded)?;
    lz.texto(
        suma2(p.p0, escala2(1.15, dado)),
        n_dado,
        (10, -10),
        22,
        &c_dado.mix(t_dado),
    )?;
    lz.texto(
        suma2(p.p0, escala2(1.15, deducido)),
        n_deducido,
        (10, -10),
        22,
        &c_deducido.mix(t_ded),
    )?;
    lz.angulo_recto(p.p0, p.n, p.d, &TEXT, t_ded)?;
    lz.punto(p.p0, &ORO, "P0", (-0.7, -0.7), est.tramo(0, 0.0, 0.25))?;
    Ok(())
}
