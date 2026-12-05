//! Ejemplo de arnés (el que se usó con `tarea7_animacion`).
//!
//! Incluye los módulos del ejercicio SIN su main.rs y pinta con `Registro`.
//! Para otro ejercicio solo cambian: las rutas de los `#[path]`, cómo se
//! elige el problema y cómo se crea la escena y el plan.
//!
//! Uso:  arnes <problema> <cuadros> <carpeta>
//!   <cuadros> = "fin" (último cuadro de cada fase), "todos", "gif"
//!               (GIF real sin texto, para medir tiempo y peso) o "3,40,120"

// ⚠️ Rutas ABSOLUTAS a los archivos del ejercicio (todos menos main.rs)
#[path = "/RUTA/tarea7_animacion/src/dibujo/mod.rs"] mod dibujo;
#[path = "/RUTA/tarea7_animacion/src/escena.rs"] mod escena;
#[path = "/RUTA/tarea7_animacion/src/estilo.rs"] mod estilo;
#[path = "/RUTA/tarea7_animacion/src/formato.rs"] mod formato;
#[path = "/RUTA/tarea7_animacion/src/guion.rs"] mod guion;
#[path = "/RUTA/tarea7_animacion/src/revolucion.rs"] mod revolucion;
#[path = "/RUTA/tarea7_animacion/src/superficies.rs"] mod superficies;
#[path = "/RUTA/tarea7_animacion/src/texto.rs"] mod texto;
mod registro;

use plotters::prelude::*;
use registro::Registro;
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (id, que, carpeta) = (&args[1], &args[2], &args[3]);
    std::fs::create_dir_all(carpeta).unwrap();

    // ↓↓↓ Lo único propio de cada ejercicio ↓↓↓
    let todas = superficies::superficies();
    let sup = todas.iter().find(|s| s.id == id).unwrap();
    let esc = escena::Escena::nueva(sup);
    let plan = guion::plan();
    // ↑↑↑

    if que == "gif" {
        let ruta = format!("{carpeta}/problema{id}.gif");
        let b = Registro {
            b: BitMapBackend::gif(&ruta, (estilo::ANCHO, estilo::ALTO), guion::DELAY_MS).unwrap(),
            textos: Rc::new(RefCell::new(Vec::new())),
        };
        let area = b.into_drawing_area();
        for est in &plan {
            dibujo::dibujar_cuadro(&area, &esc, est).unwrap();
            area.present().unwrap();
        }
        return;
    }
    let elegidos: Vec<usize> = match que.as_str() {
        "todos" => (0..plan.len()).collect(),
        "fin" => (0..plan.len())
            .filter(|&i| plan.get(i + 1).is_none_or(|s| s.fase != plan[i].fase))
            .collect(),
        lista => lista.split(',').map(|x| x.parse().unwrap()).collect(),
    };
    eprintln!("cuadros totales: {}", plan.len());
    for i in elegidos {
        let textos = Rc::new(RefCell::new(Vec::new()));
        let png = format!("{carpeta}/c{i:04}.png");
        {
            let b = Registro {
                b: BitMapBackend::new(&png, (estilo::ANCHO, estilo::ALTO)),
                textos: textos.clone(),
            };
            let area = b.into_drawing_area();
            dibujo::dibujar_cuadro(&area, &esc, &plan[i]).unwrap();
            area.present().unwrap();
        }
        let json = format!("[{}]", textos.borrow().join(","));
        std::fs::write(format!("{carpeta}/c{i:04}.json"), json).unwrap();
    }
}
