//! Todo lo que se calcula UNA vez por ecuación y no cambia entre cuadros.

use crate::conica::{Canonica, Coeficientes, Elementos, Forma, P2};
use crate::dibujo::recorte::Ventana;
use crate::notables::{grupos, Grupo, GRUPOS};
use crate::problemas::Ecuacion;

/// Puntos por rama de la curva (suficientes para que se vea lisa)
const PUNTOS_CURVA: usize = 1500;
/// Puntos del recorrido de P en la fase de la definición
const PUNTOS_RECORRIDO: usize = 600;
/// Muestras de φ para la gráfica de coeficientes (de 0° a 90°)
const MUESTRAS_PHI: usize = 181;

pub struct Escena {
    pub num: u32,
    pub k: Canonica,
    pub el: Elementos,
    /// Puntos notables en el orden en que aparecen
    pub grupos: [Grupo; GRUPOS],
    pub ventana: Ventana,
    /// La curva completa (sin recortar; se recorta al dibujar)
    pub ramas: Vec<Vec<P2>>,
    /// Camino del punto P en la fase 4 (se queda dentro de la ventana)
    pub recorrido: Vec<Vec<P2>>,
    /// (φ en grados, coeficientes girados φ) para φ ∈ [0°, 90°]
    pub muestras: Vec<(f64, Coeficientes)>,
}

impl Escena {
    pub fn nueva(ec: &Ecuacion) -> Escena {
        let k = Canonica::de(ec.coef);
        let ventana = Ventana {
            x: ec.ventana.0,
            y: ec.ventana.1,
        };
        assert!(
            ventana.holgura(k.origen) > 0.0,
            "La ventana de la ecuación {} no contiene a O' = {:?}",
            ec.num,
            k.origen
        );
        // La ventana se agranda al ajustar el aspecto: con 3× sobra
        let ramas = k.ramas(3.0 * ventana.alcance(k.origen), PUNTOS_CURVA);
        // P solo recorre lo que se ve: hasta el 90 % de la distancia al borde
        let recorrido = match k.forma {
            Forma::Circulo { .. } | Forma::Elipse { .. } => k.ramas(1.0, PUNTOS_RECORRIDO),
            _ => k.ramas(0.9 * ventana.holgura(k.origen), PUNTOS_RECORRIDO),
        };
        let muestras = (0..MUESTRAS_PHI)
            .map(|i| {
                let grados = 90.0 * i as f64 / (MUESTRAS_PHI - 1) as f64;
                (grados, ec.coef.girar(grados.to_radians()))
            })
            .collect();
        let el = k.elementos();
        Escena {
            num: ec.num,
            grupos: grupos(&k, &el),
            el,
            k,
            ventana,
            ramas,
            recorrido,
            muestras,
        }
    }

    /// Posición de P cuando ya recorrió la fracción s ∈ [0, 1] del camino,
    /// y el pedazo de camino que ya dejó atrás (una lista por rama).
    pub fn punto_p(&self, s: f64) -> (P2, Vec<Vec<P2>>) {
        let total: usize = self.recorrido.iter().map(Vec::len).sum();
        let mut falta = ((total - 1) as f64 * s.clamp(0.0, 1.0)).round() as usize;
        let mut estela = Vec::new();
        for rama in &self.recorrido {
            if falta < rama.len() {
                estela.push(rama[..=falta].to_vec());
                return (rama[falta], estela);
            }
            estela.push(rama.clone());
            falta -= rama.len();
        }
        unreachable!("s está en [0, 1], así que P siempre cae en alguna rama")
    }
}
