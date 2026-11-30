//! Números como texto bonito: signo "−" de verdad y sin "−0.00".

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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_menos_cero() {
        assert_eq!(num(-0.001, 2), "0.00");
        assert_eq!(num(-1.5, 2), "−1.50");
    }
}
