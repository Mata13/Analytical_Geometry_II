//! El guion de la animación: qué fase toca en cada cuadro.
//!
//!   1. Giro       los ejes x', y' giran de 0 a θ y el término B'x'y' se apaga
//!   2. Traslado   el origen viaja de (0, 0) al centro / vértice O'
//!   3. Elementos  aparecen centro, vértices, focos, asíntotas o directriz
//!   4. Definición un punto P recorre la curva midiendo PF₁ + PF₂, PF = PD...

use crate::conica::{Canonica, P2};
use crate::estilo::suave;

// Cuadros de cada fase (a 50 ms por cuadro) y pausa al terminar cada una
const CUADROS_GIRO: usize = 54;
const CUADROS_TRASLADO: usize = 36;
const CUADROS_ELEMENTOS: usize = 40;
const CUADROS_DEFINICION: usize = 72;
const PAUSA: usize = 8;
const PAUSA_FINAL: usize = 16;
pub const DELAY_MS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fase {
    Giro,
    Traslado,
    Elementos,
    Definicion,
}

impl Fase {
    pub fn numero(self) -> usize {
        match self {
            Fase::Giro => 1,
            Fase::Traslado => 2,
            Fase::Elementos => 3,
            Fase::Definicion => 4,
        }
    }
}

/// Un cuadro de la animación.
#[derive(Debug, Clone, Copy)]
pub struct Estado {
    pub fase: Fase,
    /// Avance dentro de la fase, 0 → 1 (se queda en 1 durante la pausa)
    pub avance: f64,
    /// Avance de toda la animación, 0 → 1 (para la barra de progreso)
    pub total: f64,
}

impl Estado {
    /// Ángulo actual de los ejes girados
    pub fn phi(&self, k: &Canonica) -> f64 {
        match self.fase {
            Fase::Giro => k.theta * suave(self.avance),
            _ => k.theta,
        }
    }

    /// Origen actual de los ejes móviles, en (x, y)
    pub fn origen(&self, k: &Canonica) -> P2 {
        match self.fase {
            Fase::Giro => (0.0, 0.0),
            Fase::Traslado => {
                let s = suave(self.avance);
                (k.origen.0 * s, k.origen.1 * s)
            }
            _ => k.origen,
        }
    }

    /// Transparencia (0 → 1) del elemento número `i` de `n` en la fase 3:
    /// van apareciendo uno tras otro.
    pub fn aparicion(&self, i: usize, n: usize) -> f64 {
        match self.fase {
            Fase::Giro | Fase::Traslado => 0.0,
            Fase::Elementos => {
                let inicio = i as f64 / n as f64;
                suave((self.avance - inicio) * n as f64 * 0.8)
            }
            Fase::Definicion => 1.0,
        }
    }
}

/// Lista de todos los cuadros.  Si θ = 0 (no hay término mixto) se omite el giro.
pub fn plan(k: &Canonica) -> Vec<Estado> {
    let mut fases = Vec::new();
    if k.theta != 0.0 {
        fases.push((Fase::Giro, CUADROS_GIRO, PAUSA));
    }
    fases.push((Fase::Traslado, CUADROS_TRASLADO, PAUSA));
    fases.push((Fase::Elementos, CUADROS_ELEMENTOS, PAUSA));
    fases.push((Fase::Definicion, CUADROS_DEFINICION, PAUSA_FINAL));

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
