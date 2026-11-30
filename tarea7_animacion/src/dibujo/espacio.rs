//! Panel izquierdo: el espacio 3D.
//!
//! El eje z va hacia arriba y el plano xy es el "piso", donde vive la curva
//! original.  Al girar, la curva se levanta del piso y va dejando la
//! superficie: caras sombreadas y translúcidas, pintadas de atrás hacia
//! adelante (las más lejanas primero, como un pintor).

use super::{neon, Halo, Res};
use crate::escena::Escena;
use crate::estilo::{gradiente, CIAN, DIM, GRID, MALLA, ORO, ORO_NUCLEO, PANEL, TEXT, VERDE};
use crate::guion::{Estado, Fase};
use crate::revolucion::P3;
use crate::superficies::RADIO_PUNTO;
use plotters::coord::ranged3d::Cartesian3d;
use plotters::coord::types::RangedCoordf64;
use plotters::coord::Shift;
use plotters::prelude::*;
use std::f64::consts::PI;

type Espacio<'a, DB> =
    ChartContext<'a, DB, Cartesian3d<RangedCoordf64, RangedCoordf64, RangedCoordf64>>;
type P3d = (f64, f64, f64);

const NOMBRE_EJE: [&str; 3] = ["x", "y", "z"];

/// De (x, y, z) a las coordenadas de plotters, cuyo segundo eje es el
/// vertical: (x, z, y).  Así z queda hacia arriba y xy es el piso.
fn a3(p: &P3) -> P3d {
    (p[0], p[2], p[1])
}

fn a3_todos(l: &[P3]) -> Vec<P3d> {
    l.iter().map(a3).collect()
}

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let s = esc.sup;
    let r = s.caja;
    let mut ch = ChartBuilder::on(area).margin(14).build_cartesian_3d(
        r[0].0..r[0].1,
        r[2].0..r[2].1,
        r[1].0..r[1].1,
    )?;
    ch.with_projection(|mut pb| {
        pb.yaw = est.yaw();
        pb.pitch = 0.34;
        pb.scale = 0.8;
        pb.into_matrix()
    });
    ch.configure_axes()
        .light_grid_style(GRID.mix(0.5))
        .bold_grid_style(GRID)
        .axis_panel_style(PANEL)
        .max_light_lines(1)
        .label_style(("sans-serif", 12).into_font().color(&DIM))
        .x_labels(5)
        .y_labels(5)
        .z_labels(5)
        .draw()?;

    let alfa = est.alfa();
    let t_giro = alfa / PI;

    // El piso z = 0 (donde vive la curva), que se desvanece al girar
    let piso = 1.0 - t_giro;
    if piso > 0.0 {
        let esquinas: Vec<P3d> = [
            (r[0].0, r[1].0),
            (r[0].1, r[1].0),
            (r[0].1, r[1].1),
            (r[0].0, r[1].1),
        ]
        .iter()
        .map(|&(x, y)| a3(&[x, y, 0.0]))
        .collect();
        ch.draw_series(std::iter::once(Polygon::new(
            esquinas,
            ORO.mix(0.07 * piso).filled(),
        )))?;
    }

    ejes(&mut ch, esc)?;
    superficie(&mut ch, esc, alfa)?;

    // La curva original (en el piso), dorada
    let original: Vec<Vec<P3d>> = esc.curva(0.0).iter().map(|l| a3_todos(l)).collect();
    neon(
        &mut ch,
        &original,
        &ORO,
        &ORO_NUCLEO,
        (9, Halo::Translucido),
    )?;

    match est.fase {
        Fase::Curva => punto_y_radio(&mut ch, esc, 0.0)?,
        Fase::Giro => {
            let copia: Vec<Vec<P3d>> = esc.curva(alfa).iter().map(|l| a3_todos(l)).collect();
            let col = gradiente(0.55 * t_giro);
            neon(&mut ch, &copia, &col, &WHITE, (9, Halo::Translucido))?;
            punto_y_radio(&mut ch, esc, alfa)?;
        }
        Fase::Cortes => cortes(&mut ch, esc, est)?,
    }
    Ok(())
}

/// Ejes x, y, z por el origen; el eje de giro en neón
fn ejes<DB: DrawingBackend>(ch: &mut Espacio<DB>, esc: &Escena) -> Res
where
    DB::ErrorType: 'static,
{
    let r = esc.sup.caja;
    let giro = esc.sup.eje.indice();
    for e in 0..3 {
        let (mut a, mut b) = ([0.0; 3], [0.0; 3]);
        a[e] = r[e].0;
        b[e] = r[e].1;
        let linea = vec![a3(&a), a3(&b)];
        if e == giro {
            ch.draw_series([
                PathElement::new(linea.clone(), CIAN.mix(0.25).stroke_width(8)),
                PathElement::new(linea, CIAN.mix(0.95).stroke_width(2)),
            ])?;
        } else {
            ch.draw_series(std::iter::once(PathElement::new(
                linea,
                DIM.mix(0.6).stroke_width(1),
            )))?;
        }
        let (texto, color) = if e == giro {
            (format!("{} (giro)", NOMBRE_EJE[e]), CIAN.to_rgba())
        } else {
            (NOMBRE_EJE[e].to_string(), TEXT.to_rgba())
        };
        ch.draw_series(std::iter::once(Text::new(
            texto,
            a3(&b),
            ("sans-serif", 20)
                .into_font()
                .style(FontStyle::Bold)
                .color(&color),
        )))?;
    }
    Ok(())
}

