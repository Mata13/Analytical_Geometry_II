# 🔍 Vista previa con texto real (herramienta del asistente)

> Esta carpeta **no es un ejercicio** y no está en el workspace: no se compila con `cargo run`.
> Es la herramienta con la que el asistente revisa los cuadros **antes** de entregar una animación.

## ¿Por qué existe?

El asistente trabaja en Linux, sin internet. Ahí plotters **no puede escribir texto**: le falta la librería `freetype` y no se puede instalar. Por eso, para ver cómo quedaría un cuadro:

1. Se compila el ejercicio con plotters **sin fuentes** (`default-features = false`).
2. Se pinta con el backend `Registro` (`registro.rs`). Dibuja todo igual que siempre, pero en vez de escribir los textos **los anota** en un `.json`.
3. `superponer_texto.py` escribe esos textos sobre el PNG con **Liberation Sans**, que mide exactamente igual que Arial (la fuente de plotters en Windows).
4. Con `ffmpeg` se arma un GIF de vista previa para mandármelo.

Así el asistente ve el diseño real (textos encimados, cosas cortadas) sin tocar el código del ejercicio.

## Archivos

| Archivo | Qué es |
|---|---|
| `registro.rs` | El backend que registra los textos |
| `main_ejemplo.rs` | El arnés usado con `tarea7_animacion`: incluye sus módulos con `#[path]` |
| `superponer_texto.py` | Pinta los textos sobre los PNG |

## Receta (para el asistente)

1. Crear un proyecto aparte, fuera de la carpeta del curso, con este `Cargo.toml`:
   ```toml
   [package]
   name = "arnes"
   version = "0.1.0"
   edition = "2021"

   [dependencies]
   plotters = { version = "=0.3.7", default-features = false, features = ["bitmap_backend", "bitmap_gif", "bitmap_encoder", "all_elements", "all_series"] }
   plotters-backend = "=0.3.7"
   ```
   Las crates salen del `target/tmp_registry.tar` de la carpeta del curso (es el `~/.cargo/registry` empacado) y se compila con `--offline`.
2. Copiar `registro.rs` y `main_ejemplo.rs` (como `main.rs`) a `src/`. Cambiar las rutas `#[path]` y las 3 líneas "propias de cada ejercicio".
3. Pintar y superponer:
   ```bash
   ./target/release/arnes 2b fin  prev/   # último cuadro de cada fase
   python3 -I superponer_texto.py prev/
   ```
4. GIF de vista previa:
   ```bash
   ./target/release/arnes 2b todos prev/ && python3 -I superponer_texto.py prev/
   ffmpeg -framerate 20 -i prev/c%04d.png -vf "split[a][b];[a]palettegen=max_colors=255[p];[b][p]paletteuse=dither=none" vista_previa.gif
   ```
5. Para medir tiempo y peso del GIF real: `arnes <id> gif carpeta/`.

> ⚠️ Correr el **programa real** del ejercicio en Linux truena al escribir el primer texto ("font not supported"). Es normal: para eso es este arnés. Las pruebas (`cargo test`) y `cargo clippy` sí corren normal con la copia sin fuentes.
