//! # Problema 3 · El plano por A = (−1, 2, 4), B = (0, 1, −5), C = (0, −2, 3)
//!
//!   AB = (1, −1, −9),  AC = (1, −4, −1)
//!   n = AB × AC = (−35, −8, −3)   (usamos (35, 8, 3), apunta al otro lado)
//!   Punto-normal:  35(x + 1) + 8(y − 2) + 3(z − 4) = 0
//!   General:       35x + 8y + 3z + 7 = 0
//!   Normal (Hesse): se divide entre −|n| = −√1298 (el signo contrario al de D)
//!       −(35/√1298)x − (8/√1298)y − (3/√1298)z − 7/√1298 = 0
//!   así  p = 7/√1298 ≈ 0.194  es la distancia del origen al plano.
//!
//! Fases:  1. los tres puntos,  2. AB, AC y su producto cruz n,
//!         3. el plano: todo X con  n · (X − A) = 0.

use crate::algebra::{cruz, escala3, norma3, punto3, resta3, suma3, P3};
use crate::estilo::{CIAN, DIM, ORO, TEXT};
use crate::formato::{corto, exacto, lineal, menos, num, vec_corto};
use crate::guion::{fase, Estado, Fase};
use crate::texto::{normal, nota, titulo, Barras, Linea, Renglon};

pub struct Plano {
    pub a: P3,
    pub b: P3,
    pub c: P3,
}

impl Plano {
    pub fn examen() -> Plano {
        Plano {
            a: [-1.0, 2.0, 4.0],
            b: [0.0, 1.0, -5.0],
            c: [0.0, -2.0, 3.0],
        }
    }

    pub fn fases(&self) -> Vec<Fase> {
        vec![fase("Puntos", 44), fase("Normal", 88), fase("Plano", 96)]
    }

    pub fn ab(&self) -> P3 {
        resta3(self.b, self.a)
    }
    pub fn ac(&self) -> P3 {
        resta3(self.c, self.a)
    }

    /// n = AB × AC, tal cual sale de la cuenta
    pub fn n_cruz(&self) -> P3 {
        cruz(self.ab(), self.ac())
    }

    /// La normal que se usa en las ecuaciones: la del producto cruz,
    /// volteada si hace falta para que el primer coeficiente sea positivo
    pub fn n(&self) -> P3 {
        let n = self.n_cruz();
        let primero = n.iter().find(|x| x.abs() > 1e-12).copied().unwrap_or(1.0);
        if primero < 0.0 {
            escala3(-1.0, n)
        } else {
            n
        }
    }

    /// D de  n·X + D = 0:  D = −n·A
    pub fn d(&self) -> f64 {
        -punto3(self.n(), self.a)
    }

    pub fn caja(&self) -> [(f64, f64); 3] {
        [(-5.6, 5.6); 3]
    }

    pub fn general(&self) -> String {
        let n = self.n();
        format!(
            "{} = 0",
            lineal(&[(n[0], "x"), (n[1], "y"), (n[2], "z"), (self.d(), "")])
        )
    }

    pub fn punto_normal(&self) -> String {
        let (n, a) = (self.n(), self.a);
        let partes: Vec<String> = ["x", "y", "z"]
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{}({})", corto(n[i], 3), menos(v, a[i])))
            .collect();
        format!("{} = 0", partes.join(" + ")).replace("+ −", "− ")
    }

    /// Forma normal de Hesse:  x cos α + y cos β + z cos γ − p = 0,  p ≥ 0.
    /// Regresa (cosenos directores, p).
    pub fn hesse(&self) -> (P3, f64) {
        let n = self.n();
        let largo = norma3(n);
        // Se divide entre ±|n| con el signo contrario al de D, para que p ≥ 0
        let signo = if self.d() > 0.0 { -1.0 } else { 1.0 };
        let cosenos = escala3(signo / largo, n);
        let p = -signo * self.d() / largo;
        (cosenos, p)
    }

    pub fn cabecera(&self) -> (String, String) {
        (
            "Parcial 1 · Problema 3 · El plano por tres puntos".into(),
            format!(
                "A = {}    B = {}    C = {}",
                vec_corto(&self.a),
                vec_corto(&self.b),
                vec_corto(&self.c)
            ),
        )
    }

    pub fn pizarra(&self, est: &Estado) -> Vec<Renglon> {
        let (ab, ac, nc) = (self.ab(), self.ac(), self.n_cruz());
        let ent = |x: f64| corto(x, 3);
        let filas = vec![
            vec!["i".into(), "j".into(), "k".into()],
            ab.iter().map(|x| ent(*x)).collect(),
            ac.iter().map(|x| ent(*x)).collect(),
        ];
        let largo = norma3(self.n());
        let raiz = exacto(largo).unwrap_or_else(|| num(largo, 3));
        let (cos, p) = self.hesse();
        // Con 3 decimales (los cosenos directores no son "bonitos")
        let hesse = format!(
            "{} = 0",
            lineal(&[
                (round3(cos[0]), "x"),
                (round3(cos[1]), "y"),
                (round3(cos[2]), "z"),
                (round3(-p), ""),
            ])
        );
        vec![
            Renglon::nuevo(17, est.tramo(1, 0.0, 0.25)).texto(
                0,
                format!(
                    "AB = B − A = {}      AC = C − A = {}",
                    vec_corto(&ab),
                    vec_corto(&ac)
                ),
                TEXT,
            ),
            Renglon::nuevo(17, est.tramo(1, 0.4, 0.8))
                .texto(0, "n = AB × AC =", TEXT)
                .matriz(118, filas, Barras::Det, ORO)
                .texto(262, format!("= {}", vec_corto(&nc)), ORO),
            Renglon::nuevo(17, est.tramo(2, 0.0, 0.25))
                .texto(0, "Punto-normal:", DIM)
                .texto(118, self.punto_normal(), TEXT),
            Renglon::nuevo(21, est.tramo(2, 0.25, 0.5))
                .texto(0, "General:", DIM)
                .fuerte(118, self.general(), ORO),
            Renglon::nuevo(16, est.tramo(2, 0.55, 0.8))
                .texto(0, "Normal:", DIM)
                .texto(
                    118,
                    format!(
                        "({}) / ({}{}) = 0",
                        self.general().trim_end_matches(" = 0"),
                        if self.d() > 0.0 { "−" } else { "" },
                        raiz
                    ),
                    CIAN,
                ),
            Renglon::nuevo(16, est.tramo(2, 0.7, 1.0)).texto(118, hesse, CIAN),
        ]
    }

