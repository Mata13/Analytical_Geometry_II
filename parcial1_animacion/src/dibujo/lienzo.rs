//! El plano xy, listo para dibujar: aspecto 1:1, rejilla, ejes por el origen
//! y ayudantes que RECORTAN a la ventana (plotters no recorta las líneas que
//! se salen de la gráfica).

use super::{brillo, etiqueta, flecha, neon, Halo, Res};
use crate::algebra::{escala2, norma2, suma2};
use crate::conica::{Recta, P2};
use crate::estilo::{sobre_panel, DIM, GRID, PANEL};
use crate::recorte::Ventana;
use plotters::coord::types::RangedCoordf64;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;

pub type Grafica<'a, DB> = ChartContext<'a, DB, Cartesian2d<RangedCoordf64, RangedCoordf64>>;

pub struct Lienzo<'a, DB: DrawingBackend> {
    pub ch: Grafica<'a, DB>,
    pub v: Ventana,
}

/// Escribe el título arriba del plano y regresa el área donde va la gráfica.
/// (Se separa de `nuevo` porque la gráfica toma prestada esta área: el
/// área debe vivir en la función que dibuja.)
pub fn marco<DB: DrawingBackend>(
    area: &DrawingArea<DB, Shift>,
    titulo: &str,
) -> Res<DrawingArea<DB, Shift>>
where
    DB::ErrorType: 'static,
{
    area.draw(&Text::new(
        titulo.to_string(),
        (22, 6),
        ("sans-serif", 17).into_font().color(&DIM),
    ))?;
    Ok(area.margin(30, 6, 10, 8))
}

/// Prepara el plano: fondo, rejilla y números de los ejes.  La ventana se
/// agranda para que 1 unidad mida lo mismo en x que en y (si no, los
/// círculos se verían ovalados y los ángulos rectos, chuecos).
pub fn nuevo<'a, DB: DrawingBackend>(
    cuerpo: &'a DrawingArea<DB, Shift>,
    ventana: Ventana,
) -> Res<Lienzo<'a, DB>>
where
    DB::ErrorType: 'static,
{
    // Se construye una vez solo para medir el área en pixeles
    let v = {
        let prueba = construir(cuerpo, ventana)?;
        let (w, h) = prueba.plotting_area().dim_in_pixel();
        ventana.con_aspecto(w as f64 / h as f64)
    };
    let mut ch = construir(cuerpo, v)?;
    ch.plotting_area().fill(&PANEL)?;
    ch.configure_mesh()
        .bold_line_style(GRID)
        .light_line_style(GRID.mix(0.35))
        .axis_style(DIM)
        .label_style(("sans-serif", 13).into_font().color(&DIM))
        .draw()?;
    Ok(Lienzo { ch, v })
}

fn construir<'a, DB: DrawingBackend>(
    area: &'a DrawingArea<DB, Shift>,
    v: Ventana,
) -> Res<Grafica<'a, DB>>
where
    DB::ErrorType: 'static,
{
    Ok(ChartBuilder::on(area)
        .x_label_area_size(26)
        .y_label_area_size(38)
        .build_cartesian_2d(v.x.0..v.x.1, v.y.0..v.y.1)?)
}

