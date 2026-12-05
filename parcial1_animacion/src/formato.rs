//! Números y ecuaciones como texto bonito: signo "−" de verdad, "x²", sin
//! "+ −", fracciones reducidas y raíces exactas como "3√3/2".
//!
//! Regla del repositorio: los números en pantalla se CALCULAN, nunca se
//! escriben a mano.  Aquí solo se decide cómo se ven.

use crate::conica::{Coeficientes, P2};

/// Número con `dec` decimales, signo menos tipográfico y sin "−0.00".
pub fn num(v: f64, dec: usize) -> String {
    let s = format!("{:.*}", dec, v);
    // "-0.00" se vería raro: si al redondear queda cero, es cero
    let s = if s
        .trim_start_matches('-')
        .chars()
        .all(|c| c == '0' || c == '.')
    {
        s.trim_start_matches('-').to_string()
    } else {
        s
    };
    s.replace('-', "−")
}

/// Número "corto": entero si lo es, si no con los decimales justos (máx. `dec`).
/// 8.75 → "8.75",  17.5 → "17.5",  3 → "3"
pub fn corto(v: f64, dec: usize) -> String {
    let s = num(v, dec);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

pub fn punto((x, y): P2) -> String {
    format!("({}, {})", num(x, 2), num(y, 2))
}

/// Vector o punto con coordenadas enteras: "(−5, 1)"
pub fn vec_corto(v: &[f64]) -> String {
    let partes: Vec<String> = v.iter().map(|x| corto(*x, 3)).collect();
    format!("({})", partes.join(", "))
}

pub fn grados(rad: f64) -> String {
    format!("{}°", corto(rad.to_degrees(), 2))
}

/// Máximo común divisor (para reducir fracciones)
pub fn mcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

/// Fracción reducida con signo tipográfico: (−80, 82) → "−40/41", (6, 3) → "2"
pub fn fraccion(n: i64, d: i64) -> String {
    assert!(d != 0, "fracción con denominador cero");
    let g = mcd(n, d);
    let (n, d) = (n / g * d.signum(), d.abs() / g);
    let s = if d == 1 {
        n.to_string()
    } else {
        format!("{n}/{d}")
    };
    s.replace('-', "−")
}

/// ¿Es `v` (casi) entero?
pub fn entero(v: f64) -> Option<i64> {
    let r = v.round();
    ((v - r).abs() < 1e-9 * (1.0 + v.abs())).then_some(r as i64)
}

/// Escribe `v` de forma EXACTA si su cuadrado es una fracción sencilla:
///     1.5 → "3/2",   2.598… → "3√3/2",   1.802… → "√13/2",   −6 → "−6"
/// Se busca v² = N / d² con N entero y se saca de N el mayor cuadrado:
/// N = m²·r  ⟹  v = m√r / d.   Si no se encuentra, regresa None.
pub fn exacto(v: f64) -> Option<String> {
    if v.abs() < 1e-12 {
        return Some("0".into());
    }
    let signo = if v < 0.0 { "−" } else { "" };
    for d in 1..=30_i64 {
        let Some(n) = entero(v * v * (d * d) as f64) else {
            continue;
        };
        // Se sacan de N todos los cuadrados: N = mm²·r con r libre de cuadrados
        let (mut r, mut mm) = (n, 1);
        let mut k = 2;
        while k * k <= r {
            while r % (k * k) == 0 {
                r /= k * k;
                mm *= k;
            }
            k += 1;
        }
        let g = mcd(mm, d);
        let (mm, d) = (mm / g, d / g);
        let raiz = if r == 1 {
            mm.to_string()
        } else if mm == 1 {
            format!("√{r}")
        } else {
            format!("{mm}√{r}")
        };
        let s = if d == 1 { raiz } else { format!("{raiz}/{d}") };
        return Some(format!("{signo}{s}"));
    }
    None
}

/// `exacto` si se puede y si no, decimal con 3 cifras
pub fn exacto_o_num(v: f64) -> String {
    exacto(v).unwrap_or_else(|| num(v, 3))
}

/// Escribe `v` como  a + b√3  con a, b enteros si se puede (p. ej. "2 − 3√3")
pub fn con_raiz3(v: f64) -> Option<String> {
    let r3 = 3f64.sqrt();
    for b in -40_i64..=40 {
        if let Some(a) = entero(v - b as f64 * r3) {
            let parte_b = |b: i64| match b.abs() {
                1 => "√3".to_string(),
                n => format!("{n}√3"),
            };
            let s = match (a, b) {
                (a, 0) => a.to_string(),
                (0, b) => format!("{}{}", if b < 0 { "−" } else { "" }, parte_b(b)),
                // Si la constante es negativa y la raíz positiva, primero la
                // raíz: "2√3 − 3" se lee mejor que "−3 + 2√3"
                (a, b) if a < 0 && b > 0 => format!("{} − {}", parte_b(b), -a),
                (a, b) => format!("{} {} {}", a, if b < 0 { "−" } else { "+" }, parte_b(b)),
            };
            return Some(s.replace('-', "−"));
        }
    }
    None
}

/// Cómo escribir los coeficientes de una ecuación.
#[derive(Clone, Copy)]
pub enum Estilo {
    /// Enteros (o raíces exactas), sin términos nulos y sin el "1" de "1x²"
    Exacto,
    /// Siempre con 2 decimales y con TODOS los términos, aunque valgan 0
    /// (para ver cómo nace el término xy durante el giro)
    Vivo,
}

/// Magnitud de un coeficiente en estilo exacto: "4", "26√3", "8.75"
fn magnitud_exacta(c: f64) -> String {
    let c = c.abs();
    if let Some(n) = entero(c) {
        return n.to_string();
    }
    con_raiz3(c)
        .filter(|s| !s.contains(' '))
        .unwrap_or_else(|| corto(c, 2))
}

/// "2x² + 4xy + 5y² + 4x + 16y + 2 = 0"
/// `v` son los nombres de las variables, p. ej. ("x'", "y'") o ("X", "Y").
pub fn ecuacion(k: &Coeficientes, v: (&str, &str), estilo: Estilo) -> String {
    let (x, y) = v;
    let terminos = [
        (k.a, format!("{x}²")),
        (k.b, format!("{x}{y}")),
        (k.c, format!("{y}²")),
        (k.d, x.to_string()),
        (k.e, y.to_string()),
        (k.f, String::new()),
    ];
    let mut s = String::new();
    for (c, var) in terminos {
        let es_cero = c.abs() < 1e-12;
        if es_cero && matches!(estilo, Estilo::Exacto) {
            continue;
        }
        let magnitud = match estilo {
            Estilo::Exacto if (c.abs() - 1.0).abs() < 1e-12 && !var.is_empty() => String::new(),
            Estilo::Exacto => magnitud_exacta(c),
            Estilo::Vivo => num(c.abs(), 2),
        };
        // Entre "26√3" y "xy" va un espacio para que se lea bien
        let magnitud = if magnitud.contains('√') && !var.is_empty() {
            magnitud + " "
        } else {
            magnitud
        };
        let negativo = c < 0.0 && !num(c.abs(), 2).chars().all(|d| d == '0' || d == '.');
        let signo = match (s.is_empty(), negativo) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        };
        s += &format!("{signo}{magnitud}{var}");
    }
    s + " = 0"
}

