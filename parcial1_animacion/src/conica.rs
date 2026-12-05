//! # Matemática de la cónica general
//!
//! (Copiado de `tarea6_animacion/src/conica.rs`, sin cambios en la
//! matemática.  Aquí lo usan el Problema 5 —traslación— y el Problema 6
//! —leer la hipérbola girada—.  Sus pruebas de la Tarea 6 se quedan: siguen
//! siendo buenas pruebas del motor.)
//!
//!     A x² + B xy + C y² + D x + E y + F = 0
//!
//! Aquí no se dibuja nada: solo se calcula.
//!   1. **Girar** los ejes un ángulo θ para borrar el término mixto `Bxy`.
//!   2. **Trasladar** el origen al centro (o al vértice, si es parábola).
//!   3. Leer la **forma canónica** y sus **puntos notables**
//!      (centro, vértices, focos, asíntotas, directriz).
//!
//! Todo se verifica contra la ecuación original: si un punto que calculamos
//! no cumple `A x² + ... + F = 0`, el programa se detiene con un mensaje
//! (preferimos un error ruidoso a un dibujo bonito pero falso).

use std::f64::consts::FRAC_PI_2;

/// Punto (o vector) del plano: (x, y)
pub type P2 = (f64, f64);

/// Un coeficiente con valor absoluto menor que esto se considera cero.
const CERO: f64 = 1e-9;

/// Los seis coeficientes de  A x² + B xy + C y² + D x + E y + F = 0.
/// Sirven en cualquier sistema de ejes: (x, y), (x', y') o (X, Y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coeficientes {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Coeficientes {
    /// Valor del lado izquierdo de la ecuación en el punto (x, y).
    pub fn evaluar(&self, (x, y): P2) -> f64 {
        self.a * x * x + self.b * x * y + self.c * y * y + self.d * x + self.e * y + self.f
    }

    /// Discriminante  B² − 4AC.  No cambia al girar (es un **invariante**):
    ///   < 0 elipse,  = 0 parábola,  > 0 hipérbola.
    pub fn discriminante(&self) -> f64 {
        self.b * self.b - 4.0 * self.a * self.c
    }

    /// Traza  A + C.  También es invariante bajo rotaciones.
    pub fn traza(&self) -> f64 {
        self.a + self.c
    }

    /// Coeficientes en los ejes (x', y') girados un ángulo φ (radianes).
    ///
    /// Se sustituye
    ///     x = x' cos φ − y' sen φ
    ///     y = x' sen φ + y' cos φ
    /// en la ecuación y se agrupan términos:
    ///     A' = A cos²φ + B cos φ sen φ + C sen²φ
    ///     B' = B (cos²φ − sen²φ) + 2 (C − A) sen φ cos φ
    ///     C' = A sen²φ − B cos φ sen φ + C cos²φ
    ///     D' = D cos φ + E sen φ
    ///     E' = −D sen φ + E cos φ
    ///     F' = F
    pub fn girar(&self, phi: f64) -> Coeficientes {
        let (s, c) = phi.sin_cos();
        Coeficientes {
            a: self.a * c * c + self.b * c * s + self.c * s * s,
            b: self.b * (c * c - s * s) + 2.0 * (self.c - self.a) * s * c,
            c: self.a * s * s - self.b * c * s + self.c * c * c,
            d: self.d * c + self.e * s,
            e: -self.d * s + self.e * c,
            f: self.f,
        }
    }

    /// Ángulo θ que borra el término mixto.  Poniendo B' = 0 en `girar`:
    ///     cot 2θ = (A − C) / B
    /// Convención del curso: 0 < 2θ < 180°, es decir 0 < θ < 90°.
    /// Si B = 0 ya no hay término mixto y θ = 0.
    pub fn angulo_giro(&self) -> f64 {
        if self.b.abs() < CERO {
            0.0
        } else {
            // arccot(t) en (0, π) se escribe  π/2 − arctan(t)
            0.5 * (FRAC_PI_2 - ((self.a - self.c) / self.b).atan())
        }
    }
}

