//! # Primer Parcial — Geometría Analítica II, animado
//!
//! Para cada inciso del examen se genera:
//!   * `salida/problemaID.gif`: la animación, contada en fases que explican
//!     el porqué (no solo el resultado),
//!   * `salida/problemaID_F.png`: el último cuadro de cada fase F (para el
//!     examen y el README).
//!
//! | ID    | Problema                                                  |
//! |-------|-----------------------------------------------------------|
//! | 1i    | Área del paralelogramo con lados (−5, 1) y (4, 8)         |
//! | 1ii   | Volumen del paralelepípedo con aristas −2i, j, 3k         |
//! | 2a 2b | Ecuaciones vectorial, paramétrica y general de una recta  |
//! | 3     | Plano por tres puntos: ecuación normal y general          |
//! | 4a    | Matriz de rotación con R(5, 3) = (−3, 5)                  |
//! | 4b    | Matriz de reflexión con V(−4, 5) = (5, 4) y su recta      |
//! | 5a 5b | Traslación de ejes a la forma canónica                    |
//! | 6     | Rotar π/3 la hipérbola x²/9 − y²/4 = 1                    |
//!
//! ## Uso (desde la carpeta `parcial1_animacion`, no desde `src`)
//!   cargo run --release            → todos
//!   cargo run --release -- 3 6     → solo el 3 y el 6
//!   cargo run --release -- 2a      → solo el inciso 2a

mod algebra;
mod conica;
mod dibujo;
mod estilo;
mod formato;
mod guion;
mod notables;
mod problemas;
mod recorte;
mod texto;

use dibujo::{dibujar_cuadro, Res};
use estilo::{ALTO, ANCHO};
use plotters::prelude::*;
use problemas::Escena;
use std::io::Write;

const CARPETA: &str = "salida";

fn generar(id: &str, esc: &Escena) -> Res {
    let archivo = format!("{CARPETA}/problema{id}.gif");
    let gif = BitMapBackend::gif(&archivo, (ANCHO, ALTO), guion::DELAY_MS)?.into_drawing_area();
    let cuadros = guion::plan(&esc.fases());

    for (i, est) in cuadros.iter().enumerate() {
        dibujar_cuadro(&gif, esc, est)?;
        gif.present()?;

        // El último cuadro de cada fase también se guarda como PNG
        let fin_de_fase = cuadros.get(i + 1).is_none_or(|sig| sig.fase != est.fase);
        if fin_de_fase {
            let png = format!("{CARPETA}/problema{id}_{}.png", est.fase + 1);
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
    let elegidos: Vec<String> = std::env::args().skip(1).collect();
    let escenas = problemas::escenas();

    // Se acepta "3" (todo el problema 3) o "2a" (solo ese inciso)
    let pedido = |id: &str| {
        elegidos.is_empty()
            || elegidos
                .iter()
                .any(|e| id == e || id.trim_end_matches(char::is_alphabetic) == e)
    };
    for e in &elegidos {
        if !escenas
            .iter()
            .any(|(id, _)| pedido(id) && (id == e || id.starts_with(e.as_str())))
        {
            let ids: Vec<&str> = escenas.iter().map(|(id, _)| *id).collect();
            return Err(format!(
                "'{e}' no es un problema del parcial. Opciones: {}",
                ids.join(", ")
            )
            .into());
        }
    }

    for (id, esc) in &escenas {
        if pedido(id) {
            println!("🎬 Problema {id}: {}", esc.cabecera().0);
            generar(id, esc)?;
        }
    }
    println!("\n🎉 Listo. Abre la carpeta '{CARPETA}' para ver los resultados.");
    Ok(())
}
