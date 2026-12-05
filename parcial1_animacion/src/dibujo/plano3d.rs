//! Problema 3: el plano por A, B, C en 3D.
//!   Fase 1: los puntos y el triángulo.
//!   Fase 2: AB, AC y su producto cruz n (perpendicular a los dos).
//!   Fase 3: el plano (recortado a la caja) y un punto X que da vueltas en él
//!           con AX siempre perpendicular a n.

use super::espacio::{self, Espacio};
use super::Res;
use crate::algebra::{escala3, norma3, plano_en_caja, resta3, suma3, P3};
use crate::estilo::{gradiente, CIAN, MAGENTA, ORO, ORO_NUCLEO, TEXT, VERDE};
use crate::guion::Estado;
use crate::problemas::plano::{punto_del_plano, Plano};
use plotters::coord::Shift;
use plotters::prelude::*;

/// Largo con que se dibuja la normal unitaria (n mide √1298 ≈ 36: no cabe)
const LARGO_NORMAL: f64 = 4.0;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Plano, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    // La normal casi apunta en x, así que el triángulo casi es paralelo a yz.
    // La cámara se mueve por fases:
    //   fase 1  yaw ≈ 1.0–1.3: el triángulo casi de frente,
    //   fase 2  yaw → 2.7:     la normal de lado (con yaw ≈ π/2 se vería de punta),
    //   fase 3  yaw → 3.9:     el plano en diagonal (≈ π + π/4).
    let yaw = 1.0 + 0.3 * est.t(0) + 1.4 * est.t(1) + 1.2 * est.t(2);
    let mut es = espacio::nuevo(area, p.caja(), yaw)?;
    es.ejes()?;

    // Fase 3: el plano recortado a la caja, translúcido
    let tp = est.tramo(2, 0.0, 0.35);
    if tp > 0.0 {
        let poli = plano_en_caja(p.n(), p.d(), p.caja());
        es.caras(&[(poli.clone(), gradiente(0.15).mix(0.2 * tp))])?;
        let mut borde = poli.clone();
        borde.push(poli[0]);
        es.linea(&borde, gradiente(0.15).mix(0.8 * tp).stroke_width(2))?;
        // Rejilla dentro del plano (rectas paralelas a AB y a la otra base)
        let (e1, e2) = crate::problemas::plano::base_del_plano(p);
        let g = escala3(1.0 / 3.0, suma3(suma3(p.a, p.b), p.c));
        for k in -6..=6 {
            for (d1, d2) in [(e1, e2), (e2, e1)] {
                let base = suma3(g, escala3(k as f64 * 1.5, d2));
                let ini = suma3(base, escala3(-12.0, d1));
                let fin = suma3(base, escala3(12.0, d1));
                if let Some((a, b)) = recortar(ini, fin, p.caja()) {
                    es.linea(&[a, b], gradiente(0.15).mix(0.22 * tp).stroke_width(1))?;
                }
            }
        }
    }

    // Triángulo ABC
    let tt = est.tramo(0, 0.55, 1.0);
    if tt > 0.0 {
        let tri = vec![p.a, p.b, p.c];
        es.caras(&[(tri.clone(), ORO.mix(0.18 * tt + 0.15 * tp))])?;
        let lineas = [[p.a, p.b], [p.b, p.c], [p.c, p.a]]
            .iter()
            .map(|l| vec![espacio::a3(&l[0]), espacio::a3(&l[1])])
            .collect::<Vec<_>>();
        super::neon(
            &mut es.ch,
            &lineas,
            &ORO,
            &ORO_NUCLEO,
            (6, super::Halo::Translucido, tt),
        )?;
    }

    // Fase 2: AB, AC y la normal
    let (tab, tac, tn) = (
        est.tramo(1, 0.0, 0.3),
        est.tramo(1, 0.2, 0.5),
        est.tramo(1, 0.5, 0.9),
    );
    es.flecha_crece(p.a, p.b, &MAGENTA, tab)?;
    es.flecha_crece(p.a, p.c, &CIAN, tac)?;
    nombre(&mut es, punto_medio(p.a, p.b), "AB", &MAGENTA.mix(tab))?;
    nombre(&mut es, punto_medio(p.a, p.c), "AC", &CIAN.mix(tac))?;
    let n = p.n();
    let punta = suma3(p.a, escala3(LARGO_NORMAL / norma3(n), n));
    es.flecha_crece(p.a, punta, &ORO, tn)?;
    nombre(&mut es, punta, "n", &ORO.mix(tn))?;

    // Fase 3: X da vueltas en el plano;  AX ⟂ n
    if est.fase == 2 {
        let x = punto_del_plano(p, est.avance);
        es.flecha(p.a, x, &VERDE, est.tramo(2, 0.1, 0.3))?;
        es.punto(x, &VERDE, "X", est.tramo(2, 0.1, 0.3))?;
    }

    // Los tres puntos, siempre al frente
    for (q, nombre_q, i) in [(p.a, "A", 0.0), (p.b, "B", 0.18), (p.c, "C", 0.36)] {
        let alfa = est.tramo(0, i, i + 0.3);
        es.punto(q, &TEXT, nombre_q, alfa)?;
    }
    Ok(())
}

fn punto_medio(a: P3, b: P3) -> P3 {
    escala3(0.5, suma3(a, b))
}

fn nombre<DB: DrawingBackend>(es: &mut Espacio<DB>, p: P3, texto: &str, color: &RGBAColor) -> Res
where
    DB::ErrorType: 'static,
{
    es.texto(p, texto, (16, -12), 20, color)
}

/// Parte del segmento a→b dentro de la caja (Liang–Barsky en 3D)
fn recortar(a: P3, b: P3, caja: [(f64, f64); 3]) -> Option<(P3, P3)> {
    let d = resta3(b, a);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for e in 0..3 {
        for (p, q) in [(-d[e], a[e] - caja[e].0), (d[e], caja[e].1 - a[e])] {
            if p == 0.0 {
                if q < 0.0 {
                    return None;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
    }
    (t0 < t1).then(|| (suma3(a, escala3(t0, d)), suma3(a, escala3(t1, d))))
}