impl<DB: DrawingBackend> Lienzo<'_, DB>
where
    DB::ErrorType: 'static,
{
    /// Tamaño "cómodo" en unidades del plano: una fracción de la ventana
    pub fn unidad(&self, frac: f64) -> f64 {
        frac * self.v.ancho().min(self.v.alto())
    }

    /// Ejes x, y por el origen, con su nombre
    pub fn ejes(&mut self) -> Res {
        for (dir, nombre) in [((1.0, 0.0), "x"), ((0.0, 1.0), "y")] {
            self.recta(
                &Recta {
                    punto: (0.0, 0.0),
                    dir,
                },
                DIM.mix(0.8).stroke_width(1),
            )?;
            self.nombre_eje((0.0, 0.0), dir, nombre, &DIM.to_rgba())?;
        }
        Ok(())
    }

    /// Nombre de un eje junto a su extremo positivo, un poco hacia adentro
    pub fn nombre_eje(&mut self, punto: P2, dir: P2, nombre: &str, color: &RGBAColor) -> Res {
        let Some((_, b)) = self.v.recta(&Recta { punto, dir }) else {
            return Ok(());
        };
        let paso = self.unidad(0.05);
        let q = (b.0 - paso * dir.0, b.1 - paso * dir.1);
        etiqueta(&mut self.ch, q, nombre, (-6, -12), (20, color))
    }

    /// Parte visible de una recta infinita
    pub fn recta(&mut self, r: &Recta, estilo: ShapeStyle) -> Res {
        if let Some((a, b)) = self.v.recta(r) {
            self.ch
                .draw_series(std::iter::once(PathElement::new(vec![a, b], estilo)))?;
        }
        Ok(())
    }

    /// Recta infinita con efecto neón
    pub fn recta_neon(&mut self, r: &Recta, color: &impl Color, alfa: f64) -> Res {
        if let Some((a, b)) = self.v.recta(r) {
            neon(
                &mut self.ch,
                &[vec![a, b]],
                color,
                &sobre_panel(color, 0.5).mix(1.0),
                (8, Halo::Opaco, alfa),
            )?;
        }
        Ok(())
    }

    /// Recta infinita punteada
    pub fn recta_punteada(&mut self, r: &Recta, estilo: ShapeStyle) -> Res {
        if let Some((a, b)) = self.v.recta(r) {
            self.ch.draw_series(std::iter::once(DashedPathElement::new(
                vec![a, b],
                10,
                7,
                estilo,
            )))?;
        }
        Ok(())
    }

    /// Segmento punteado (recortado)
    pub fn punteado(&mut self, a: P2, b: P2, estilo: ShapeStyle) -> Res {
        if let Some((a, b)) = self.v.segmento(a, b) {
            self.ch.draw_series(std::iter::once(DashedPathElement::new(
                vec![a, b],
                7,
                5,
                estilo,
            )))?;
        }
        Ok(())
    }

    /// Polilíneas recortadas con efecto neón (halo opaco)
    pub fn curva(
        &mut self,
        lineas: &[Vec<P2>],
        color: &impl Color,
        nucleo: &impl Color,
        ancho: u32,
        alfa: f64,
    ) -> Res {
        let tramos: Vec<Vec<P2>> = lineas.iter().flat_map(|l| self.v.polilinea(l)).collect();
        neon(
            &mut self.ch,
            &tramos,
            color,
            nucleo,
            (ancho, Halo::Opaco, alfa),
        )
    }

    /// Polilíneas recortadas, trazo sencillo
    pub fn trazo(&mut self, lineas: &[Vec<P2>], estilo: ShapeStyle) -> Res {
        let tramos: Vec<Vec<P2>> = lineas.iter().flat_map(|l| self.v.polilinea(l)).collect();
        self.ch
            .draw_series(tramos.into_iter().map(|t| PathElement::new(t, estilo)))?;
        Ok(())
    }

    /// Flecha de a a b (las flechas de los problemas siempre caben)
    pub fn flecha(&mut self, a: P2, b: P2, color: &impl Color, alfa: f64) -> Res {
        flecha(&mut self.ch, a, b, color, (3, alfa))
    }

    /// Flecha que va creciendo: t = 0 nada, t = 1 completa
    pub fn flecha_crece(&mut self, a: P2, b: P2, color: &impl Color, t: f64) -> Res {
        if t <= 0.0 {
            return Ok(());
        }
        let fin = suma2(a, escala2(t, (b.0 - a.0, b.1 - a.1)));
        flecha(&mut self.ch, a, fin, color, (3, t.min(1.0).sqrt()))
    }

    /// Punto notable con su nombre apartado `lado` (dirección unitaria)
    pub fn punto(&mut self, p: P2, color: &impl Color, nombre: &str, lado: P2, alfa: f64) -> Res {
        brillo(&mut self.ch, p, color, alfa)?;
        let d = norma2(lado).max(1e-12);
        let (dx, dy) = (24.0 * lado.0 / d, -24.0 * lado.1 / d);
        etiqueta(
            &mut self.ch,
            p,
            nombre,
            (dx as i32, dy as i32),
            (18, &color.mix(alfa)),
        )
    }

    /// Texto libre en el punto p, desplazado (dx, dy) pixeles
    pub fn texto(&mut self, p: P2, texto: &str, d: (i32, i32), tam: u32, color: &RGBAColor) -> Res {
        etiqueta(&mut self.ch, p, texto, d, (tam, color))
    }

    /// Polígono relleno translúcido (debe caber en la ventana)
    pub fn relleno(&mut self, poligono: &[P2], color: &impl Color, alfa: f64) -> Res {
        if alfa > 0.0 {
            self.ch.draw_series(std::iter::once(Polygon::new(
                poligono.to_vec(),
                color.mix(alfa).filled(),
            )))?;
        }
        Ok(())
    }

    /// Contorno cerrado de un polígono
    pub fn contorno(&mut self, poligono: &[P2], estilo: ShapeStyle) -> Res {
        let mut l = poligono.to_vec();
        l.push(poligono[0]);
        self.trazo(&[l], estilo)
    }

    /// Escuadrita de ángulo recto en p entre las direcciones d1 y d2
    pub fn angulo_recto(&mut self, p: P2, d1: P2, d2: P2, color: &impl Color, alfa: f64) -> Res {
        if alfa <= 0.0 {
            return Ok(());
        }
        let l = self.unidad(0.035);
        let u1 = escala2(l / norma2(d1), d1);
        let u2 = escala2(l / norma2(d2), d2);
        let esquina = suma2(suma2(p, u1), u2);
        self.ch.draw_series(std::iter::once(PathElement::new(
            vec![suma2(p, u1), esquina, suma2(p, u2)],
            color.mix(alfa).stroke_width(2),
        )))?;
        Ok(())
    }

    /// Arco de circunferencia (centro c, radio r) de a0 a a1, con neón
    pub fn arco(&mut self, c: P2, r: f64, a0: f64, a1: f64, color: &impl Color, alfa: f64) -> Res {
        let puntos: Vec<P2> = (0..=60)
            .map(|i| {
                let t = a0 + (a1 - a0) * i as f64 / 60.0;
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            })
            .collect();
        self.curva(&[puntos], color, &WHITE, 6, alfa)
    }

    /// Circunferencia tenue (por ejemplo, la de radio |v|)
    pub fn circulo(&mut self, c: P2, r: f64, estilo: ShapeStyle) -> Res {
        let puntos: Vec<P2> = (0..=240)
            .map(|i| {
                let t = std::f64::consts::TAU * i as f64 / 240.0;
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            })
            .collect();
        self.trazo(&[puntos], estilo)
    }
}