/// Qué cónica es, ya en su forma canónica.
///
/// Las medidas están en el **marco focal** (U, V): el origen en el centro
/// (o vértice), U a lo largo del eje focal y V perpendicular a él.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Forma {
    /// U² + V² = r²
    Circulo { r: f64 },
    /// U²/a² + V²/b² = 1  con  a > b  (a = semieje mayor)
    Elipse { a: f64, b: f64 },
    /// U²/a² − V²/b² = 1
    Hiperbola { a: f64, b: f64 },
    /// V² = 4pU.  El foco está en U = p (p puede ser negativo: abre hacia −U)
    Parabola { p: f64 },
}

impl Forma {
    pub fn nombre(&self) -> &'static str {
        match self {
            Forma::Circulo { .. } => "Circunferencia",
            Forma::Elipse { .. } => "Elipse",
            Forma::Hiperbola { .. } => "Hipérbola",
            Forma::Parabola { .. } => "Parábola",
        }
    }

    /// Excentricidad e = c/a  (0 círculo, < 1 elipse, 1 parábola, > 1 hipérbola)
    pub fn excentricidad(&self) -> f64 {
        match *self {
            Forma::Circulo { .. } => 0.0,
            Forma::Elipse { a, b } => (a * a - b * b).sqrt() / a,
            Forma::Hiperbola { a, b } => (a * a + b * b).sqrt() / a,
            Forma::Parabola { .. } => 1.0,
        }
    }
}

/// Nombre del eje girado sobre el que cae el eje focal (para los textos).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EjeGirado {
    X,
    Y,
}

/// Una recta: un punto y una dirección unitaria.
#[derive(Debug, Clone, Copy)]
pub struct Recta {
    pub punto: P2,
    pub dir: P2,
}

/// Puntos y rectas notables, todos en coordenadas ORIGINALES (x, y).
/// El centro (o vértice) no va aquí: es `Canonica::origen`.
#[derive(Debug, Clone, Default)]
pub struct Elementos {
    pub vertices: Vec<P2>,
    /// Extremos del eje menor (elipse)
    pub covertices: Vec<P2>,
    pub focos: Vec<P2>,
    pub asintotas: Vec<Recta>,
    pub directriz: Option<Recta>,
    pub eje_focal: Option<Recta>,
}

/// La definición métrica de la cónica medida en un punto P de la curva.
#[derive(Debug, Clone, Copy)]
pub enum Definicion {
    /// |PC| = r
    Radio { pc: f64 },
    /// |PF₁| + |PF₂| = 2a
    SumaFocal { pf1: f64, pf2: f64 },
    /// | |PF₁| − |PF₂| | = 2a
    DiferenciaFocal { pf1: f64, pf2: f64 },
    /// |PF| = |PD|, con D el pie de la perpendicular a la directriz
    FocoDirectriz { pf: f64, pd: f64, pie: P2 },
}

/// Resultado completo: rotación + traslación + forma canónica.
/// (Copiado de la Tarea 6: el parcial no lee todos los campos, pero se
/// dejan para que el motor sea el mismo.)
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Canonica {
    pub original: Coeficientes,
    /// Ángulo de giro θ (radianes)
    pub theta: f64,
    /// Coeficientes en (x', y'): ya con B' = 0
    pub girada: Coeficientes,
    /// Coeficientes en (X, Y) después de trasladar: sin términos lineales
    /// (central) o con uno solo (parábola)
    pub trasladada: Coeficientes,
    /// Nuevo origen O' (centro o vértice) en coordenadas (x', y')
    pub origen_girado: P2,
    /// El mismo O' en coordenadas originales (x, y)
    pub origen: P2,
    /// Dirección unitaria del eje focal en (x, y)
    pub u: P2,
    /// Dirección unitaria perpendicular (u girado 90°) en (x, y)
    pub w: P2,
    pub eje_focal: EjeGirado,
    pub forma: Forma,
}

