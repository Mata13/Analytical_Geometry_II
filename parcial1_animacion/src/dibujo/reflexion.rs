//! Problema 4 b): la reflexión.
//!   Fase 1: v y w en la misma circunferencia, el segmento que los une.
//!   Fase 2: u = v + w y el espejo (bisectriz y mediatriz a la vez).
//!   Fase 3: una "F" viaja con (1 − s)I + sV: se aplasta en el espejo a la
//!           mitad y sale volteada del otro lado.

use super::lienzo;
use super::Res;
use crate::algebra::{aplicar, escala2, hacia, mezcla2, norma2, resta2};
use crate::conica::{Recta, P2};
use crate::estilo::{gradiente, CIAN, DIM, MAGENTA, ORO, ORO_NUCLEO, TEXT, VERDE};
use crate::guion::Estado;
use crate::problemas::reflexion::Reflexion;
use plotters::coord::Shift;
use plotters::prelude::*;

pub fn dibujar<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    p: &Reflexion,
    est: &Estado,
) -> Res
where
    DB::ErrorType: 'static,
{
    let cuerpo = lienzo::marco(area, "Plano xy  ·  un espejo que pasa por el origen")?;
    let mut lz = lienzo::nuevo(&cuerpo, p.ventana())?;
    lz.ejes()?;
    let o = (0.0, 0.0);
    let u = p.u();
    let dir = escala2(1.0 / norma2(u), u);

    lz.circulo(
        o,
        norma2(p.v),
        DIM.mix(0.5 * est.tramo(0, 0.6, 1.0)).stroke_width(1),
    )?;

    // Fase 2: el espejo
    let te = est.tramo(1, 0.35, 0.75);
    if te > 0.0 {
        lz.recta_neon(&Recta { punto: o, dir }, &VERDE, te)?;
        lz.texto(escala2(6.6, dir), &p.recta(), (-64, 0), 19, &VERDE.mix(te))?;
    }

    // Fase 3: la F viaja
    if est.desde(2) {
        let s = est.t(2);
        let m = hacia(&p.m(), s);
        let figura = p.figura();
        let destino: Vec<P2> = figura.iter().map(|q| aplicar(&p.m(), *q)).collect();
        // Fantasmas: de dónde sale y a dónde llega
        lz.contorno(&figura, MAGENTA.mix(0.45).stroke_width(1))?;
        lz.contorno(&destino, CIAN.mix(0.45).stroke_width(1))?;
        // Trayectorias de cada esquina: rectas perpendiculares al espejo
        for (a, b) in figura.iter().zip(&destino) {
            lz.punteado(*a, *b, DIM.mix(0.35).stroke_width(1))?;
        }
        let ahora: Vec<P2> = figura.iter().map(|q| aplicar(&m, *q)).collect();
        let col = if s < 0.5 { MAGENTA } else { CIAN };
        lz.relleno(&ahora, &col, 0.35)?;
        let mut cerrada = ahora.clone();
        cerrada.push(ahora[0]);
        lz.curva(&[cerrada], &col, &WHITE, 6, 1.0)?;
        // v viaja a w por el segmento perpendicular al espejo
        let q = mezcla2(p.v, p.w, s);
        lz.flecha(o, q, &gradiente(0.5 * s + 0.2), 1.0)?;
    }

    // Fase 1: v, w y el segmento que los une
    let tv = est.tramo(0, 0.0, 0.4);
    let tw = est.tramo(0, 0.35, 0.75);
    let ts = est.tramo(0, 0.7, 1.0);
    let atenua = if est.desde(2) { 0.5 } else { 1.0 };
    lz.flecha_crece(o, p.v, &MAGENTA.mix(atenua), tv)?;
    lz.flecha_crece(o, p.w, &CIAN.mix(atenua), tw)?;
    lz.texto(escala2(1.1, p.v), "v", (-6, -12), 22, &MAGENTA.mix(tv))?;
    lz.texto(escala2(1.1, p.w), "w", (10, -6), 22, &CIAN.mix(tw))?;
    if ts > 0.0 {
        lz.punteado(p.v, p.w, TEXT.mix(0.6 * ts).stroke_width(1))?;
    }

    // Fase 2: u = v + w (rombo) y la escuadra en el punto medio
    let tu = est.tramo(1, 0.0, 0.4);
    if tu > 0.0 && !est.desde(2) {
        lz.punteado(p.v, u, MAGENTA.mix(0.5 * tu).stroke_width(1))?;
        lz.punteado(p.w, u, CIAN.mix(0.5 * tu).stroke_width(1))?;
    }
    lz.flecha_crece(o, u, &ORO, tu)?;
    lz.texto(u, "u = v + w", (52, 0), 18, &ORO.mix(tu))?;
    let tm = est.tramo(1, 0.6, 1.0);
    if tm > 0.0 {
        let m = p.medio();
        lz.angulo_recto(m, resta2(p.w, m), u, &TEXT, tm)?;
        lz.ch
            .draw_series([Circle::new(m, 5, ORO_NUCLEO.mix(tm).filled())])?;
        lz.texto(m, "M", (-14, -16), 18, &TEXT.mix(tm))?;
    }
    Ok(())
}
