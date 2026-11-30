//! Lo que se ESCRIBE en cada cuadro: cabecera y panel de información.
//! Aquí solo se arman los textos; dónde y cómo se pintan está en `dibujo/`.

use crate::conica::{Canonica, Definicion, EjeGirado, Forma, P2};
use crate::escena::Escena;
use crate::estilo::{gradiente, CIAN, DIM, TEXT};
use crate::formato::{ecuacion, grados, num, punto, Estilo};
use crate::guion::{Estado, Fase};
use plotters::style::{Color, RGBAColor};

/// Un renglón del panel de información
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

/// Color de la fase actual: avanza por el gradiente con la animación
pub fn color_actual(est: &Estado) -> RGBAColor {
    gradiente(est.total).to_rgba()
}

/// Título y subtítulo de la cabecera
pub fn cabecera(esc: &Escena) -> (String, String) {
    let k = &esc.k;
    let disc = k.original.discriminante();
    // Con disc = 0 basta "= 0"; si no, se dice de qué lado del cero queda
    let signo = if disc < 0.0 {
        " < 0"
    } else if disc > 0.0 {
        " > 0"
    } else {
        ""
    };
    (
        format!("Tarea 6 · Ecuación {} · {}", esc.num, k.forma.nombre()),
        format!(
            "{}        B² − 4AC = {}{}",
            ecuacion(&k.original, ("x", "y"), Estilo::Exacto),
            num(disc, 0),
            signo
        ),
    )
}

/// Forma canónica en los ejes (X, Y): "X²/2.00 + Y²/12.00 = 1", "X² = −1.77Y"...
pub fn forma_canonica(k: &Canonica) -> String {
    let t = k.trasladada;
    match k.forma {
        Forma::Circulo { r } => format!("X² + Y² = {}", num(r * r, 2)),
        Forma::Elipse { .. } => {
            format!("X²/{} + Y²/{} = 1", num(-t.f / t.a, 2), num(-t.f / t.c, 2))
        }
        Forma::Hiperbola { .. } => {
            let (px, py) = (-t.f / t.a, -t.f / t.c);
            match k.eje_focal {
                EjeGirado::X => format!("X²/{} − Y²/{} = 1", num(px, 2), num(-py, 2)),
                EjeGirado::Y => format!("Y²/{} − X²/{} = 1", num(py, 2), num(-px, 2)),
            }
        }
        Forma::Parabola { .. } => match k.eje_focal {
            EjeGirado::Y => format!("X² = {}Y", num(-t.e / t.a, 2)),
            EjeGirado::X => format!("Y² = {}X", num(-t.d / t.c, 2)),
        },
    }
}

/// "x' − 1.34" o "x' + 1.34": la variable menos el desplazamiento, sin "− (−…)"
fn desplazar(var: &str, h: f64) -> String {
    if num(h, 2).starts_with('−') {
        format!("{var} + {}", num(-h, 2))
    } else {
        format!("{var} − {}", num(h, 2))
    }
}

/// Renglones del panel de información para el cuadro actual.
/// `p` es la posición del punto P (solo en la fase 4).
pub fn panel(esc: &Escena, est: &Estado, p: Option<P2>) -> Vec<Linea> {
    let k = &esc.k;
    let color = color_actual(est);
    match est.fase {
        Fase::Giro => giro(k, est, color),
        Fase::Traslado => traslado(k, est, color),
        Fase::Elementos => elementos(esc, est, color),
        Fase::Definicion => definicion(k, p.expect("la fase 4 siempre tiene P"), color),
    }
}

