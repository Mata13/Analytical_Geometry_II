//! Recortar curvas y rectas a la ventana del plano.
//!
//! plotters no recorta las líneas que se salen de la gráfica, así que las
//! ramas de hipérbolas y parábolas (que son infinitas) se cortan aquí con el
//! algoritmo de Liang–Barsky.

use crate::conica::{Recta, P2};

#[derive(Debug, Clone, Copy)]
pub struct Ventana {
    pub x: (f64, f64),
    pub y: (f64, f64),
}

impl Ventana {
    pub fn ancho(&self) -> f64 {
        self.x.1 - self.x.0
    }
    pub fn alto(&self) -> f64 {
        self.y.1 - self.y.0
    }

    /// Agranda el rango corto para que 1 unidad mida lo mismo en x que en y
    /// (si no, los círculos se verían ovalados y los ángulos chuecos).
    /// `aspecto` = ancho / alto del área de dibujo en pixeles.
    pub fn con_aspecto(&self, aspecto: f64) -> Ventana {
        if self.ancho() / self.alto() < aspecto {
            let m = (self.x.0 + self.x.1) / 2.0;
            let h = self.alto() * aspecto / 2.0;
            Ventana {
                x: (m - h, m + h),
                y: self.y,
            }
        } else {
            let m = (self.y.0 + self.y.1) / 2.0;
            let h = self.ancho() / aspecto / 2.0;
            Ventana {
                x: self.x,
                y: (m - h, m + h),
            }
        }
    }

    /// Distancia del punto p al borde más cercano (negativa si está fuera)
    pub fn holgura(&self, p: P2) -> f64 {
        (p.0 - self.x.0)
            .min(self.x.1 - p.0)
            .min(p.1 - self.y.0)
            .min(self.y.1 - p.1)
    }

    /// Distancia del punto p a la esquina más lejana
    pub fn alcance(&self, p: P2) -> f64 {
        let dx = (p.0 - self.x.0).abs().max((self.x.1 - p.0).abs());
        let dy = (p.1 - self.y.0).abs().max((self.y.1 - p.1).abs());
        dx.hypot(dy)
    }

    /// Parte del segmento a→b dentro de la ventana (Liang–Barsky), o None
    pub fn segmento(&self, a: P2, b: P2) -> Option<(P2, P2)> {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-dx, a.0 - self.x.0),
            (dx, self.x.1 - a.0),
            (-dy, a.1 - self.y.0),
            (dy, self.y.1 - a.1),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return None; // paralelo y por fuera
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        (t0 <= t1).then_some({
            (
                (a.0 + t0 * dx, a.1 + t0 * dy),
                (a.0 + t1 * dx, a.1 + t1 * dy),
            )
        })
    }

    /// Una polilínea recortada: puede quedar partida en varios pedazos.
    pub fn polilinea(&self, puntos: &[P2]) -> Vec<Vec<P2>> {
        let mut pedazos: Vec<Vec<P2>> = Vec::new();
        let mut actual: Vec<P2> = Vec::new();
        for par in puntos.windows(2) {
            match self.segmento(par[0], par[1]) {
                Some((a, b)) => {
                    if actual.is_empty() {
                        actual.push(a);
                    }
                    actual.push(b);
                    // Si el segmento salió de la ventana, se cierra el pedazo
                    if b != par[1] {
                        pedazos.push(std::mem::take(&mut actual));
                    }
                }
                None => {
                    if !actual.is_empty() {
                        pedazos.push(std::mem::take(&mut actual));
                    }
                }
            }
        }
        if actual.len() > 1 {
            pedazos.push(actual);
        }
        pedazos
    }

    /// La parte visible de una recta infinita
    pub fn recta(&self, r: &Recta) -> Option<(P2, P2)> {
        let l = 10.0 * self.alcance(r.punto);
        let a = (r.punto.0 - l * r.dir.0, r.punto.1 - l * r.dir.1);
        let b = (r.punto.0 + l * r.dir.0, r.punto.1 + l * r.dir.1);
        self.segmento(a, b)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn segmento_que_cruza() {
        let v = Ventana {
            x: (0.0, 1.0),
            y: (0.0, 1.0),
        };
        let (a, b) = v.segmento((-1.0, 0.5), (2.0, 0.5)).unwrap();
        assert_eq!((a, b), ((0.0, 0.5), (1.0, 0.5)));
        assert!(v.segmento((-1.0, 2.0), (2.0, 2.0)).is_none());
    }
}
