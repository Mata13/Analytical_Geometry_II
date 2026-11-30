//! Lo que se ESCRIBE en cada cuadro.  Aquí solo se arman los textos.

use crate::escena::Escena;
use crate::estilo::{gradiente, CIAN, DIM, TEXT, VERDE};
use crate::formato::num;
use crate::guion::{Estado, Fase};
use crate::revolucion::Eje;
use plotters::style::{Color, RGBAColor};

pub struct Linea {
    pub texto: String,
    pub tam: u32,
    pub color: RGBAColor,
    pub negrita: bool,
}

fn linea(texto: String, tam: u32, color: impl Color, negrita: bool) -> Linea {
    Linea {
        texto,
        tam,
        color: color.to_rgba(),
        negrita,
    }
}

/// Color de la animación: avanza por el gradiente
pub fn color_actual(est: &Estado) -> RGBAColor {
    gradiente(est.total).to_rgba()
}

pub fn cabecera(esc: &Escena) -> (String, String) {
    let s = esc.sup;
    (
        format!("Tarea 7 · Problema {} · {}", s.id, s.nombre),
        format!(
            "{}  {}  gira sobre el eje {}   →   {}",
            s.tipo_curva,
            s.curva,
            s.eje.nombre().to_uppercase(),
            s.ecuacion
        ),
    )
}

/// Nombre de la distancia de P al eje: |y| alrededor de X, |x| alrededor de Y
fn distancia(eje: Eje) -> &'static str {
    match eje {
        Eje::X => "|y|",
        Eje::Y => "|x|",
    }
}

pub fn panel(esc: &Escena, est: &Estado) -> Vec<Linea> {
    let color = color_actual(est);
    match est.fase {
        Fase::Curva => curva(esc, color),
        Fase::Giro => giro(esc, est, color),
        Fase::Cortes => cortes(esc, est, color),
    }
}

fn curva(esc: &Escena, color: RGBAColor) -> Vec<Linea> {
    let s = esc.sup;
    let (h, r) = esc.muestra;
    let (x, y) = s.eje.a_plano((h, r));
    let eje = s.eje.nombre().to_uppercase();
    vec![
        linea("1 · La curva y el eje de giro".into(), 24, color, true),
        linea(format!("{}:  {}", s.tipo_curva, s.curva), 19, TEXT, true),
        linea(
            format!("Gira sobre el eje {eje}: cada punto se queda a la misma distancia del eje."),
            16,
            TEXT,
            false,
        ),
        linea(
            format!(
                "P = ({}, {})   distancia al eje {eje}:  r = {} = {}",
                num(x, 2),
                num(y, 2),
                distancia(s.eje),
                num(r, 2)
            ),
            18,
            CIAN,
            true,
        ),
        linea(
            "Al girar, P dibuja un círculo de radio r alrededor del eje.".into(),
            16,
            DIM,
            false,
        ),
    ]
}

fn giro(esc: &Escena, est: &Estado, color: RGBAColor) -> Vec<Linea> {
    let s = esc.sup;
    let alfa = est.alfa();
    let p = s.eje.girar(esc.muestra, alfa);
    let (u, v) = s.eje.perpendiculares();
    let nombres = ["x", "y", "z"];
    vec![
        linea(
            format!("2 · Girar     α = {}°", num(alfa.to_degrees(), 1)),
            24,
            color,
            true,
        ),
        linea(
            format!(
                "P dibuja  {}² + {}² = r²  en el plano  {} = {}",
                nombres[u],
                nombres[v],
                s.eje.nombre(),
                num(esc.muestra.0, 2)
            ),
            17,
            TEXT,
            false,
        ),
        linea(
            format!("Por eso:   {}", s.eje.sustitucion()),
            19,
            CIAN,
            true,
        ),
        linea(format!("{}   →   {}", s.curva, s.ecuacion), 20, color, true),
        linea(
            format!(
                "P = ({}, {}, {})   en la ecuación: {}  (sí está en la superficie)",
                num(p[0], 2),
                num(p[1], 2),
                num(p[2], 2),
                num((s.f)(p), 3)
            ),
            15,
            DIM,
            false,
        ),
        linea(
            "P y su reflejo P' dan media vuelta cada uno: juntos cierran el círculo.".into(),
            15,
            VERDE.mix(0.9),
            false,
        ),
    ]
}

fn cortes(esc: &Escena, est: &Estado, color: RGBAColor) -> Vec<Linea> {
    let s = esc.sup;
    let c = est.c(s);
    let inf = (s.info)(c);
    vec![
        linea(
            format!("3 · Cortes con  {} = {}", s.eje.nombre(), num(c, 2)),
            24,
            color,
            true,
        ),
        linea(s.ecuacion.to_string(), 19, TEXT, true),
        linea(inf.ecuacion, 20, TEXT, false),
        linea(inf.tipo, 19, color, false),
        linea(inf.nota.to_string(), 15, DIM, false),
        linea(
            "Todo corte perpendicular al eje de giro es un círculo (o vacío, o un punto).".into(),
            15,
            DIM,
            false,
        ),
    ]
}
