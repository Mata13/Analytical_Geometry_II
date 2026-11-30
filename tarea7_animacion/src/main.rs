//! # Tarea 7 — Superficies de revolución
//!
//! Para cada curva que gira alrededor de un eje se genera:
//!   * `salida/problemaN.gif`: la animación en 3 fases
//!       1. la curva en el plano xy y su distancia r al eje,
//!       2. la curva gira y la superficie va naciendo; un punto P dibuja su
//!          círculo (por eso  y² → y² + z²  o  x² → x² + z²),
//!       3. un plano perpendicular al eje la recorre: siempre círculos.
//!   * `salida/problemaN_F.png`: el último cuadro de cada fase F.
//!
//! ## Uso (desde la carpeta `tarea7_animacion`, no desde `src`)
//!   cargo run --release           → las 6 superficies
//!   cargo run --release -- 1      → 1a y 1b
//!   cargo run --release -- 2b 3   → solo 2b y 3

mod dibujo;
mod escena;
mod estilo;
mod formato;
mod guion;
mod revolucion;
mod superficies;
mod texto;

use dibujo::{dibujar_cuadro, Res};
use escena::Escena;
use estilo::{ALTO, ANCHO};
use plotters::prelude::*;
use std::io::Write;

const CARPETA: &str = "salida";

fn generar(esc: &Escena) -> Res {
    let id = esc.sup.id;
    let archivo = format!("{CARPETA}/problema{id}.gif");
    let gif = BitMapBackend::gif(&archivo, (ANCHO, ALTO), guion::DELAY_MS)?.into_drawing_area();
    let cuadros = guion::plan();

    for (i, est) in cuadros.iter().enumerate() {
        dibujar_cuadro(&gif, esc, est)?;
        gif.present()?;

        // El último cuadro de cada fase también se guarda como PNG
        let fin_de_fase = cuadros.get(i + 1).is_none_or(|sig| sig.fase != est.fase);
        if fin_de_fase {
            let png = format!("{CARPETA}/problema{id}_{}.png", est.fase.numero());
            let area = BitMapBackend::new(&png, (ANCHO, ALTO)).into_drawing_area();
            dibujar_cuadro(&area, esc, est)?;
            area.present()?;
            println!("\n   🖼️  {png}");
        }
        print!("\r   Problema {id}: cuadro {}/{}", i + 1, cuadros.len());
        std::io::stdout().flush()?;
    }
    println!("\n✅ {archivo}");
    Ok(())
}

fn main() -> Res {
    std::fs::create_dir_all(CARPETA)?;
    // "1" elige 1a y 1b; "2b" elige solo 2b
    let elegidos: Vec<String> = std::env::args().skip(1).collect();
    let todas = superficies::superficies();
    for a in &elegidos {
        if !todas.iter().any(|s| s.id.starts_with(a.as_str())) {
            return Err(
                format!("'{a}' no es un problema (usa 1a, 1b, 2a, 2b, 3, 4, 1 o 2)").into(),
            );
        }
    }

    for sup in &todas {
        if elegidos.is_empty() || elegidos.iter().any(|a| sup.id.starts_with(a.as_str())) {
            println!("🎬 Problema {}: {}", sup.id, sup.nombre);
            generar(&Escena::nueva(sup))?;
        }
    }
    println!("\n🎉 Listo. Abre la carpeta '{CARPETA}' para ver los resultados.");
    Ok(())
}