/// Las caras barridas, ordenadas de la más lejana a la más cercana
fn superficie<DB: DrawingBackend>(ch: &mut Espacio<DB>, esc: &Escena, alfa: f64) -> Res
where
    DB::ErrorType: 'static,
{
    let coord = ch.as_coord_spec().clone();
    let profundidad = |c: &[P3; 4]| -> i64 {
        c.iter()
            .map(|p| {
                let (x, y, z) = a3(p);
                coord.projected_depth(&x, &y, &z) as i64
            })
            .sum()
    };
    let mut caras: Vec<_> = esc
        .caras(alfa)
        .into_iter()
        .map(|c| (profundidad(&c.esquinas), c))
        .collect();
    // En plotters, profundidad mayor = más lejos de la cámara
    caras.sort_by_key(|(d, _)| std::cmp::Reverse(*d));
    ch.draw_series(caras.iter().map(|(_, c)| {
        // Mismo tono que el gradiente plasma; la luz cambia la luminosidad
        let tono = (0.78 + 0.34 * c.t.clamp(0.0, 1.0)) % 1.0;
        let color = HSLColor(tono, 0.85, 0.16 + 0.36 * c.luz);
        Polygon::new(a3_todos(&c.esquinas), color.mix(0.55).filled())
    }))?;
    ch.draw_series(
        esc.malla(alfa)
            .iter()
            .map(|l| PathElement::new(a3_todos(l), MALLA.mix(0.3).stroke_width(1))),
    )?;
    Ok(())
}

fn etiqueta<DB: DrawingBackend>(
    ch: &mut Espacio<DB>,
    p: &P3,
    texto: &str,
    color: &impl Color,
) -> Res
where
    DB::ErrorType: 'static,
{
    ch.draw_series(std::iter::once(
        EmptyElement::at(a3(p))
            + Text::new(
                texto.to_string(),
                (9, -24),
                ("sans-serif", 18)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(color),
            ),
    ))?;
    Ok(())
}

/// P y su reflejo P' girados α, con sus arcos recorridos y su radio
fn punto_y_radio<DB: DrawingBackend>(ch: &mut Espacio<DB>, esc: &Escena, alfa: f64) -> Res
where
    DB::ErrorType: 'static,
{
    let (h, r) = esc.muestra;
    let centro = esc.sup.eje.girar((h, 0.0), 0.0);
    for (base, color, nombre) in [(0.0, CIAN.to_rgba(), "P"), (PI, VERDE.to_rgba(), "P'")] {
        // En la fase 1 solo se muestra P
        if alfa == 0.0 && base != 0.0 {
            continue;
        }
        if alfa > 0.0 {
            let arco = a3_todos(&esc.arco(h, r, base, base + alfa));
            neon(ch, &[arco], &color, &WHITE, (7, Halo::Translucido))?;
        }
        let p = esc.sup.eje.girar((h, r), base + alfa);
        ch.draw_series(std::iter::once(PathElement::new(
            vec![a3(&centro), a3(&p)],
            color.mix(0.9).stroke_width(2),
        )))?;
        ch.draw_series([
            Circle::new(a3(&p), 11, color.mix(0.35).filled()),
            Circle::new(a3(&p), 5, WHITE.filled()),
        ])?;
        etiqueta(ch, &p, nombre, &color)?;
    }
    ch.draw_series(std::iter::once(Circle::new(a3(&centro), 4, CIAN.filled())))?;
    let medio = esc.sup.eje.girar((h, r / 2.0), alfa);
    etiqueta(ch, &medio, "r", &CIAN)?;
    Ok(())
}

/// Fase 3: plano perpendicular al eje, círculo actual y cortes ya pintados
fn cortes<DB: DrawingBackend>(ch: &mut Espacio<DB>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let s = esc.sup;
    let c = est.c(s);
    let (a, b) = s.cortes;
    let tono = |cf: f64| gradiente((cf - a) / (b - a));
    let color = tono(c);

    // Plano  eje = c, del tamaño de la caja
    let (u, v) = s.eje.perpendiculares();
    let esquina = |pu: f64, pv: f64| {
        let mut p = [0.0; 3];
        p[s.eje.indice()] = c;
        p[u] = pu;
        p[v] = pv;
        a3(&p)
    };
    let (ru, rv) = (s.caja[u], s.caja[v]);
    let esquinas = vec![
        esquina(ru.0, rv.0),
        esquina(ru.1, rv.0),
        esquina(ru.1, rv.1),
        esquina(ru.0, rv.1),
    ];
    ch.draw_series(std::iter::once(Polygon::new(
        esquinas.clone(),
        color.mix(0.16).filled(),
    )))?;
    let mut borde = esquinas.clone();
    borde.push(esquinas[0]);
    ch.draw_series(std::iter::once(PathElement::new(
        borde,
        color.mix(0.7).stroke_width(2),
    )))?;

    // Cortes ya recorridos, pintados sobre la superficie
    for (cf, inf) in esc.fantasmas.iter().filter(|(cf, _)| *cf <= c + 1e-9) {
        if let Some(rad) = inf.radio.filter(|&rad| rad > RADIO_PUNTO) {
            let arco = a3_todos(&esc.arco(*cf, rad, 0.0, 2.0 * PI));
            ch.draw_series(std::iter::once(PathElement::new(
                arco,
                tono(*cf).mix(0.85).stroke_width(2),
            )))?;
        }
    }
    // Corte actual
    match (s.info)(c).radio {
        Some(rad) if rad > RADIO_PUNTO => {
            let arco = a3_todos(&esc.arco(c, rad, 0.0, 2.0 * PI));
            neon(ch, &[arco], &color, &WHITE, (9, Halo::Translucido))?;
        }
        Some(_) => {
            let p = a3(&s.eje.girar((c, 0.0), 0.0));
            ch.draw_series([
                Circle::new(p, 12, color.mix(0.35).filled()),
                Circle::new(p, 5, WHITE.filled()),
            ])?;
        }
        None => {}
    }
    Ok(())
}