    pub fn info(&self, est: &Estado) -> Vec<Linea> {
        match est.fase {
            0 => vec![
                titulo("1 · Tres puntos no alineados", est),
                normal("Por tres puntos que no están en una recta pasa un solo plano."),
                nota("El triángulo ABC vive dentro de ese plano."),
            ],
            1 => {
                let nc = self.n_cruz();
                vec![
                    titulo("2 · La normal: n = AB × AC", est),
                    normal(
                        "AB y AC están en el plano; su producto cruz es perpendicular a los dos.",
                    ),
                    normal(format!(
                        "n · AB = {}      n · AC = {}",
                        corto(punto3(nc, self.ab()), 3),
                        corto(punto3(nc, self.ac()), 3)
                    )),
                    nota("La flecha dorada es n/|n| alargada 4 veces (n mide √1298 ≈ 36)."),
                ]
            }
            _ => {
                let x = punto_del_plano(self, est.avance);
                let ax = resta3(x, self.a);
                vec![
                    titulo("3 · El plano: n · (X − A) = 0", est),
                    normal(format!(
                        "X = {}     n · AX = {}",
                        vec3_num(&x),
                        num(punto3(self.n(), ax), 3)
                    )),
                    normal("X está en el plano  si y solo si  AX es perpendicular a n."),
                    nota(format!(
                        "Forma normal: p = {} es la distancia del origen al plano.",
                        num(self.hesse().1, 3)
                    )),
                ]
            }
        }
    }
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn vec3_num(p: &P3) -> String {
    format!("({}, {}, {})", num(p[0], 2), num(p[1], 2), num(p[2], 2))
}

/// Base ortonormal (e1, e2) del plano: e1 a lo largo de AB
pub fn base_del_plano(p: &Plano) -> (P3, P3) {
    let ab = p.ab();
    let e1 = escala3(1.0 / norma3(ab), ab);
    let e2 = {
        let c = cruz(p.n(), e1);
        escala3(1.0 / norma3(c), c)
    };
    (e1, e2)
}

/// Un punto X que da vueltas dentro del plano alrededor del centroide del
/// triángulo (fase 3).  `s` ∈ [0, 1] es una vuelta completa.
pub fn punto_del_plano(p: &Plano, s: f64) -> P3 {
    let g = escala3(1.0 / 3.0, suma3(suma3(p.a, p.b), p.c));
    let (e1, e2) = base_del_plano(p);
    let ang = std::f64::consts::TAU * s;
    suma3(
        g,
        suma3(escala3(2.6 * ang.cos(), e1), escala3(2.6 * ang.sin(), e2)),
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Resuelto a mano: 35x + 8y + 3z + 7 = 0
    #[test]
    fn ecuacion_general() {
        let p = Plano::examen();
        assert_eq!(p.n_cruz(), [-35.0, -8.0, -3.0]);
        assert_eq!(p.general(), "35x + 8y + 3z + 7 = 0");
        assert_eq!(p.punto_normal(), "35(x + 1) + 8(y − 2) + 3(z − 4) = 0");
    }

    /// Prueba independiente: los TRES puntos cumplen la ecuación (solo se
    /// usó A para sacar D) y el punto que da vueltas también.
    #[test]
    fn los_puntos_estan_en_el_plano() {
        let p = Plano::examen();
        for q in [p.a, p.b, p.c] {
            assert!((punto3(p.n(), q) + p.d()).abs() < 1e-9);
        }
        for i in 0..20 {
            let x = punto_del_plano(&p, i as f64 / 20.0);
            assert!((punto3(p.n(), x) + p.d()).abs() < 1e-9);
        }
    }

    /// Hesse: cosenos directores unitarios y p = distancia del origen
    #[test]
    fn forma_normal() {
        let p = Plano::examen();
        let (cos, dist) = p.hesse();
        assert!((norma3(cos) - 1.0).abs() < 1e-12);
        assert!(dist > 0.0);
        assert!((dist - 7.0 / 1298f64.sqrt()).abs() < 1e-12);
    }

    /// El corte del plano con la caja es un polígono y está en el plano
    #[test]
    fn corte_con_la_caja() {
        let p = Plano::examen();
        let poli = crate::algebra::plano_en_caja(p.n(), p.d(), p.caja());
        assert!(poli.len() >= 3);
        for q in poli {
            assert!((punto3(p.n(), q) + p.d()).abs() < 1e-9);
        }
    }
}
