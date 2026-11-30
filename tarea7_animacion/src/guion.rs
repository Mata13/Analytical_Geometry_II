//! El guion de la animación: qué fase toca en cada cuadro.
//!
//! 1. **Curva**: la curva en el plano xy, el eje de giro y un punto P con su distancia r al eje.
//! 2. **Giro**: la curva gira y la superficie va naciendo; P dibuja su círculo.
//! 3. **Cortes**: un plano perpendicular al eje la recorre; siempre son círculos.

use crate::estilo::suave;
use crate::superficies::Superficie;
use std::f64::consts::PI;

const CUADROS_CURVA: usize = 34;
const CUADROS_GIRO: usize = 96;
const CUADROS_CORTES: usize = 84;
const PAUSA: usize = 8;
const PAUSA_FINAL: usize = 16;
pub const DELAY_MS: u32 = 50;

/// La cámara gira 1.25π (algo más de media vuelta) en toda la animación
const GIRO_CAMARA: f64 = 1.25 * PI;
const YAW_INICIAL: f64 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fase {
    Curva,
    Giro,
    Cortes,
}

impl Fase {
    pub fn numero(self) -> usize {
        match self {
            Fase::Curva => 1,
            Fase::Giro => 2,
            Fase::Cortes => 3,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Estado {
    pub fase: Fase,
    /// Avance dentro de la fase, 0 → 1 (se queda en 1 durante la pausa)
    pub avance: f64,
    /// Avance de toda la animación, 0 → 1
    pub total: f64,
}

impl Estado {
    /// Cuánto ha girado la curva: de 0 a π (con media vuelta basta, porque
    /// la curva y su reflejo barren cada uno la mitad de la superficie)
    pub fn alfa(&self) -> f64 {
        match self.fase {
            Fase::Curva => 0.0,
            Fase::Giro => PI * suave(self.avance),
            Fase::Cortes => PI,
        }
    }

    /// Posición del plano de corte  eje = c
    pub fn c(&self, s: &Superficie) -> f64 {
        let (a, b) = s.cortes;
        a + suave(self.avance) * (b - a)
    }

    /// Ángulo de la cámara
    pub fn yaw(&self) -> f64 {
        YAW_INICIAL + GIRO_CAMARA * self.total
    }
}

pub fn plan() -> Vec<Estado> {
    let fases = [
        (Fase::Curva, CUADROS_CURVA, PAUSA),
        (Fase::Giro, CUADROS_GIRO, PAUSA),
        (Fase::Cortes, CUADROS_CORTES, PAUSA_FINAL),
    ];
    let n_total: usize = fases.iter().map(|(_, n, p)| n + p).sum();
    let mut cuadros = Vec::with_capacity(n_total);
    for (fase, n, pausa) in fases {
        for i in 0..n + pausa {
            cuadros.push(Estado {
                fase,
                avance: (i as f64 / (n - 1) as f64).min(1.0),
                total: cuadros.len() as f64 / (n_total - 1) as f64,
            });
        }
    }
    cuadros
}