fn giro(k: &Canonica, est: &Estado, color: RGBAColor) -> Vec<Linea> {
    let phi = est.phi(k);
    let g = k.original.girar(phi);
    let o = k.original;
    vec![
        linea(
            format!("1 · Girar los ejes     φ = {}", grados(phi)),
            24,
            color,
            true,
        ),
        linea(ecuacion(&g, ("x'", "y'"), Estilo::Vivo), 18, TEXT, false),
        linea(
            format!(
                "B' = {}   se anula en  cot 2θ = (A − C)/B = {}",
                num(g.b, 2),
                num((o.a - o.c) / o.b, 3)
            ),
            18,
            CIAN,
            false,
        ),
        linea(format!("θ = {}", grados(k.theta)), 18, CIAN, true),
        linea(
            format!(
                "Invariantes:  A' + C' = {}     B'² − 4A'C' = {}",
                num(g.traza(), 2),
                num(g.discriminante(), 2)
            ),
            16,
            DIM,
            false,
        ),
        linea(
            "x = x' cos φ − y' sen φ      y = x' sen φ + y' cos φ".into(),
            16,
            DIM,
            false,
        ),
    ]
}

fn traslado(k: &Canonica, est: &Estado, color: RGBAColor) -> Vec<Linea> {
    let destino = match k.forma {
        Forma::Parabola { .. } => "al vértice",
        _ => "al centro",
    };
    let (h, kk) = k.origen_girado;
    let mut l = vec![linea(
        format!("2 · Trasladar el origen {destino}"),
        24,
        color,
        true,
    )];
    if k.theta != 0.0 {
        l.push(linea(
            ecuacion(&k.girada, ("x'", "y'"), Estilo::Vivo),
            18,
            TEXT,
            false,
        ));
    }
    l.extend([
        linea(
            format!("Completando cuadrados:   {}", forma_canonica(k)),
            20,
            color,
            true,
        ),
        linea(
            format!("X = {},   Y = {}", desplazar("x'", h), desplazar("y'", kk)),
            17,
            TEXT,
            false,
        ),
        linea(
            format!(
                "O' = {} en xy  ·  {} en x'y'",
                punto(k.origen),
                punto((h, kk))
            ),
            17,
            CIAN,
            false,
        ),
        linea(
            format!("Origen ahora en {}", punto(est.origen(k))),
            16,
            DIM,
            false,
        ),
    ]);
    l
}

fn elementos(esc: &Escena, est: &Estado, color: RGBAColor) -> Vec<Linea> {
    let k = &esc.k;
    let mut l = vec![linea(
        format!(
            "3 · Puntos notables     e = {}",
            num(k.forma.excentricidad(), 3)
        ),
        24,
        color,
        true,
    )];
    l.push(linea(forma_canonica(k), 19, TEXT, true));
    for (i, g) in esc.grupos.iter().enumerate() {
        let alfa = est.aparicion(i, esc.grupos.len());
        for t in &g.texto {
            l.push(linea(t.clone(), 17, TEXT.mix(alfa), false));
        }
    }
    l
}

fn definicion(k: &Canonica, p: P2, color: RGBAColor) -> Vec<Linea> {
    let (medida, frase) = match k.definicion(p) {
        Definicion::Radio { pc } => (
            format!("PC = {} = r", num(pc, 3)),
            "Todos los puntos están a la misma distancia del centro",
        ),
        Definicion::SumaFocal { pf1, pf2 } => (
            format!(
                "PF1 + PF2 = {} + {} = {} = 2a",
                num(pf1, 2),
                num(pf2, 2),
                num(pf1 + pf2, 3)
            ),
            "La suma de distancias a los focos es constante",
        ),
        Definicion::DiferenciaFocal { pf1, pf2 } => (
            format!(
                "|PF1 − PF2| = |{} − {}| = {} = 2a",
                num(pf1, 2),
                num(pf2, 2),
                num((pf1 - pf2).abs(), 3)
            ),
            "La diferencia de distancias a los focos es constante",
        ),
        Definicion::FocoDirectriz { pf, pd, .. } => (
            format!("PF = {}     PD = {}", num(pf, 3), num(pd, 3)),
            "Cada punto está igual de lejos del foco y de la directriz",
        ),
    };
    vec![
        linea("4 · La definición se cumple".into(), 24, color, true),
        linea(forma_canonica(k), 19, TEXT, true),
        linea(medida, 21, CIAN, true),
        linea(frase.into(), 17, TEXT, false),
        linea(format!("P = {}", punto(p)), 16, DIM, false),
        linea(
            format!("Excentricidad  e = {}", num(k.forma.excentricidad(), 3)),
            16,
            DIM,
            false,
        ),
    ]
}
