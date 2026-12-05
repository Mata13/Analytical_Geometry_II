//! # Problema 1 ii) · Volumen del paralelepípedo con aristas −2i, j, 3k
//!
//! El volumen es el valor absoluto del triple producto:
//!
//!     u · (v × w) = | −2  0  0 |
//!                   |  0  1  0 |  = −2·(1·3 − 0·0) − 0 + 0 = −6   ⟹   V = 6
//!                   |  0  0  3 |
//!
//! Fases:  1. las tres aristas,  2. la base (área |u × v|),
//!         3. la base sube a lo largo de w y el sólido "nace": V = base × altura.

use crate::algebra::{cruz, det3, escala3, norma3, punto3, suma3, P3};
use crate::estilo::{CIAN, DIM, ORO, TEXT, VERDE};
use crate::formato::{corto, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::texto::{entradas, normal, nota, titulo, Barras, Linea, Renglon};

pub struct Volumen {
    pub u: P3,
    pub v: P3,
    pub w: P3,
}

impl Volumen {
    /// Datos del examen: −2i, j, 3k
    pub fn examen() -> Volumen {
        Volumen {
            u: [-2.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            w: [0.0, 0.0, 3.0],
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![fase("Aristas", 42), fase("Base", 56), fase("Volumen", 96)]
    }

    pub fn triple(&self) -> f64 {
        det3(self.u, self.v, self.w)
    }

    pub fn normal_base(&self) -> P3 {
        cruz(self.u, self.v)
    }

    /// Altura = componente de w sobre la normal de la base:  |w · n̂|
    pub fn altura(&self) -> f64 {
        let n = self.normal_base();
        (punto3(self.w, n) / norma3(n)).abs()
    }

    /// Caja CÚBICA que contiene al sólido y al origen, con holgura
    pub fn caja(&self) -> [(f64, f64); 3] {
        let mut pts = vec![[0.0; 3]];
        for (i, j, k) in [
            (0.0, 0.0, 1.0),
            (1.0, 1.0, 1.0),
            (1.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
        ] {
            pts.push(suma3(
                suma3(escala3(i, self.u), escala3(j, self.v)),
                escala3(k, self.w),
            ));
        }
        pts.push(self.normal_base());
        caja_cubica(&pts, 0.45)
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 1 ii) · Volumen del paralelepípedo".into(),
            format!(
                "Aristas  u = −2i = {}   v = j = {}   w = 3k = {}",
                vec_corto(&self.u),
                vec_corto(&self.v),
                vec_corto(&self.w)
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (u, v, w) = (self.u, self.v, self.w);
        let ent = |x: f64| corto(x, 3);
        let m = entradas(&[u, v, w], ent);
        let t = self.triple();
        // Desarrollo por el primer renglón: u₁·C₁ − u₂·C₂ + u₃·C₃
        let c1 = v[1] * w[2] - v[2] * w[1];
        let c2 = v[0] * w[2] - v[2] * w[0];
        let c3 = v[0] * w[1] - v[1] * w[0];
        let n = self.normal_base();
        vec![
            Renglon::nuevo(18, est.tramo(0, 0.6, 1.0))
                .texto(0, "u · (v × w) =", TEXT)
                .matriz(126, m, Barras::Det, ORO)
                .texto(270, "← u, v, w en renglones", DIM),
            Renglon::nuevo(17, est.tramo(1, 0.0, 0.35)).texto(
                0,
                format!(
                    "= ({})({}) − ({})({}) + ({})({}) = {}",
                    ent(u[0]),
                    ent(c1),
                    ent(u[1]),
                    ent(c2),
                    ent(u[2]),
                    ent(c3),
                    ent(t)
                ),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.4, 0.8)).texto(
                0,
                format!(
                    "Base:  u × v = {}     |u × v| = {}",
                    vec_corto(&n),
                    corto(norma3(n), 3)
                ),
                CIAN,
            ),
            Renglon::nuevo(17, est.tramo(2, 0.2, 0.5)).texto(
                0,
                format!(
                    "Altura:  |w · n|/|n| = {}     base × altura = {} × {} = {}",
                    corto(self.altura(), 3),
                    corto(norma3(n), 3),
                    corto(self.altura(), 3),
                    corto(norma3(n) * self.altura(), 3)
                ),
                VERDE,
            ),
            Renglon::nuevo(22, est.tramo(2, 0.7, 1.0)).fuerte(
                0,
                format!("V = |{}| = {} u³", ent(t), ent(t.abs())),
                ORO,
            ),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · Las tres aristas", est),
                normal("u = −2i  (magenta),   v = j  (cian),   w = 3k  (verde)"),
                normal("Salen del mismo vértice: el origen."),
                nota("Las tres caras que pasan por el origen son paralelogramos."),
            ],
            1 => vec![
                titulo("2 · La base: el paralelogramo de u y v", est),
                normal(format!(
                    "Área de la base = |u × v| = {}",
                    corto(norma3(self.normal_base()), 3)
                )),
                normal("u × v es perpendicular a la base (flecha dorada)."),
                nota("Es el mismo truco del inciso i), ahora en el piso z = 0."),
            ],
            _ => {
                let s = est.t(2);
                let base = norma3(self.normal_base());
                vec![
                    titulo("3 · La base sube a lo largo de w", est),
                    normal(format!(
                        "altura = {}     volumen = {} × {} = {}",
                        corto(s * self.altura(), 2),
                        corto(base, 2),
                        corto(s * self.altura(), 2),
                        corto(s * base * self.altura(), 2)
                    )),
                    normal(format!(
                        "Triple producto  u · (v × w) = {}   →   V = {}",
                        corto(self.triple(), 3),
                        corto(self.triple().abs(), 3)
                    )),
                    nota("Signo −: u, v, w (en ese orden) forman un sistema izquierdo."),
                ]
            }
        }
    }
}

/// Caja cúbica (mismo largo en x, y, z) que contiene a todos los puntos
pub fn caja_cubica(pts: &[P3], margen: f64) -> [(f64, f64); 3] {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for e in 0..3 {
            lo[e] = lo[e].min(p[e]);
            hi[e] = hi[e].max(p[e]);
        }
    }
    let lado = (0..3).map(|e| hi[e] - lo[e]).fold(0.0, f64::max) + 2.0 * margen;
    let mut caja = [(0.0, 0.0); 3];
    for e in 0..3 {
        let c = (lo[e] + hi[e]) / 2.0;
        caja[e] = (c - lado / 2.0, c + lado / 2.0);
    }
    caja
}

/// El sólido con la base subida hasta la fracción `s` de w:
/// caras (lista de esquinas) y aristas.
pub fn solido(p: &Volumen, s: f64) -> (Vec<Vec<P3>>, Vec<[P3; 2]>) {
    let o = [0.0; 3];
    let (u, v) = (p.u, p.v);
    let h = escala3(s, p.w);
    let abajo = [o, u, suma3(u, v), v];
    let arriba: Vec<P3> = abajo.iter().map(|q| suma3(*q, h)).collect();
    let mut caras = vec![abajo.to_vec(), arriba.clone()];
    let mut aristas = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        caras.push(vec![abajo[i], abajo[j], arriba[j], arriba[i]]);
        aristas.push([abajo[i], abajo[j]]);
        aristas.push([arriba[i], arriba[j]]);
        aristas.push([abajo[i], arriba[i]]);
    }
    (caras, aristas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelto a mano: det = −6, V = 6
    #[test]
    fn volumen_6() {
        let p = Volumen::examen();
        assert_eq!(p.triple(), -6.0);
    }

    /// Prueba independiente: base × altura (sin el determinante 3×3)
    #[test]
    fn base_por_altura() {
        let p = Volumen::examen();
        let base = norma3(p.normal_base());
        assert!((base * p.altura() - 6.0).abs() < 1e-12);
    }

    /// La caja es cúbica y contiene al sólido completo
    #[test]
    fn caja_cubica_contiene_todo() {
        let p = Volumen::examen();
        let c = p.caja();
        let lado = c[0].1 - c[0].0;
        for (lo, hi) in c {
            assert!((hi - lo - lado).abs() < 1e-12);
        }
        let (caras, _) = solido(&p, 1.0);
        for q in caras.iter().flatten() {
            for e in 0..3 {
                assert!(c[e].0 < q[e] && q[e] < c[e].1);
            }
        }
    }
}
