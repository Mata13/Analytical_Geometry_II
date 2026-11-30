//! Panel izquierdo: el plano xy.  La curva NUNCA se mueve; lo que se mueve
//! son los ejes (primero giran, luego se trasladan).  Después aparecen los
//! puntos notables y un punto P que recorre la curva.

use super::recorte::Ventana;
use super::Res;
use crate::conica::{Definicion, Recta, P2};
use crate::escena::Escena;
use crate::estilo::{
    gradiente, sobre_panel, suave, CIAN, DIM, GRID, ORO, ORO_NUCLEO, PANEL, TEXT, VERDE,
};
use crate::guion::{Estado, Fase};
use crate::notables::{Marca, TipoPunto, TipoRecta};
use plotters::coord::types::RangedCoordf64;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

type Grafica<'a, DB> = ChartContext<'a, DB, Cartesian2d<RangedCoordf64, RangedCoordf64>>;

/// Cuántos ejes "fantasma" deja el giro (como las curvas fantasma del Parcial 3)
const FANTASMAS: usize = 8;

pub fn dibujar<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    area.draw(&Text::new(
        "Plano xy  ·  la curva no se mueve: se mueven los ejes",
        (22, 6),
        ("sans-serif", 17).into_font().color(&DIM),
    ))?;
    let cuerpo = area.margin(30, 6, 10, 8);
    let v = ventana_cuadrada(&cuerpo, esc.ventana)?;
    let mut ch = construir(&cuerpo, v)?;
    ch.plotting_area().fill(&PANEL)?;
    ch.configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(GRID.mix(0.35))
        .axis_style(DIM)
        .label_style(("sans-serif", 13).into_font().color(&DIM))
        .draw()?;

    let k = &esc.k;
    let phi = est.phi(k);
    let o = est.origen(k);
    let t_giro = if k.theta == 0.0 { 1.0 } else { phi / k.theta };
    // Solo la primera parte del gradiente (violeta → rojo): el final dorado
    // se confundiría con la curva
    let color_ejes = gradiente(0.55 * t_giro);

    // Ejes originales x, y
    for (dir, nombre) in [((1.0, 0.0), "x"), ((0.0, 1.0), "y")] {
        eje(&mut ch, v, (0.0, 0.0), dir, nombre, DIM.mix(0.8), 1, &DIM)?;
    }
    // Ejes fantasma: el abanico que deja el giro
    let hasta = if est.fase == Fase::Giro {
        FANTASMAS as f64 * t_giro
    } else {
        FANTASMAS as f64
    };
    for j in 1..FANTASMAS {
        if j as f64 > hasta || k.theta == 0.0 {
            break;
        }
        let a = k.theta * j as f64 / FANTASMAS as f64;
        let col = gradiente(j as f64 / FANTASMAS as f64).mix(0.28);
        for d in [a, a + std::f64::consts::FRAC_PI_2] {
            linea_infinita(
                &mut ch,
                v,
                (0.0, 0.0),
                (d.cos(), d.sin()),
                col.stroke_width(1),
            )?;
        }
    }
    // Después del giro, los ejes x', y' se quedan tenues en el origen
    if est.fase != Fase::Giro && k.theta != 0.0 {
        let col = color_ejes.mix(0.35);
        for (d, nombre) in [(phi, "x'"), (phi + std::f64::consts::FRAC_PI_2, "y'")] {
            eje(
                &mut ch,
                v,
                (0.0, 0.0),
                (d.cos(), d.sin()),
                nombre,
                col,
                1,
                &col,
            )?;
        }
    }

    // La cónica: neón dorado, no cambia en toda la animación
    let tramos: Vec<Vec<P2>> = esc.ramas.iter().flat_map(|r| v.polilinea(r)).collect();
    neon(&mut ch, &tramos, &ORO, &ORO_NUCLEO, 10)?;

    // Arco del ángulo θ en el origen
    if k.theta != 0.0 {
        arco(&mut ch, v, phi, &color_ejes)?;
    }

    // Camino del origen (0, 0) → O'
    if est.fase != Fase::Giro {
        ch.draw_series(std::iter::once(DashedPathElement::new(
            vec![(0.0, 0.0), o],
            8,
            6,
            color_ejes.mix(0.9).stroke_width(2),
        )))?;
        ch.draw_series(std::iter::once(Circle::new(
            (0.0, 0.0),
            4,
            color_ejes.filled(),
        )))?;
    }

    // Ejes móviles con efecto neón
    let (nx, ny) = if est.fase == Fase::Giro {
        ("x'", "y'")
    } else {
        ("X", "Y")
    };
    for (d, nombre) in [(phi, nx), (phi + std::f64::consts::FRAC_PI_2, ny)] {
        let dir = (d.cos(), d.sin());
        if let Some((a, b)) = v.recta(&Recta { punto: o, dir }) {
            ch.draw_series([
                PathElement::new(vec![a, b], color_ejes.mix(0.25).stroke_width(7)),
                PathElement::new(vec![a, b], color_ejes.mix(0.95).stroke_width(2)),
            ])?;
        }
        etiqueta_eje(&mut ch, v, o, dir, nombre, &color_ejes)?;
    }
    if est.fase == Fase::Traslado {
        ch.draw_series([
            Circle::new(o, 11, color_ejes.mix(0.35).filled()),
            Circle::new(o, 5, WHITE.filled()),
        ])?;
        ch.draw_series(std::iter::once(
            EmptyElement::at(o)
                + Text::new(
                    "O'",
                    (10, 6),
                    ("sans-serif", 18)
                        .into_font()
                        .style(FontStyle::Bold)
                        .color(&WHITE),
                ),
        ))?;
    }

    // Puntos notables (fase 3 en adelante)
    for (i, grupo) in esc.grupos.iter().enumerate() {
        let alfa = est.aparicion(i, esc.grupos.len());
        if alfa > 0.0 {
            for m in &grupo.marcas {
                marca(&mut ch, v, m, alfa)?;
            }
        }
    }

    if est.fase == Fase::Definicion {
        definicion(&mut ch, esc, est)?;
    }
    Ok(())
}

