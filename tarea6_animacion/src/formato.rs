//! Números y ecuaciones como texto bonito: signo "−" de verdad, "x²", sin "+ −".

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

pub fn punto((x, y): P2) -> String {
    format!("({}, {})", num(x, 2), num(y, 2))
}

pub fn grados(rad: f64) -> String {
    format!("{}°", num(rad.to_degrees(), 2))
}

/// Cómo escribir los coeficientes de una ecuación.
#[derive(Clone, Copy)]
pub enum Estilo {
    /// Enteros, sin términos nulos y sin el "1" de "1x²" (ecuación original)
    Exacto,
    /// Siempre con 2 decimales y con TODOS los términos, aunque valgan 0
    /// (para ver cómo B' se va apagando durante el giro)
    Vivo,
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
            Estilo::Exacto => num(c.abs(), if c.fract() == 0.0 { 0 } else { 2 }),
            Estilo::Vivo => num(c.abs(), 2),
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ecuacion_original() {
        let k = Coeficientes {
            a: 1.0,
            b: 2.0,
            c: 1.0,
            d: -4.0,
            e: 1.0,
            f: -2.0,
        };
        assert_eq!(
            ecuacion(&k, ("x", "y"), Estilo::Exacto),
            "x² + 2xy + y² − 4x + y − 2 = 0"
        );
    }

    #[test]
    fn sin_menos_cero() {
        assert_eq!(num(-0.001, 2), "0.00");
        assert_eq!(num(-1.5, 2), "−1.50");
    }
}
