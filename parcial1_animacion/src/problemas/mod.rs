//! Los problemas del Primer Parcial, uno por archivo.
//!
//! Cada archivo tiene: los datos del examen, la matemática (con pruebas
//! resueltas a mano y una prueba independiente), las fases de su animación
//! y los textos de la pizarra y del panel.  El dibujo de cada uno está en
//! `dibujo/` con el mismo nombre.

pub mod area;
pub mod giro;
pub mod plano;
pub mod rectas;
pub mod reflexion;
pub mod rotacion;
pub mod traslacion;
pub mod volumen;

use crate::guion::{Estado, Fase};
use crate::texto::{Linea, Renglon};

/// Una animación: uno de los incisos del examen.
/// (Las variantes miden distinto —la traslación guarda sus curvas—, pero
/// solo hay 10 escenas: no vale la pena meterlas en `Box`.)
#[allow(clippy::large_enum_variant)]
pub enum Escena {
    Area(area::Area),
    Volumen(volumen::Volumen),
    Recta(rectas::Recta),
    Plano(plano::Plano),
    Rotacion(rotacion::Rotacion),
    Reflexion(reflexion::Reflexion),
    Traslacion(traslacion::Traslacion),
    Giro(giro::Giro),
}

/// Todas las animaciones, con el nombre de su archivo:
/// salida/problema<ID>.gif
pub fn escenas() -> Vec<(&'static str, Escena)> {
    let [r_a, r_b] = rectas::Recta::examen();
    let [t_a, t_b] = traslacion::Traslacion::examen();
    vec![
        ("1i", Escena::Area(area::Area::examen())),
        ("1ii", Escena::Volumen(volumen::Volumen::examen())),
        ("2a", Escena::Recta(r_a)),
        ("2b", Escena::Recta(r_b)),
        ("3", Escena::Plano(plano::Plano::examen())),
        ("4a", Escena::Rotacion(rotacion::Rotacion::examen())),
        ("4b", Escena::Reflexion(reflexion::Reflexion::examen())),
        ("5a", Escena::Traslacion(t_a)),
        ("5b", Escena::Traslacion(t_b)),
        ("6", Escena::Giro(giro::Giro::examen())),
    ]
}

/// Para no repetir el `match` en cada método: llama al mismo método en el
/// problema que sea.
macro_rules! en_cada {
    ($esc:expr, $p:ident => $cuerpo:expr) => {
        match $esc {
            Escena::Area($p) => $cuerpo,
            Escena::Volumen($p) => $cuerpo,
            Escena::Recta($p) => $cuerpo,
            Escena::Plano($p) => $cuerpo,
            Escena::Rotacion($p) => $cuerpo,
            Escena::Reflexion($p) => $cuerpo,
            Escena::Traslacion($p) => $cuerpo,
            Escena::Giro($p) => $cuerpo,
        }
    };
}

impl Escena {
    pub fn fases(&self) -> Vec<Fase> {
        en_cada!(self, p => p.fases())
    }
    pub fn cabecera(&self) -> (String, String) {
        en_cada!(self, p => p.cabecera())
    }
    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        en_cada!(self, p => p.pizarra(est))
    }
    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        en_cada!(self, p => p.info(est))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::guion::plan;

    /// Todos los textos se pueden armar en todos los cuadros sin tronar
    /// (p. ej. la definición siempre se cumple a lo largo del recorrido)
    #[test]
    fn todos_los_cuadros_tienen_texto() {
        for (_, esc) in escenas() {
            for est in plan(&esc.fases()) {
                assert!(!esc.info(&est).is_empty());
                esc.pizarra(&est);
            }
        }
    }
}