/// Agranda la ventana para que el plano quede con aspecto 1:1
fn ventana_cuadrada<DB: DrawingBackend>(area: &DrawingArea<DB, Shift>, v: Ventana) -> Res<Ventana>
where
    DB::ErrorType: 'static,
{
    // Se construye la gráfica una vez solo para medir su área en pixeles
    let prueba = construir(area, v)?;
    let (w, h) = prueba.plotting_area().dim_in_pixel();
    Ok(v.con_aspecto(w as f64 / h as f64))
}

fn construir<'a, DB: DrawingBackend>(
    area: &'a DrawingArea<DB, Shift>,
    v: Ventana,
) -> Res<Grafica<'a, DB>>
where
    DB::ErrorType: 'static,
{
    Ok(ChartBuilder::on(area)
        .x_label_area_size(26)
        .y_label_area_size(38)
        .build_cartesian_2d(v.x.0..v.x.1, v.y.0..v.y.1)?)
}

/// Curva con efecto neón: halo ancho, capa media y núcleo brillante
fn neon<DB: DrawingBackend>(
    ch: &mut Grafica<DB>,
    tramos: &[Vec<P2>],
    color: &impl Color,
    nucleo: &impl Color,
    ancho: u32,
) -> Res
where
    DB::ErrorType: 'static,
{
    for estilo in [
        sobre_panel(color, 0.28).stroke_width(ancho),
        sobre_panel(color, 0.8).stroke_width(ancho / 2),
        nucleo.stroke_width(2),
    ] {
        ch.draw_series(tramos.iter().map(|t| PathElement::new(t.clone(), estilo)))?;
    }
    Ok(())
}