/// Gira el vector (x, y) un ángulo φ.  También pasa de (x', y') a (x, y).
pub fn rotar((x, y): P2, phi: f64) -> P2 {
    let (s, c) = phi.sin_cos();
    (x * c - y * s, x * s + y * c)
}

fn distancia(p: P2, q: P2) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

impl Canonica {
    /// Calcula todo a partir de la ecuación original.
    ///
    /// # Panics
    /// Si la cónica es degenerada (punto, rectas) o imaginaria (sin puntos
    /// reales).  Ninguna ecuación de la tarea lo es; si pasara, mejor saberlo.
    pub fn de(original: Coeficientes) -> Canonica {
        let theta = original.angulo_giro();
        let g = original.girar(theta);
        assert!(
            g.b.abs() < 1e-9 * (1.0 + original.b.abs()),
            "El giro no borró el término mixto: B' = {}",
            g.b
        );
        // Ejes girados en coordenadas originales
        let e1 = rotar((1.0, 0.0), theta); // dirección de x'
        let e2 = rotar((0.0, 1.0), theta); // dirección de y'
        let menos_e1 = (-e1.0, -e1.1);

        let (origen_girado, trasladada, eje_focal, forma) = if g.a.abs() > CERO && g.c.abs() > CERO
        {
            Self::central(&g)
        } else {
            Self::parabola(&g)
        };

        // (u, w) es un marco derecho: w = u girado 90°
        let (u, w) = match eje_focal {
            EjeGirado::X => (e1, e2),
            EjeGirado::Y => (e2, menos_e1),
        };
        let canonica = Canonica {
            original,
            theta,
            girada: g,
            trasladada,
            origen_girado,
            origen: rotar(origen_girado, theta),
            u,
            w,
            eje_focal,
            forma,
        };
        canonica.verificar();
        canonica
    }

    /// Caso central (elipse, círculo, hipérbola): A' ≠ 0 y C' ≠ 0.
    /// Completando cuadrados:
    ///     A'(x' − h')² + C'(y' − k')² + F'' = 0
    ///     h' = −D'/(2A'),   k' = −E'/(2C'),   F'' = F − D'²/(4A') − E'²/(4C')
    fn central(g: &Coeficientes) -> (P2, Coeficientes, EjeGirado, Forma) {
        let h = -g.d / (2.0 * g.a);
        let k = -g.e / (2.0 * g.c);
        let f2 = g.f - g.d * g.d / (4.0 * g.a) - g.e * g.e / (4.0 * g.c);
        assert!(
            f2.abs() > CERO,
            "Cónica degenerada: F'' = 0 (un punto o dos rectas)"
        );
        let trasladada = Coeficientes {
            a: g.a,
            b: 0.0,
            c: g.c,
            d: 0.0,
            e: 0.0,
            f: f2,
        };
        // X²/px + Y²/py = 1
        let (px, py) = (-f2 / g.a, -f2 / g.c);
        let (eje, forma) = if px > 0.0 && py > 0.0 {
            if (px - py).abs() < 1e-9 * px {
                (EjeGirado::X, Forma::Circulo { r: px.sqrt() })
            } else if px > py {
                (
                    EjeGirado::X,
                    Forma::Elipse {
                        a: px.sqrt(),
                        b: py.sqrt(),
                    },
                )
            } else {
                (
                    EjeGirado::Y,
                    Forma::Elipse {
                        a: py.sqrt(),
                        b: px.sqrt(),
                    },
                )
            }
        } else if px > 0.0 && py < 0.0 {
            (
                EjeGirado::X,
                Forma::Hiperbola {
                    a: px.sqrt(),
                    b: (-py).sqrt(),
                },
            )
        } else if py > 0.0 && px < 0.0 {
            (
                EjeGirado::Y,
                Forma::Hiperbola {
                    a: py.sqrt(),
                    b: (-px).sqrt(),
                },
            )
        } else {
            panic!("Cónica imaginaria: X²/{px} + Y²/{py} = 1 no tiene puntos reales");
        };
        ((h, k), trasladada, eje, forma)
    }

