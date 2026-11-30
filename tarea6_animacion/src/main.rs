//! # Tarea 6 — Eliminar el término mixto xy (rotación y traslación de ejes)
//!
//! Para cada ecuación  A x² + B xy + C y² + D x + E y + F = 0  de la tarea se genera:
//!   * `salida/ecuacionN.gif`: la animación en 4 fases
//!       1. los ejes giran θ y el término B'x'y' se apaga,
//!       2. el origen viaja al centro (o vértice),
//!       3. aparecen centro, vértices, focos, asíntotas o directriz,
//!       4. un punto P recorre la curva comprobando su definición.
//!   * `salida/ecuacionN_F.png`: el último cuadro de cada fase F (para la tarea).
//!
//! ## Uso (desde la carpeta `tarea6_animacion`, no desde `src`)
//!   cargo run --release           → las 6 ecuaciones
//!   cargo run --release -- 2 6    → solo las ecuaciones 2 y 6

mod conica;
mod dibujo;
mod escena;
mod estilo;
mod formato;
mod guion;
mod notables;
mod problemas;
mod texto;

use dibujo::{dibujar_cuadro, Res};
use escena::Escena;
use estilo::{ALTO, ANCHO};
use plotters::prelude::*;
use std::io::Write;

const CARPETA: &str = "salida";

fn generar(esc: &Escena) -> Res {
    let archivo = format!("{CARPETA}/ecuacion{}.gif", esc.num);
    let gif = BitMapBackend::gif(&archivo, (ANCHO, ALTO), guion::DELAY_MS)?.into_drawing_area();
    let cuadros = guion::plan(&esc.k);

    for (i, est) in cuadros.iter().enumerate() {
        dibujar_cuadro(&gif, esc, est)?;
        gif.present()?;

        // El último cuadro de cada fase también se guarda como PNG
        let fin_de_fase = cuadros.get(i + 1).is_none_or(|sig| sig.fase != est.fase);
        if fin_de_fase {
            let png = format!("{CARPETA}/ecuacion{}_{}.png", esc.num, est.fase.numero());
            let area = BitMapBackend::new(&png, (ANCHO, ALTO)).into_drawing_area();
            dibujar_cuadro(&area, esc, est)?;
            area.present()?;
            println!("\n   🖼️  {png}");
        }
        print!(
            "\r   Ecuación {}: cuadro {}/{}",
            esc.num,
            i + 1,
            cuadros.len()
        );
        std::io::stdout().flush()?;
    }
    println!("\n✅ {archivo}");
    Ok(())
}

fn main() -> Res {
    std::fs::create_dir_all(CARPETA)?;
    let elegidas: Vec<u32> = std::env::args()
        .skip(1)
        .map(|a| {
            a.parse()
                .map_err(|_| format!("'{a}' no es un número de ecuación (1 a 6)"))
        })
        .collect::<Result<_, _>>()?;

    for ec in problemas::ecuaciones() {
        if elegidas.is_empty() || elegidas.contains(&ec.num) {
            let esc = Escena::nueva(&ec);
            println!(
                "🎬 Ecuación {}: {}  (θ = {:.2}°)",
                ec.num,
                esc.k.forma.nombre(),
                esc.k.theta.to_degrees()
            );
            generar(&esc)?;
        }
    }
    println!("\n🎉 Listo. Abre la carpeta '{CARPETA}' para ver los resultados.");
    Ok(())
}
