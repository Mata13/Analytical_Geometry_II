//! Sistema visual: el mismo tema oscuro y neón de `tarea6_animacion` y
//! `tarea7_animacion`, más los colores que pide el Problema 6 del examen
//! (ejes negros y cónica azul antes de rotar; ejes verdes y cónica roja después).

use plotters::style::{Color, HSLColor, RGBColor};

pub const ANCHO: u32 = 1120;
pub const ALTO: u32 = 630;

pub const BG: RGBColor = RGBColor(10, 10, 18);
pub const PANEL: RGBColor = RGBColor(16, 16, 28);
pub const GRID: RGBColor = RGBColor(38, 38, 58);
pub const TEXT: RGBColor = RGBColor(225, 225, 240);
pub const DIM: RGBColor = RGBColor(140, 140, 170);
pub const ORO: RGBColor = RGBColor(255, 200, 70);
/// Núcleo blanco-dorado del neón de las curvas y resultados
pub const ORO_NUCLEO: RGBColor = RGBColor(255, 244, 210);
/// Vectores normales, focos, asíntotas: el "esqueleto" de cada figura
pub const CIAN: RGBColor = RGBColor(80, 220, 255);
/// Segundo vector / segundo trazo: verde neón
pub const VERDE: RGBColor = RGBColor(90, 255, 160);
/// Primer vector de cada problema: magenta del gradiente plasma
pub const MAGENTA: RGBColor = RGBColor(235, 80, 220);

// ---- Colores que pide el Problema 6 ----
/// Ejes antes de rotar.  Negro puro no se vería sobre el fondo oscuro, así
/// que se pinta con un halo claro alrededor ("neón invertido").
pub const NEGRO: RGBColor = RGBColor(0, 0, 0);
pub const HALO_NEGRO: RGBColor = RGBColor(150, 150, 175);
/// Cónica antes de rotar
pub const AZUL: RGBColor = RGBColor(70, 140, 255);
pub const AZUL_NUCLEO: RGBColor = RGBColor(205, 225, 255);
/// Cónica después de rotar
pub const ROJO: RGBColor = RGBColor(255, 60, 80);
pub const ROJO_NUCLEO: RGBColor = RGBColor(255, 215, 220);

/// El color `c` con transparencia `alfa`, ya mezclado sobre el fondo de las
/// gráficas y OPACO.  Las líneas gruesas hechas de muchos segmentos cortos
/// se ven "peludas" si son translúcidas (cada traslape suma opacidad);
/// opacas se ven lisas.
pub fn sobre_panel(c: &impl Color, alfa: f64) -> RGBColor {
    let (r, g, b) = c.to_rgba().rgb();
    let m = |x: u8, f: u8| (f as f64 + alfa * (x as f64 - f as f64)).round() as u8;
    RGBColor(m(r, PANEL.0), m(g, PANEL.1), m(b, PANEL.2))
}

/// Gradiente tipo "plasma": violeta → magenta → naranja.  t ∈ [0, 1]
pub fn gradiente(t: f64) -> HSLColor {
    let h = (0.78 + 0.34 * t.clamp(0.0, 1.0)) % 1.0;
    HSLColor(h, 0.95, 0.58)
}

/// Suaviza el movimiento: arranca y frena despacio (smoothstep)
pub fn suave(p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}