    /// Caso parabólico: A' = 0 o C' = 0 (discriminante cero).
    fn parabola(g: &Coeficientes) -> (P2, Coeficientes, EjeGirado, Forma) {
        if g.c.abs() < CERO {
            // A'(x' − h')² + E'(y' − k') = 0   ⟹   X² = −(E'/A') Y
            assert!(g.e.abs() > CERO, "Cónica degenerada: rectas paralelas");
            let h = -g.d / (2.0 * g.a);
            let k = (g.d * g.d / (4.0 * g.a) - g.f) / g.e;
            let trasladada = Coeficientes {
                a: g.a,
                b: 0.0,
                c: 0.0,
                d: 0.0,
                e: g.e,
                f: 0.0,
            };
            // Eje focal = Y.  Con V = −X:  V² = 4pU,  4p = −E'/A'
            let p = -g.e / g.a / 4.0;
            ((h, k), trasladada, EjeGirado::Y, Forma::Parabola { p })
        } else {
            // C'(y' − k')² + D'(x' − h') = 0   ⟹   Y² = −(D'/C') X
            assert!(g.d.abs() > CERO, "Cónica degenerada: rectas paralelas");
            let k = -g.e / (2.0 * g.c);
            let h = (g.e * g.e / (4.0 * g.c) - g.f) / g.d;
            let trasladada = Coeficientes {
                a: 0.0,
                b: 0.0,
                c: g.c,
                d: g.d,
                e: 0.0,
                f: 0.0,
            };
            let p = -g.d / g.c / 4.0;
            ((h, k), trasladada, EjeGirado::X, Forma::Parabola { p })
        }
    }

    /// Del marco focal (U, V) a las coordenadas originales (x, y):
    ///     (x, y) = O' + U·u + V·w
    pub fn a_xy(&self, uu: f64, vv: f64) -> P2 {
        (
            self.origen.0 + uu * self.u.0 + vv * self.w.0,
            self.origen.1 + uu * self.u.1 + vv * self.w.1,
        )
    }

    /// Dirección (en x, y) del vector (U, V) del marco focal, normalizada.
    fn dir_xy(&self, uu: f64, vv: f64) -> P2 {
        let n = uu.hypot(vv);
        (
            (uu * self.u.0 + vv * self.w.0) / n,
            (uu * self.u.1 + vv * self.w.1) / n,
        )
    }

    pub fn elementos(&self) -> Elementos {
        let o = self.origen;
        let eje_focal = Some(Recta {
            punto: o,
            dir: self.u,
        });
        match self.forma {
            // El centro del círculo es O' mismo; no tiene focos ni vértices
            Forma::Circulo { .. } => Elementos::default(),
            Forma::Elipse { a, b } => {
                let c = (a * a - b * b).sqrt();
                Elementos {
                    vertices: vec![self.a_xy(-a, 0.0), self.a_xy(a, 0.0)],
                    covertices: vec![self.a_xy(0.0, -b), self.a_xy(0.0, b)],
                    focos: vec![self.a_xy(-c, 0.0), self.a_xy(c, 0.0)],
                    eje_focal,
                    ..Elementos::default()
                }
            }
            Forma::Hiperbola { a, b } => {
                let c = (a * a + b * b).sqrt();
                // Asíntotas: U/a = ±V/b
                let asintotas = [b, -b]
                    .iter()
                    .map(|&bb| Recta {
                        punto: o,
                        dir: self.dir_xy(a, bb),
                    })
                    .collect();
                Elementos {
                    vertices: vec![self.a_xy(-a, 0.0), self.a_xy(a, 0.0)],
                    focos: vec![self.a_xy(-c, 0.0), self.a_xy(c, 0.0)],
                    asintotas,
                    eje_focal,
                    ..Elementos::default()
                }
            }
            Forma::Parabola { p } => Elementos {
                vertices: vec![o],
                focos: vec![self.a_xy(p, 0.0)],
                // Directriz: la recta U = −p
                directriz: Some(Recta {
                    punto: self.a_xy(-p, 0.0),
                    dir: self.w,
                }),
                eje_focal,
                ..Elementos::default()
            },
        }
    }

