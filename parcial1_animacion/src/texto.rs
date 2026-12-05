//! Lo que se ESCRIBE en cada cuadro.  Aquí solo hay tipos para armar textos;
//! dónde y cómo se pintan está en `dibujo/`.
//!
//! * `Linea`: un renglón del panel de información (abajo a la derecha).
//! * `Renglon` / `Pieza`: un renglón de la **pizarra** (arriba a la derecha),
//!   donde va la cuenta del problema: textos y matrices/determinantes que se
//!   van escribiendo conforme avanza la animación.

use crate::estilo::{gradiente, DIM, TEXT};
use crate::guion::Estado;
use plotters::style::{Color, RGBAColor};

/// Un renglón del panel de información
pub struct Linea {
    pub texto: String,
    pub tam: u32,
    pub color: RGBAColor,
    pub negrita: bool,
}

pub fn linea(texto: impl Into<String>, tam: u32, color: impl Color, negrita: bool) -> Linea {
    Linea {
        texto: texto.into(),
        tam,
        color: color.to_rgba(),
        negrita,
    }
}

/// Título de la fase (grande y del color del avance)
pub fn titulo(texto: impl Into<String>, est: &Estado) -> Linea {
    linea(texto, 24, color_actual(est), true)
}

/// Renglón normal del panel
pub fn normal(texto: impl Into<String>) -> Linea {
    linea(texto, 17, TEXT, false)
}

/// Renglón atenuado (la explicación del "por qué")
pub fn nota(texto: impl Into<String>) -> Linea {
    linea(texto, 15, DIM, false)
}

/// Color de la fase actual: avanza por el gradiente con la animación
pub fn color_actual(est: &Estado) -> RGBAColor {
    gradiente(est.total).to_rgba()
}

/// Barras de una matriz: |…| para determinantes, […] para matrices
#[derive(Clone, Copy, PartialEq)]
pub enum Barras {
    Det,
    Corchete,
}

/// Lo que va en un renglón de la pizarra
pub enum Contenido {
    Texto {
        texto: String,
        negrita: bool,
    },
    Matriz {
        filas: Vec<Vec<String>>,
        barras: Barras,
    },
}

/// Un pedazo de renglón, con su posición horizontal en pixeles.  Las
/// posiciones son fijas (no se miden los textos) para que el dibujo salga
/// igual en Windows que en la vista previa.
pub struct Pieza {
    pub x: i32,
    pub contenido: Contenido,
    pub color: RGBAColor,
}

pub struct Renglon {
    pub piezas: Vec<Pieza>,
    pub tam: u32,
    /// Transparencia: 0 = todavía no se escribe, 1 = ya está
    pub alfa: f64,
}

impl Renglon {
    pub fn nuevo(tam: u32, alfa: f64) -> Renglon {
        Renglon {
            piezas: Vec::new(),
            tam,
            alfa,
        }
    }

    /// Agrega texto en la posición x
    pub fn texto(mut self, x: i32, texto: impl Into<String>, color: impl Color) -> Renglon {
        self.piezas.push(Pieza {
            x,
            contenido: Contenido::Texto {
                texto: texto.into(),
                negrita: false,
            },
            color: color.to_rgba(),
        });
        self
    }

    /// Agrega texto en negritas
    pub fn fuerte(mut self, x: i32, texto: impl Into<String>, color: impl Color) -> Renglon {
        self.piezas.push(Pieza {
            x,
            contenido: Contenido::Texto {
                texto: texto.into(),
                negrita: true,
            },
            color: color.to_rgba(),
        });
        self
    }

    /// Agrega una matriz o determinante; sus entradas ya vienen como texto
    pub fn matriz(
        mut self,
        x: i32,
        filas: Vec<Vec<String>>,
        barras: Barras,
        color: impl Color,
    ) -> Renglon {
        self.piezas.push(Pieza {
            x,
            contenido: Contenido::Matriz { filas, barras },
            color: color.to_rgba(),
        });
        self
    }

    /// Número de renglones de texto que ocupa (las matrices ocupan varios)
    pub fn alto(&self) -> usize {
        self.piezas
            .iter()
            .map(|p| match &p.contenido {
                Contenido::Matriz { filas, .. } => filas.len(),
                Contenido::Texto { .. } => 1,
            })
            .max()
            .unwrap_or(1)
    }
}

/// Matriz de números con formato corto: [[1, 2], [3, 4]] → textos
pub fn entradas<const N: usize>(m: &[[f64; N]], f: impl Fn(f64) -> String) -> Vec<Vec<String>> {
    m.iter()
        .map(|fila| fila.iter().map(|&x| f(x)).collect())
        .collect()
}
