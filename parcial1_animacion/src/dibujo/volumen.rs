//! Problema 1 ii): el paralelepípedo en 3D.  La base (paralelogramo de u y v)
//! sube a lo largo de w y el sólido va "naciendo", como la superficie de la
//! Tarea 7.  La cámara da media vuelta en toda la animación.

use super::espacio::{self, Espacio};
use super::Res;
use crate::algebra::{escala3, suma3, P3};
use crate::estilo::{gradiente, CIAN, MAGENTA, ORO, ORO_NUCLEO, VERDE};
use crate::guion::Estado;
use crate::problemas::volumen::{solido, Volumen};
use plotters::coord::Shift;
use plotters::prelude::*;
use std::f64::consts::PI;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, p: &Volumen, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    // u va en x: con yaw ≈ π/2 (o 3π/2) se vería de punta.  Este recorrido
    // (de 2.0 a 4.5 rad) nunca pasa por ahí.
    let yaw = 2.0 + 0.8 * PI * est.total;
    let mut es = espacio::nuevo(area, p.caja(), yaw)?;
    es.ejes()?;
    let o = [0.0; 3];

    // Fase 2 en adelante: la base en el piso
    let t_base = est.tramo(1, 0.0, 0.45);
    let s = est.t(2);
    if t_base > 0.0 {
        let (caras, aristas) = solido(p, s);
        let mut lista: Vec<(Vec<P3>, RGBAColor)> = Vec::new();
        for (i, c) in caras.into_iter().enumerate() {
            let color = if i == 0 {
                ORO.mix(0.3 * t_base)
            } else if s > 0.0 {
                gradiente(i as f64 / 6.0).mix(0.22)
            } else {
                continue;
            };
            lista.push((c, color));
        }
        es.caras(&lista)?;
        let lineas: Vec<Vec<(f64, f64, f64)>> = aristas
            .iter()
            .filter(|a| s > 0.0 || (a[0][2] == 0.0 && a[1][2] == 0.0))
            .map(|a| vec![espacio::a3(&a[0]), espacio::a3(&a[1])])
            .collect();
        super::neon(
            &mut es.ch,
            &lineas,
            &ORO,
            &ORO_NUCLEO,
            (6, super::Halo::Translucido, t_base),
        )?;
    }

    // Las aristas
    let (tu, tv, tw) = (
        est.tramo(0, 0.0, 0.35),
        est.tramo(0, 0.3, 0.65),
        est.tramo(0, 0.6, 1.0),
    );
    es.flecha_crece(o, p.u, &MAGENTA, tu)?;
    es.flecha_crece(o, p.v, &CIAN, tv)?;
    es.flecha_crece(o, p.w, &VERDE, tw)?;
    nombre(&mut es, p.u, "u", &MAGENTA.mix(tu))?;
    nombre(&mut es, p.v, "v", &CIAN.mix(tv))?;
    nombre(&mut es, p.w, "w", &VERDE.mix(tw))?;

    // u × v, perpendicular a la base
    let tn = est.tramo(1, 0.45, 0.9);
    if tn > 0.0 {
        let n = p.normal_base();
        es.flecha_crece(o, n, &ORO, tn)?;
        nombre(&mut es, n, "u × v", &ORO.mix(tn))?;
    }

    // La tapa que sube, con su altura escrita
    if s > 0.0 && s < 1.0 {
        let h = escala3(s, p.w);
        let centro = suma3(escala3(0.5, suma3(p.u, p.v)), h);
        es.texto(
            centro,
            &format!("altura {}", crate::formato::num(s * p.altura(), 2)),
            (0, -14),
            17,
            &VERDE.to_rgba(),
        )?;
    }
    Ok(())
}

fn nombre<DB: DrawingBackend>(es: &mut Espacio<DB>, p: P3, texto: &str, color: &RGBAColor) -> Res
where
    DB::ErrorType: 'static,
{
    es.texto(escala3(1.12, p), texto, (10, -12), 21, color)
}
