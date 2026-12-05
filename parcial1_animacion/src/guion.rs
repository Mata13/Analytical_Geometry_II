//! El guion de cada animación: qué fase toca en cada cuadro.
//!
//! Cada problema dice sus fases (nombre y cuántos cuadros dura cada una) y
//! aquí se arma la lista de cuadros, con una pausa al final de cada fase
//! para que dé tiempo de leer.

use crate::estilo::suave;

/// Pausa al terminar cada fase (cuadros de 50 ms)
const PAUSA: usize = 8;
/// Pausa más larga al terminar la animación
const PAUSA_FINAL: usize = 18;
pub const DELAY_MS: u32 = 50;

#[derive(Debug, Clone, Copy)]
pub struct Fase {
    pub nombre: &'static str,
    pub cuadros: usize,
}

pub const fn fase(nombre: &'static str, cuadros: usize) -> Fase {
    Fase { nombre, cuadros }
}

/// Un cuadro de la animación.
#[derive(Debug, Clone, Copy)]
pub struct Estado {
    /// Número de fase, empezando en 0
    pub fase: usize,
    /// Avance dentro de la fase, 0 → 1 (se queda en 1 durante la pausa)
    pub avance: f64,
    /// Avance de toda la animación, 0 → 1 (para la barra y la cámara)
    pub total: f64,
}

impl Estado {
    /// Avance suavizado de la fase `f`: 0 antes de ella, 1 después.
    pub fn t(&self, f: usize) -> f64 {
        self.tramo(f, 0.0, 1.0)
    }

    /// Como `t`, pero solo dentro del tramo [a, b] de la fase `f`
    /// (así se encadenan cosas dentro de una misma fase).
    pub fn tramo(&self, f: usize, a: f64, b: f64) -> f64 {
        use std::cmp::Ordering::*;
        match self.fase.cmp(&f) {
            Less => 0.0,
            Greater => 1.0,
            Equal => suave((self.avance - a) / (b - a)),
        }
    }

    /// ¿Ya empezó la fase `f`?
    pub fn desde(&self, f: usize) -> bool {
        self.fase >= f
    }
}

/// Lista de todos los cuadros de una animación.
pub fn plan(fases: &[Fase]) -> Vec<Estado> {
    let ultima = fases.len() - 1;
    let pausa = |i: usize| if i == ultima { PAUSA_FINAL } else { PAUSA };
    let n_total: usize = fases
        .iter()
        .enumerate()
        .map(|(i, f)| f.cuadros + pausa(i))
        .sum();
    let mut cuadros = Vec::with_capacity(n_total);
    for (i, f) in fases.iter().enumerate() {
        for j in 0..f.cuadros + pausa(i) {
            cuadros.push(Estado {
                fase: i,
                avance: (j as f64 / (f.cuadros - 1) as f64).min(1.0),
                total: cuadros.len() as f64 / (n_total - 1) as f64,
            });
        }
    }
    cuadros
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_plan_empieza_en_0_y_termina_en_1() {
        let p = plan(&[fase("a", 10), fase("b", 20)]);
        assert_eq!(p.len(), 10 + PAUSA + 20 + PAUSA_FINAL);
        assert_eq!(p[0].total, 0.0);
        assert_eq!(p.last().unwrap().total, 1.0);
        assert_eq!(p.last().unwrap().avance, 1.0);
        // t(0) es 1 en cuanto termina la fase 0
        assert_eq!(p[10].t(0), 1.0);
        assert_eq!(p[0].t(1), 0.0);
    }
}
