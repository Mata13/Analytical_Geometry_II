//! Lo que se calcula una vez por superficie, y las caras de la superficie
//! que ya barrió la curva al girar un ángulo α.

use crate::revolucion::{barrido, normal, P2, P3};
use crate::superficies::{linspace, Info, Superficie};
use std::f64::consts::TAU;

/// Columnas de ángulo de la malla (en la vuelta completa)
const COLUMNAS: usize = 48;
/// Cortes que se quedan pintados en la fase 3
const FANTASMAS: usize = 13;
/// Dirección de la luz para sombrear las caras (unitaria, en x y z)
const LUZ: P3 = [0.48, 0.36, 0.80];

/// Una cara (cuadrilátero) de la superficie, lista para pintar
pub struct Cara {
    pub esquinas: [P3; 4],
    /// Posición a lo largo del eje, 0 → 1 (para el color del gradiente)
    pub t: f64,
    /// Iluminación 0 → 1 (|normal · luz|: se ven igual por dentro y por fuera)
    pub luz: f64,
}

pub struct Escena<'a> {
    pub sup: &'a Superficie,
    pub perfil: Vec<Vec<P2>>,
    /// El punto P (h, r) que se sigue en el giro
    pub muestra: P2,
    /// (c, info) de los cortes que se quedan pintados
    pub fantasmas: Vec<(f64, Info)>,
}

impl<'a> Escena<'a> {
    pub fn nueva(sup: &'a Superficie) -> Escena<'a> {
        let (a, b) = sup.cortes;
        let muestra = sup.punto_muestra();
        let residuo = (sup.g)(sup.eje.a_plano(muestra));
        assert!(
            residuo.abs() < 1e-9,
            "Problema {}: P no está en la curva (residuo {residuo})",
            sup.id
        );
        Escena {
            sup,
            perfil: (sup.perfil)(),
            muestra,
            fantasmas: linspace(a, b, FANTASMAS)
                .map(|c| (c, (sup.info)(c)))
                .collect(),
        }
    }

    /// 0 → 1 a lo largo del eje de giro dentro de la caja
    pub fn t_eje(&self, h: f64) -> f64 {
        let (a, b) = self.sup.caja[self.sup.eje.indice()];
        (h - a) / (b - a)
    }

    /// Las caras ya barridas cuando la curva giró α.  La columna que va
    /// creciendo se recorta en α, así la superficie avanza suave.
    pub fn caras(&self, alfa: f64) -> Vec<Cara> {
        let eje = self.sup.eje;
        let paso = TAU / COLUMNAS as f64;
        let mut caras = Vec::new();
        for rama in &self.perfil {
            for par in rama.windows(2) {
                let (p, q) = (par[0], par[1]);
                for j in 0..COLUMNAS {
                    let b0 = j as f64 * paso;
                    for (a0, a1) in barrido(b0, b0 + paso, alfa) {
                        let esquinas = [
                            eje.girar(p, a0),
                            eje.girar(q, a0),
                            eje.girar(q, a1),
                            eje.girar(p, a1),
                        ];
                        let n = normal(&esquinas);
                        let largo = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                        // Si p está en un polo (r = 0), dos esquinas coinciden y
                        // la normal sale nula: se usa una luz media
                        let luz = if largo > 1e-12 {
                            ((n[0] * LUZ[0] + n[1] * LUZ[1] + n[2] * LUZ[2]) / largo).abs()
                        } else {
                            0.5
                        };
                        caras.push(Cara {
                            esquinas,
                            t: self.t_eje((p.0 + q.0) / 2.0),
                            luz,
                        });
                    }
                }
            }
        }
        caras
    }

    /// Meridianos (la curva en ángulos fijos) y paralelos (círculos de cada
    /// punto del perfil), solo en la parte ya barrida.
    pub fn malla(&self, alfa: f64) -> Vec<Vec<P3>> {
        let eje = self.sup.eje;
        let mut lineas = Vec::new();
        for k in 0..COLUMNAS / 4 {
            let beta = k as f64 * 4.0 * TAU / COLUMNAS as f64;
            if barrido(beta, beta + 1e-9, alfa).is_empty() {
                continue;
            }
            for rama in &self.perfil {
                lineas.push(rama.iter().map(|&p| eje.girar(p, beta)).collect());
            }
        }
        for rama in &self.perfil {
            for &p in rama.iter().step_by(4) {
                for (a0, a1) in barrido(0.0, TAU, alfa) {
                    lineas.push(linspace(a0, a1, 40).map(|a| eje.girar(p, a)).collect());
                }
            }
        }
        lineas
    }

    /// La curva completa (perfil y su reflejo) girada un ángulo α
    pub fn curva(&self, alfa: f64) -> Vec<Vec<P3>> {
        let eje = self.sup.eje;
        let mut lineas = Vec::new();
        for rama in &self.perfil {
            lineas.push(rama.iter().map(|&p| eje.girar(p, alfa)).collect());
            lineas.push(
                rama.iter()
                    .map(|&p| eje.girar(p, alfa + std::f64::consts::PI))
                    .collect(),
            );
        }
        lineas
    }

    /// Círculo de radio r en el plano  eje = c, de ángulo a0 a a1
    pub fn arco(&self, c: f64, r: f64, a0: f64, a1: f64) -> Vec<P3> {
        linspace(a0, a1, 73)
            .map(|a| self.sup.eje.girar((c, r), a))
            .collect()
    }
}