    /// Ramas de la curva en (x, y), con n puntos cada una, que llegan al menos
    /// a una distancia `radio` del nuevo origen O' (las que no son cerradas).
    pub fn ramas(&self, radio: f64, n: usize) -> Vec<Vec<P2>> {
        let param =
            |t0: f64, t1: f64| (0..n).map(move |i| t0 + (t1 - t0) * i as f64 / (n - 1) as f64);
        let ramas: Vec<Vec<P2>> = match self.forma {
            Forma::Circulo { r } => vec![param(0.0, std::f64::consts::TAU)
                .map(|t| self.a_xy(r * t.cos(), r * t.sin()))
                .collect()],
            Forma::Elipse { a, b } => vec![param(0.0, std::f64::consts::TAU)
                .map(|t| self.a_xy(a * t.cos(), b * t.sin()))
                .collect()],
            Forma::Hiperbola { a, b } => {
                // |P − O'|² = a²cosh²t + b²senh²t = (a² + b²) cosh²t − b²
                // y crece con |t|: se despeja cosh t para que valga radio²
                let cosh = ((radio * radio + b * b) / (a * a + b * b)).sqrt();
                let tope = cosh.max(1.0).acosh();
                [1.0, -1.0]
                    .iter()
                    .map(|s| {
                        param(-tope, tope)
                            .map(|t| self.a_xy(s * a * t.cosh(), b * t.sinh()))
                            .collect()
                    })
                    .collect()
            }
            Forma::Parabola { p } => {
                // U = V²/q con q = 4|p|.  |P − O'|² = U² + V² = radio²
                // ⟹ V⁴/q² + V² − radio² = 0, una cuadrática en V²
                let q = 4.0 * p.abs();
                let v2 = 0.5 * q * q * ((1.0 + 4.0 * radio * radio / (q * q)).sqrt() - 1.0);
                let tope = v2.sqrt();
                vec![param(-tope, tope)
                    .map(|v| self.a_xy(v * v / (4.0 * p), v))
                    .collect()]
            }
        };
        for rama in &ramas {
            for &q in rama {
                self.comprobar_punto(q);
            }
        }
        ramas
    }

    /// Mide la definición de la cónica en el punto P (que debe estar en ella).
    pub fn definicion(&self, punto: P2) -> Definicion {
        let el = self.elementos();
        let def = match self.forma {
            Forma::Circulo { .. } => Definicion::Radio {
                pc: distancia(punto, self.origen),
            },
            Forma::Elipse { .. } => Definicion::SumaFocal {
                pf1: distancia(punto, el.focos[0]),
                pf2: distancia(punto, el.focos[1]),
            },
            Forma::Hiperbola { .. } => Definicion::DiferenciaFocal {
                pf1: distancia(punto, el.focos[0]),
                pf2: distancia(punto, el.focos[1]),
            },
            Forma::Parabola { .. } => {
                let dz = el.directriz.expect("una parábola siempre tiene directriz");
                // Proyección de P sobre la directriz
                let t = (punto.0 - dz.punto.0) * dz.dir.0 + (punto.1 - dz.punto.1) * dz.dir.1;
                let pie = (dz.punto.0 + t * dz.dir.0, dz.punto.1 + t * dz.dir.1);
                Definicion::FocoDirectriz {
                    pf: distancia(punto, el.focos[0]),
                    pd: distancia(punto, pie),
                    pie,
                }
            }
        };
        self.comprobar_definicion(def);
        def
    }