fn linea_infinita<DB: DrawingBackend>(
    ch: &mut Grafica<DB>,
    v: Ventana,
    punto: P2,
    dir: P2,
    estilo: ShapeStyle,
) -> Res
where
    DB::ErrorType: 'static,
{
    if let Some((a, b)) = v.recta(&Recta { punto, dir }) {
        ch.draw_series(std::iter::once(PathElement::new(vec![a, b], estilo)))?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn eje<DB: DrawingBackend>(
    ch: &mut Grafica<DB>,
    v: Ventana,
    punto: P2,
    dir: P2,
    nombre: &str,
    color: RGBAColor,
    ancho: u32,
    color_texto: &impl Color,
) -> Res
where
    DB::ErrorType: 'static,
{
    linea_infinita(ch, v, punto, dir, color.stroke_width(ancho))?;
    etiqueta_eje(ch, v, punto, dir, nombre, color_texto)
}

/// Nombre del eje junto a su extremo positivo, un poco hacia adentro
fn etiqueta_eje<DB: DrawingBackend>(
    ch: &mut Grafica<DB>,
    v: Ventana,
    punto: P2,
    dir: P2,
    nombre: &str,
    color: &impl Color,
) -> Res
where
    DB::ErrorType: 'static,
{
    let Some((_, b)) = v.recta(&Recta { punto, dir }) else {
        return Ok(());
    };
    let paso = 0.05 * v.ancho().min(v.alto());
    let q = (b.0 - paso * dir.0, b.1 - paso * dir.1);
    ch.draw_series(std::iter::once(
        EmptyElement::at(q)
            + Text::new(
                nombre.to_string(),
                (-8, -10),
                ("sans-serif", 20)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(color),
            ),
    ))?;
    Ok(())
}

/// Arco de 0 a φ en el origen, con la etiqueta θ
fn arco<DB: DrawingBackend>(ch: &mut Grafica<DB>, v: Ventana, phi: f64, color: &impl Color) -> Res
where
    DB::ErrorType: 'static,
{
    let r = 0.13 * v.ancho().min(v.alto());
    let puntos: Vec<P2> = (0..=40)
        .map(|i| {
            let t = phi * i as f64 / 40.0;
            (r * t.cos(), r * t.sin())
        })
        .collect();
    ch.draw_series([
        PathElement::new(puntos.clone(), color.mix(0.3).stroke_width(6)),
        PathElement::new(puntos, color.mix(0.95).stroke_width(2)),
    ])?;
    if phi > 0.05 {
        let m = phi / 2.0;
        ch.draw_series(std::iter::once(
            EmptyElement::at((1.35 * r * m.cos(), 1.35 * r * m.sin()))
                + Text::new(
                    "θ",
                    (-6, -11),
                    ("sans-serif", 20)
                        .into_font()
                        .style(FontStyle::Bold)
                        .color(color),
                ),
        ))?;
    }
    Ok(())
}

fn color_punto(t: TipoPunto) -> RGBAColor {
    match t {
        TipoPunto::Centro => WHITE.to_rgba(),
        TipoPunto::Vertice => gradiente(0.25).to_rgba(),
        TipoPunto::Covertice => gradiente(0.7).to_rgba(),
        TipoPunto::Foco => CIAN.to_rgba(),
    }
}

/// Un punto notable que "brota": un anillo que se encoge mientras aparece
fn brillo<DB: DrawingBackend>(
    ch: &mut Grafica<DB>,
    p: P2,
    color: RGBAColor,
    grande: bool,
    alfa: f64,
) -> Res
where
    DB::ErrorType: 'static,
{
    let r = if grande { 13 } else { 10 };
    let anillo = r + (22.0 * (1.0 - alfa)) as i32;
    ch.draw_series([
        Circle::new(p, anillo, color.mix(0.8 * alfa).stroke_width(2)),
        Circle::new(p, r, color.mix(0.3 * alfa).filled()),
        Circle::new(p, 5, color.mix(alfa).filled()),
        Circle::new(p, 2, WHITE.mix(alfa).filled()),
    ])?;
    Ok(())
}

fn marca<DB: DrawingBackend>(ch: &mut Grafica<DB>, v: Ventana, m: &Marca, alfa: f64) -> Res
where
    DB::ErrorType: 'static,
{
    match m {
        Marca::Punto {
            p,
            etiqueta,
            tipo,
            lado: d,
        } => {
            let color = color_punto(*tipo);
            brillo(ch, *p, color, *tipo == TipoPunto::Foco, alfa)?;
            let paso = 0.06 * v.ancho().min(v.alto());
            let centrado = Pos::new(HPos::Center, VPos::Center);
            ch.draw_series(std::iter::once(Text::new(
                etiqueta.to_string(),
                (p.0 + paso * d.0, p.1 + paso * d.1),
                ("sans-serif", 17)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(&color.mix(alfa))
                    .pos(centrado),
            )))?;
        }
        Marca::Recta { recta, tipo } => {
            if let Some((a, b)) = v.recta(recta) {
                let (color, grosor) = match tipo {
                    TipoRecta::Eje => (DIM.mix(0.7 * alfa), 1),
                    TipoRecta::Asintota => (CIAN.mix(0.65 * alfa), 2),
                    TipoRecta::Directriz => (CIAN.mix(0.85 * alfa), 2),
                };
                if *tipo == TipoRecta::Directriz {
                    ch.draw_series([
                        PathElement::new(vec![a, b], CIAN.mix(0.2 * alfa).stroke_width(7)),
                        PathElement::new(vec![a, b], color.stroke_width(grosor)),
                    ])?;
                } else {
                    ch.draw_series(std::iter::once(DashedPathElement::new(
                        vec![a, b],
                        10,
                        7,
                        color.stroke_width(grosor),
                    )))?;
                }
            }
        }
        Marca::Radio { centro, extremo } => {
            let s = suave(alfa);
            let q = (
                centro.0 + s * (extremo.0 - centro.0),
                centro.1 + s * (extremo.1 - centro.1),
            );
            ch.draw_series([
                PathElement::new(vec![*centro, q], CIAN.mix(0.25).stroke_width(7)),
                PathElement::new(vec![*centro, q], CIAN.mix(0.95).stroke_width(2)),
            ])?;
            ch.draw_series(std::iter::once(
                EmptyElement::at(((centro.0 + q.0) / 2.0, (centro.1 + q.1) / 2.0))
                    + Text::new(
                        "r",
                        (8, -20),
                        ("sans-serif", 18)
                            .into_font()
                            .style(FontStyle::Bold)
                            .color(&CIAN),
                    ),
            ))?;
        }
    }
    Ok(())
}

/// Fase 4: P recorre la curva y se trazan las distancias de la definición
fn definicion<DB: DrawingBackend>(ch: &mut Grafica<DB>, esc: &Escena, est: &Estado) -> Res
where
    DB::ErrorType: 'static,
{
    let (p, estela) = esc.punto_p(est.avance);
    // La parte ya recorrida brilla en blanco sobre el dorado
    ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), ORO_NUCLEO.stroke_width(5))),
    )?;
    ch.draw_series(
        estela
            .iter()
            .map(|t| PathElement::new(t.clone(), WHITE.stroke_width(2))),
    )?;

    let c1 = gradiente(0.2);
    let c2 = VERDE;
    let segmentos: Vec<(P2, RGBAColor)> = match esc.k.definicion(p) {
        Definicion::Radio { .. } => vec![(esc.k.origen, CIAN.to_rgba())],
        Definicion::SumaFocal { .. } | Definicion::DiferenciaFocal { .. } => {
            vec![
                (esc.el.focos[0], c1.to_rgba()),
                (esc.el.focos[1], c2.to_rgba()),
            ]
        }
        Definicion::FocoDirectriz { pie, .. } => {
            vec![(esc.el.focos[0], c1.to_rgba()), (pie, c2.to_rgba())]
        }
    };
    for (q, col) in &segmentos {
        ch.draw_series([
            PathElement::new(vec![p, *q], col.mix(0.25).stroke_width(8)),
            PathElement::new(vec![p, *q], col.mix(0.95).stroke_width(3)),
        ])?;
    }
    if let Definicion::FocoDirectriz { pie, .. } = esc.k.definicion(p) {
        ch.draw_series([Circle::new(pie, 5, c2.filled())])?;
        ch.draw_series(std::iter::once(
            EmptyElement::at(pie)
                + Text::new(
                    "D",
                    (8, -22),
                    ("sans-serif", 16)
                        .into_font()
                        .style(FontStyle::Bold)
                        .color(&c2),
                ),
        ))?;
    }
    ch.draw_series([
        Circle::new(p, 14, WHITE.mix(0.25).filled()),
        Circle::new(p, 6, WHITE.filled()),
    ])?;
    ch.draw_series(std::iter::once(
        EmptyElement::at(p)
            + Text::new(
                "P",
                (10, -26),
                ("sans-serif", 20)
                    .into_font()
                    .style(FontStyle::Bold)
                    .color(&TEXT),
            ),
    ))?;
    Ok(())
}