/// Combinación lineal  "2x + y − 5"  de los términos (coeficiente, variable).
/// Con variable vacía es el término independiente.  Coeficientes enteros.
pub fn lineal(terminos: &[(f64, &str)]) -> String {
    let mut s = String::new();
    for &(c, var) in terminos {
        if c.abs() < 1e-12 {
            continue;
        }
        let mag = if (c.abs() - 1.0).abs() < 1e-12 && !var.is_empty() {
            String::new()
        } else {
            corto(c.abs(), 3)
        };
        let signo = match (s.is_empty(), c < 0.0) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        };
        s += &format!("{signo}{mag}{var}");
    }
    if s.is_empty() {
        "0".into()
    } else {
        s
    }
}

/// "x − 3", "y + 1", "x": la variable menos un valor, sin "− (−…)"
pub fn menos(var: &str, h: f64) -> String {
    if h.abs() < 1e-12 {
        var.to_string()
    } else if h < 0.0 {
        format!("{var} + {}", corto(-h, 3))
    } else {
        format!("{var} − {}", corto(h, 3))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_menos_cero() {
        assert_eq!(num(-0.001, 2), "0.00");
        assert_eq!(num(-1.5, 2), "−1.50");
        assert_eq!(corto(17.5, 3), "17.5");
        assert_eq!(corto(-44.0, 3), "−44");
    }

    #[test]
    fn fracciones_y_raices() {
        assert_eq!(fraccion(-80, 82), "−40/41");
        assert_eq!(fraccion(18, 82), "9/41");
        assert_eq!(fraccion(35, 4), "35/4");
        assert_eq!(fraccion(6, -3), "−2");
        assert_eq!(exacto(1.5).unwrap(), "3/2");
        assert_eq!(exacto(1.5 * 3f64.sqrt()).unwrap(), "3√3/2");
        assert_eq!(exacto(13f64.sqrt() / 2.0).unwrap(), "√13/2");
        assert_eq!(exacto(-39f64.sqrt() / 2.0).unwrap(), "−√39/2");
        assert_eq!(exacto(1298f64.sqrt()).unwrap(), "√1298");
        assert_eq!(exacto(8.0 / 15f64.sqrt()).unwrap(), "8√15/15");
        assert_eq!(con_raiz3(2.0 - 3.0 * 3f64.sqrt()).unwrap(), "2 − 3√3");
        assert_eq!(con_raiz3(-26.0 * 3f64.sqrt()).unwrap(), "−26√3");
    }

    #[test]
    fn ecuaciones() {
        let k = Coeficientes {
            a: 23.0,
            b: -26.0 * 3f64.sqrt(),
            c: -3.0,
            d: 0.0,
            e: 0.0,
            f: 144.0,
        };
        assert_eq!(
            ecuacion(&k, ("x", "y"), Estilo::Exacto),
            "23x² − 26√3 xy − 3y² + 144 = 0"
        );
        assert_eq!(lineal(&[(2.0, "x"), (1.0, "y"), (-5.0, "")]), "2x + y − 5");
        assert_eq!(menos("y", -1.0), "y + 1");
    }
}