    /// La definición debe dar la constante correcta; si no, algo está mal.
    fn comprobar_definicion(&self, def: Definicion) {
        let (medido, esperado) = match (def, self.forma) {
            (Definicion::Radio { pc }, Forma::Circulo { r }) => (pc, r),
            (Definicion::SumaFocal { pf1, pf2 }, Forma::Elipse { a, .. }) => (pf1 + pf2, 2.0 * a),
            (Definicion::DiferenciaFocal { pf1, pf2 }, Forma::Hiperbola { a, .. }) => {
                ((pf1 - pf2).abs(), 2.0 * a)
            }
            (Definicion::FocoDirectriz { pf, pd, .. }, Forma::Parabola { .. }) => (pf, pd),
            _ => unreachable!("definición y forma siempre se construyen juntas"),
        };
        assert!(
            (medido - esperado).abs() < 1e-7 * (1.0 + esperado),
            "La definición no se cumple: medido {medido}, esperado {esperado}"
        );
    }

    /// Un punto de la curva debe cumplir la ecuación ORIGINAL.
    fn comprobar_punto(&self, q: P2) {
        let o = self.original;
        let escala = (o.a.abs() + o.b.abs() + o.c.abs()) * (1.0 + q.0 * q.0 + q.1 * q.1)
            + (o.d.abs() + o.e.abs()) * (1.0 + q.0.abs() + q.1.abs())
            + o.f.abs();
        let r = o.evaluar(q);
        assert!(
            r.abs() < 1e-9 * escala,
            "El punto ({}, {}) no está en la cónica: residuo {}",
            q.0,
            q.1,
            r
        );
    }

