//! Backend de plotters que pinta todo con BitMapBackend MENOS el texto:
//! cada texto se REGISTRA (contenido, posición, tamaño, color, negritas y
//! ancla) para que `superponer_texto.py` lo pinte después con Liberation Sans,
//! que mide igual que Arial.
//!
//! ¿Para qué?  En el Linux del asistente plotters no puede escribir texto
//! (falta freetype y no hay internet para instalarlo).  Así se revisa el
//! diseño tal como saldrá en Windows sin tocar el código del ejercicio.

use plotters::prelude::*;
use plotters_backend::text_anchor::{HPos, VPos};
use plotters_backend::{
    BackendColor, BackendCoord, BackendStyle, BackendTextStyle, DrawingErrorKind,
};
use std::cell::RefCell;
use std::rc::Rc;

type Error<'a> = DrawingErrorKind<<BitMapBackend<'a> as DrawingBackend>::ErrorType>;

pub struct Registro<'a> {
    pub b: BitMapBackend<'a>,
    /// Un objeto JSON por texto
    pub textos: Rc<RefCell<Vec<String>>>,
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

impl<'a> DrawingBackend for Registro<'a> {
    type ErrorType = <BitMapBackend<'a> as DrawingBackend>::ErrorType;

    fn get_size(&self) -> (u32, u32) {
        self.b.get_size()
    }
    fn ensure_prepared(&mut self) -> Result<(), Error<'a>> {
        self.b.ensure_prepared()
    }
    fn present(&mut self) -> Result<(), Error<'a>> {
        self.b.present()
    }
    fn draw_pixel(&mut self, p: BackendCoord, c: BackendColor) -> Result<(), Error<'a>> {
        self.b.draw_pixel(p, c)
    }
    fn draw_line<S: BackendStyle>(&mut self, a: BackendCoord, b: BackendCoord, s: &S) -> Result<(), Error<'a>> {
        self.b.draw_line(a, b, s)
    }
    fn draw_rect<S: BackendStyle>(&mut self, a: BackendCoord, b: BackendCoord, s: &S, relleno: bool) -> Result<(), Error<'a>> {
        self.b.draw_rect(a, b, s, relleno)
    }
    fn draw_path<S: BackendStyle, I: IntoIterator<Item = BackendCoord>>(&mut self, p: I, s: &S) -> Result<(), Error<'a>> {
        self.b.draw_path(p, s)
    }
    fn draw_circle<S: BackendStyle>(&mut self, c: BackendCoord, r: u32, s: &S, relleno: bool) -> Result<(), Error<'a>> {
        self.b.draw_circle(c, r, s, relleno)
    }
    fn fill_polygon<S: BackendStyle, I: IntoIterator<Item = BackendCoord>>(&mut self, v: I, s: &S) -> Result<(), Error<'a>> {
        self.b.fill_polygon(v, s)
    }

    /// Estimación del tamaño del texto (Arial mide ~0.55 del tamaño por letra).
    /// plotters la usa para centrar títulos y reservar espacio en los ejes.
    fn estimate_text_size<T: BackendTextStyle>(&self, texto: &str, st: &T) -> Result<(u32, u32), Error<'a>> {
        let s = st.size();
        Ok(((0.55 * s * texto.chars().count() as f64) as u32, s as u32))
    }

    fn draw_text<T: BackendTextStyle>(&mut self, texto: &str, st: &T, pos: BackendCoord) -> Result<(), Error<'a>> {
        let c = st.color();
        let ancla = st.anchor();
        let h = match ancla.h_pos {
            HPos::Left => "l",
            HPos::Center => "c",
            HPos::Right => "r",
        };
        let v = match ancla.v_pos {
            VPos::Top => "t",
            VPos::Center => "c",
            VPos::Bottom => "b",
        };
        let negrita = matches!(st.style(), FontStyle::Bold);
        self.textos.borrow_mut().push(format!(
            "{{\"t\":\"{}\",\"x\":{},\"y\":{},\"s\":{},\"c\":[{},{},{},{}],\"b\":{},\"h\":\"{}\",\"v\":\"{}\"}}",
            escapar(texto), pos.0, pos.1, st.size(), c.rgb.0, c.rgb.1, c.rgb.2, c.alpha, negrita, h, v
        ));
        Ok(())
    }
}