    /// Revisiones internas: los invariantes se conservan y O' está bien.
    fn verificar(&self) {
        let (o, g) = (self.original, self.girada);
        assert!((g.traza() - o.traza()).abs() < 1e-9 * (1.0 + o.traza().abs()));
        let disc = o.discriminante();
        assert!((g.discriminante() - disc).abs() < 1e-9 * (1.0 + disc.abs()));
        // Los vértices (y en su caso el centro) están en la curva
        for v in self.elementos().vertices {
            self.comprobar_punto(v);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }
    fn cerca_p(p: P2, q: P2) -> bool {
        cerca(p.0, q.0) && cerca(p.1, q.1)
    }
    fn coef(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Coeficientes {
        Coeficientes { a, b, c, d, e, f }
    }

    /// Ec. 1, resuelta a mano: tan θ = 2, 6x'² + y'² + ... ⟹ X²/2 + Y²/12 = 1,
    /// centro (1, −2).
    #[test]
    fn ecuacion_1_elipse() {
        let k = Canonica::de(coef(2.0, 4.0, 5.0, 4.0, 16.0, 2.0));
        assert!(cerca(k.theta.tan(), 2.0));
        assert!(cerca(k.girada.a, 6.0) && cerca(k.girada.c, 1.0));
        assert!(cerca_p(k.origen, (1.0, -2.0)));
        assert_eq!(k.eje_focal, EjeGirado::Y);
        match k.forma {
            Forma::Elipse { a, b } => assert!(cerca(a * a, 12.0) && cerca(b * b, 2.0)),
            f => panic!("se esperaba elipse, salió {f:?}"),
        }
    }

    /// Ec. 2: tan θ = 1/4, 9x'² − 8y'² ⟹ Y²/9 − X²/8 = 1, centro (−1, 2),
    /// focos (−2, 6) y (0, −2).
    #[test]
    fn ecuacion_2_hiperbola() {
        let k = Canonica::de(coef(8.0, 8.0, -7.0, 0.0, 36.0, 36.0));
        assert!(cerca(k.theta.tan(), 0.25));
        assert!(cerca(k.girada.a, 9.0) && cerca(k.girada.c, -8.0));
        assert!(cerca_p(k.origen, (-1.0, 2.0)));
        match k.forma {
            Forma::Hiperbola { a, b } => assert!(cerca(a, 3.0) && cerca(b * b, 8.0)),
            f => panic!("se esperaba hipérbola, salió {f:?}"),
        }
        let el = k.elementos();
        assert!(cerca_p(el.focos[0], (0.0, -2.0)));
        assert!(cerca_p(el.focos[1], (-2.0, 6.0)));
    }

    /// Ec. 3: sin término mixto; (x − 1)² + (y − 2)² = 25/4.
    #[test]
    fn ecuacion_3_circulo() {
        let k = Canonica::de(coef(4.0, 0.0, 4.0, -8.0, -16.0, -5.0));
        assert_eq!(k.theta, 0.0);
        assert!(cerca_p(k.origen, (1.0, 2.0)));
        assert_eq!(k.forma, Forma::Circulo { r: 2.5 });
    }

    /// Ec. 4: centro (−2, 1) (de ∂/∂x = ∂/∂y = 0), A' + C' = 5, A'C' = 5.
    #[test]
    fn ecuacion_4_elipse() {
        let k = Canonica::de(coef(3.0, 2.0, 2.0, 10.0, 0.0, 0.0));
        assert!(cerca_p(k.origen, (-2.0, 1.0)));
        assert!(cerca(k.girada.a + k.girada.c, 5.0));
        assert!(cerca(k.girada.a * k.girada.c, 5.0));
        assert!(cerca(k.trasladada.f, -10.0));
    }

    /// Ec. 5: A + C = 0 ⟹ hipérbola equilátera (a = b, e = √2),
    /// centro (−9/25, 13/25).
    #[test]
    fn ecuacion_5_hiperbola_equilatera() {
        let k = Canonica::de(coef(2.0, -3.0, -2.0, 3.0, 1.0, 0.0));
        assert!(cerca(k.theta.tan(), 3.0));
        assert!(cerca_p(k.origen, (-9.0 / 25.0, 13.0 / 25.0)));
        match k.forma {
            Forma::Hiperbola { a, b } => assert!(cerca(a, b) && cerca(a * a, 0.112)),
            f => panic!("se esperaba hipérbola, salió {f:?}"),
        }
        assert!(cerca(k.forma.excentricidad(), 2f64.sqrt()));
    }

    /// Ec. 6: θ = 45°, vértice (−11/80, 71/80), foco (7/40, 23/40).
    #[test]
    fn ecuacion_6_parabola() {
        let k = Canonica::de(coef(1.0, 2.0, 1.0, -4.0, 1.0, -2.0));
        assert!(cerca(k.theta, std::f64::consts::FRAC_PI_4));
        assert!(cerca_p(k.origen, (-11.0 / 80.0, 71.0 / 80.0)));
        assert!(cerca_p(k.elementos().focos[0], (7.0 / 40.0, 23.0 / 40.0)));
    }

    /// Todos los puntos generados cumplen la ecuación original y la definición
    /// (cónicas del examen: 5a, 5b, la hipérbola del 6 y su versión girada).
    #[test]
    fn puntos_en_la_curva_y_definicion() {
        let s3 = 3f64.sqrt();
        for coef in [
            coef(4.0, 0.0, 2.0, -16.0, 8.0, -11.0),
            coef(3.0, 0.0, -5.0, -12.0, 10.0, -1.0),
            coef(4.0, 0.0, -9.0, 0.0, 0.0, -36.0),
            coef(23.0, -26.0 * s3, -3.0, 0.0, 0.0, 144.0),
        ] {
            let k = Canonica::de(coef);
            for rama in k.ramas(8.0, 300) {
                for q in rama {
                    k.definicion(q); // comprueba por dentro
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "degenerada")]
    fn degenerada_falla_ruidosamente() {
        // x² − y² = 0: dos rectas
        Canonica::de(coef(1.0, 0.0, -1.0, 0.0, 0.0, 0.0));
    }
}
