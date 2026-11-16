# 📐 Geometría Analítica II en Rust 🦀

Programas para **visualizar y entender** los temas del curso de Geometría Analítica II, hechos con [Rust](https://www.rust-lang.org/) y la librería [plotters](https://crates.io/crates/plotters).

Este README es dos cosas a la vez:

1. **La portada del repositorio**: qué ejercicios hay y cómo verlos.
2. **Mi guía paso a paso**: cómo ejecutar un ejercicio y cómo crear uno nuevo sin perderme.

---

## 📑 Índice

1. [Ejercicios del curso](#-ejercicios-del-curso)
2. [Galería](#-galería)
3. [Cómo está organizada la carpeta](#-cómo-está-organizada-la-carpeta)
4. [Preparar la computadora (solo una vez)](#-preparar-la-computadora-solo-una-vez)
5. [Ejecutar un ejercicio que ya existe](#️-ejecutar-un-ejercicio-que-ya-existe)
6. [Crear un ejercicio nuevo, paso a paso](#-crear-un-ejercicio-nuevo-paso-a-paso)
7. [Guardar mis cambios en GitHub](#-guardar-mis-cambios-en-github)
8. [Buenas prácticas](#-buenas-prácticas)
9. [Cuando algo sale mal](#-cuando-algo-sale-mal)
10. [Comandos de bolsillo](#-comandos-de-bolsillo)

---

## 📚 Ejercicios del curso

| # | Carpeta | Tema | Qué hace | Resultado |
|---|---|---|---|---|
| 1 | `conica_visualizer` | Cónicas y ecuación general | Grafica una elipse, una hipérbola y una parábola a partir de `Ax² + Bxy + Cy² + Dx + Ey + F = 0` | `elipse.png`, `hiperbola.png`, `parabola.png` |
| 2 | `conica_animacion` | Excentricidad y definición foco-directriz | Animación que transforma un círculo en elipse, parábola e hipérbola, mostrando que `PF / PD = e` | `conicas.gif` |

> ✏️ **Cada vez que termine un ejercicio nuevo, agrego una fila a esta tabla.**

---

## 🖼️ Galería

![Animación de cónicas por excentricidad](conica_animacion/conicas.gif)

| Elipse | Hipérbola | Parábola |
|---|---|---|
| ![Elipse](conica_visualizer/elipse.png) | ![Hipérbola](conica_visualizer/hiperbola.png) | ![Parábola](conica_visualizer/parabola.png) |

> 💡 Las imágenes solo se ven en GitHub si las subí. Primero ejecuto el programa para que se generen y luego guardo los cambios (ver [Guardar mis cambios en GitHub](#-guardar-mis-cambios-en-github)).

---

## 🗂️ Cómo está organizada la carpeta

Todo el curso es un **workspace de Cargo**: una carpeta "papá" que contiene varios proyectos "hijos" (un proyecto por ejercicio).

```
Analytical_Geometry_II/
├── Cargo.toml            ← El del workspace: la lista de todos los ejercicios
├── README.md             ← Este archivo
├── .gitignore            ← Lo que NO se sube a GitHub
├── target/               ← Se crea sola al compilar. NO se sube a GitHub.
│
├── conica_visualizer/    ← Ejercicio 1
│   ├── Cargo.toml        ← Nombre del ejercicio y sus librerías
│   └── src/
│       └── main.rs       ← El código
│
└── conica_animacion/     ← Ejercicio 2
    ├── Cargo.toml
    └── src/
        └── main.rs
```

**¿Para qué sirve el workspace?**

- Todos los ejercicios comparten **una sola** carpeta `target`, así no se repite `plotters` compilado en cada proyecto (pesa mucho).
- Compilar es más rápido.
- Todo queda ordenado bajo un mismo techo.

### El `Cargo.toml` principal (el del workspace)

Se ve así. La lista `members` tiene el nombre de cada carpeta de ejercicio:

```toml
[workspace]
members = [
    "conica_visualizer",
    "conica_animacion",
]
resolver = "2"
```

### El `.gitignore`

Le dice a Git qué **no** subir. Contiene:

```
/target
```

---

## 🧰 Preparar la computadora (solo una vez)

Esto se hace **una sola vez** en cada computadora nueva. Si ya lo hice, salto a la siguiente sección.

### 1. Instalar Rust

1. Abro VSCode.
2. Abro una terminal: menú **Terminal → New Terminal**.
3. Escribo y presiono Enter:
   ```
   cargo --version
   ```
4. Si aparece algo como `cargo 1.xx.x`, ✅ ya está instalado.
5. Si sale error:
   - Voy a **https://rustup.rs** y descargo el instalador.
   - En **Windows**, acepto instalar las *Visual Studio C++ Build Tools* cuando me lo pida.
   - Al terminar, **cierro y vuelvo a abrir VSCode** y repito el paso 3.

> 🐧 **En Linux**, plotters necesita además estas librerías:
> ```
> sudo apt install pkg-config libfontconfig1-dev
> ```

### 2. Instalar la extensión de Rust en VSCode

1. En la barra izquierda, clic en **Extensiones** (el ícono de cuadritos).
2. Busco **rust-analyzer**.
3. Clic en **Install**.

Sirve para colorear el código y marcarme los errores mientras escribo.

### 3. Instalar Git y configurarlo

1. En la terminal escribo:
   ```
   git --version
   ```
2. Si da error, lo descargo de **https://git-scm.com**, lo instalo con las opciones por defecto y reinicio VSCode.
3. Le digo a Git quién soy (con mis datos):
   ```
   git config --global user.name "Mi Nombre"
   git config --global user.email "mi_correo@ejemplo.com"
   ```

---

## ▶️ Ejecutar un ejercicio que ya existe

1. Abro VSCode.
2. **File → Open Folder…** y elijo la carpeta **`Analytical_Geometry_II`**.
3. Abro una terminal: **Terminal → New Terminal**.
4. Entro a la carpeta del ejercicio que quiero correr. Por ejemplo:
   ```
   cd conica_animacion
   ```
5. Lo ejecuto:
   ```
   cargo run --release
   ```
6. Busco el resultado (PNG o GIF) **dentro de la carpeta del ejercicio** y le doy clic para verlo. Un GIF también lo puedo arrastrar al navegador para verlo animado.

> 💡 **¿Por qué `--release`?** Compila el programa optimizado. Tarda un poco más en compilar, pero corre muchísimo más rápido. Para GIFs y gráficas con muchos puntos vale la pena.
>
> 💡 **¿Por qué entrar a la carpeta con `cd`?** Porque las imágenes se guardan en la carpeta donde estoy parado en la terminal. Así cada ejercicio guarda sus imágenes en su propia carpeta.

### 🧭 ¿En qué carpeta estoy?

La terminal me lo dice antes del cursor, por ejemplo:

```
...\Analytical_Geometry_II\conica_animacion>
```

- Para **subir** una carpeta: `cd ..`
- Para **entrar** a una carpeta: `cd nombre_de_la_carpeta`

---

## 🆕 Crear un ejercicio nuevo, paso a paso

Ejemplo: quiero un ejercicio sobre **rotación de ejes**.

### Paso 1: Pararme en la carpeta principal

En la terminal, me aseguro de estar en `Analytical_Geometry_II` (no dentro de otro ejercicio). Si estoy dentro de uno, subo:

```
cd ..
```

### Paso 2: Crear el proyecto

```
cargo new rotacion_de_ejes
```

Cargo crea solo esto:

```
rotacion_de_ejes/
├── Cargo.toml
└── src/
    └── main.rs     ← trae un "Hello, world!" de ejemplo
```

### Paso 3: Revisar que se agregó al workspace

1. Abro el `Cargo.toml` **principal** (el de `Analytical_Geometry_II`, no el del ejercicio).
2. Reviso que en `members` aparezca `"rotacion_de_ejes"`. Las versiones recientes de Cargo lo agregan solas.
3. Si **no** aparece, lo agrego a mano y guardo con **Ctrl+S**:
   ```toml
   [workspace]
   members = [
       "conica_visualizer",
       "conica_animacion",
       "rotacion_de_ejes",
   ]
   resolver = "2"
   ```

### Paso 4: Agregar las librerías que necesito

1. Abro `rotacion_de_ejes/Cargo.toml`.
2. Si voy a graficar, agrego `plotters` en `[dependencies]`. Debe quedar así (cada cosa en su propia línea):
   ```toml
   [package]
   name = "rotacion_de_ejes"
   version = "0.1.0"
   edition = "2021"

   [dependencies]
   plotters = "0.3"
   ```
3. Guardo con **Ctrl+S**.

> ⚠️ El `edition` puede salir distinto (por ejemplo `"2024"`) si mi Rust es más nuevo. Está bien, lo dejo como lo puso Cargo.

### Paso 5: Escribir el código

1. Abro `rotacion_de_ejes/src/main.rs`.
2. Borro el "Hello, world!" (**Ctrl+A** y luego **Supr**).
3. Pego o escribo mi código.
4. Guardo con **Ctrl+S**.

Una plantilla para empezar:

```rust
use plotters::prelude::*;

/// Explica aquí qué hace el programa y qué fórmula usa.
/// Ejemplo: Rota los ejes un ángulo θ usando
///   x = x' cos θ - y' sin θ
///   y = x' sin θ + y' cos θ
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("resultado.png", (800, 800)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption("Mi ejercicio", ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(-10.0..10.0, -10.0..10.0)?;

    chart.configure_mesh().draw()?;

    // Aquí van mis gráficas...

    root.present()?;
    println!("✅ Imagen generada: resultado.png");
    Ok(())
}
```

### Paso 6: Ejecutarlo

```
cd rotacion_de_ejes
cargo run --release
```

### Paso 7: Documentarlo en este README

1. Agrego una fila a la tabla de [Ejercicios del curso](#-ejercicios-del-curso).
2. Si generó una imagen bonita, la agrego a la [Galería](#-galería):
   ```markdown
   ![Rotación de ejes](rotacion_de_ejes/resultado.png)
   ```

### Paso 8: Guardarlo en GitHub

Sigo la sección de abajo. 👇

### ✅ Checklist rápido para cada ejercicio nuevo

- [ ] Estoy en la carpeta principal `Analytical_Geometry_II`
- [ ] `cargo new nombre_del_ejercicio`
- [ ] El nombre aparece en `members` del `Cargo.toml` principal
- [ ] Agregué `plotters = "0.3"` en el `Cargo.toml` del ejercicio (si grafico)
- [ ] Pegué mi código en `src/main.rs` y guardé
- [ ] `cd nombre_del_ejercicio` y `cargo run --release` funciona
- [ ] Agregué el ejercicio a la tabla del README
- [ ] Hice commit y sync en GitHub

---

## ☁️ Guardar mis cambios en GitHub

### La primera vez (publicar el repositorio)

1. Me aseguro de que existe el archivo `.gitignore` con `/target` adentro.
2. En la barra izquierda de VSCode, clic en **Source Control** (el ícono de ramitas).
3. Clic en **Publish to GitHub**.
4. Inicio sesión en GitHub cuando me lo pida y autorizo en el navegador.
5. Elijo **público** (sirve como portafolio) o **privado**.
6. Reviso que **no** aparezca la carpeta `target` en la lista y doy **OK**.

### Cada vez que cambio algo

**Con botones (lo más fácil):**

1. Voy a **Source Control**. Ahí veo los archivos que cambié.
2. Escribo un mensaje corto en la cajita de arriba, por ejemplo: `Agrego ejercicio de rotación de ejes`.
3. Clic en **Commit**. Si pregunta si incluyo todos los cambios, digo que sí.
4. Clic en **Sync Changes** para subirlo.

**Con la terminal (desde la carpeta principal):**

```
git add .
git commit -m "Agrego ejercicio de rotación de ejes"
git push
```

---

## 🌟 Buenas prácticas

### Nombres de carpetas

- ✅ Minúsculas y guiones bajos: `rotacion_de_ejes`, `distancia_punto_recta`, `coordenadas_polares`.
- ✅ Que el nombre diga qué hace el programa.
- ❌ Sin espacios, sin acentos, sin ñ, y sin empezar con número (Cargo no lo permite): no `1 Rotación`, no `ejercicio final`.

### Un ejercicio = una carpeta

Cada tema nuevo va en su propio proyecto. Si un ejercicio crece mucho, mejor lo divido que meter todo en uno solo.

### Documentar la matemática en el código

Encima de cada función escribo con `///` qué hace y qué fórmula usa:

```rust
/// Discriminante de la cónica: B² - 4AC
///   < 0 → elipse
///   = 0 → parábola
///   > 0 → hipérbola
pub fn discriminant(&self) -> f64 {
    self.b * self.b - 4.0 * self.a * self.c
}
```

Así el código se vuelve mis apuntes para repasar antes del examen. 📖

### Comentarios para pasos importantes

Con `//` explico los pasos que no son obvios:

```rust
// Completamos cuadrados para trasladar al centro (h, k)
```

### Dejar el código bonito y revisado

Antes de guardar en GitHub, desde la carpeta principal:

```
cargo fmt      ← acomoda los espacios y sangrías automáticamente
cargo clippy   ← me sugiere mejoras al código
```

Si alguno no está instalado, lo agrego con `rustup component add rustfmt clippy`.

### Commits pequeños y con buen mensaje

- ✅ `Agrego animación de excentricidad`
- ✅ `Corrijo el centro de la hipérbola`
- ❌ `cambios`, `asdf`, `ya quedó`

Mejor un commit por cada cosa terminada que uno gigante al final del semestre.

### Nunca subir `target`

Pesa cientos de MB y se crea sola al compilar. Por eso está en el `.gitignore`.

---

## 🆘 Cuando algo sale mal

| Lo que veo | Qué significa | Qué hago |
|---|---|---|
| `cargo: command not found` o "no se reconoce" | Rust no está instalado o VSCode no lo ve | Instalo Rust (ver arriba) y **reinicio VSCode** |
| `could not find Cargo.toml` | Estoy en la carpeta equivocada | Reviso con la terminal dónde estoy y uso `cd` |
| `current package believes it's in a workspace when it's not` | El ejercicio no está en `members` | Agrego su nombre en el `Cargo.toml` principal |
| `unresolved import plotters` | Falta la librería | Agrego `plotters = "0.3"` en el `Cargo.toml` **del ejercicio** |
| Error con `fontconfig` o `freetype` (Linux) | Faltan librerías del sistema | `sudo apt install pkg-config libfontconfig1-dev` |
| La primera compilación tarda muchísimo | Es normal: descarga y compila plotters | Espero. Las siguientes veces es rápido |
| No encuentro mi imagen | Se guarda donde estoy parado en la terminal | Busco en la carpeta donde ejecuté `cargo run` |
| Error en rojo que no entiendo | — | Leo la **primera** línea que dice `error`: casi siempre ahí está la pista, con el archivo y número de línea |

---

## 🧾 Comandos de bolsillo

| Quiero… | Comando |
|---|---|
| Ver si tengo Rust | `cargo --version` |
| Crear un ejercicio nuevo | `cargo new nombre_del_ejercicio` |
| Entrar a una carpeta | `cd nombre_de_la_carpeta` |
| Subir una carpeta | `cd ..` |
| Ejecutar (rápido de compilar) | `cargo run` |
| Ejecutar (rápido de correr) | `cargo run --release` |
| Revisar errores sin ejecutar | `cargo check` |
| Compilar todos los ejercicios | `cargo build` (desde la carpeta principal) |
| Acomodar el código | `cargo fmt` |
| Recibir sugerencias | `cargo clippy` |
| Borrar lo compilado (liberar espacio) | `cargo clean` |
| Guardar en GitHub | `git add .` → `git commit -m "mensaje"` → `git push` |

---

Hecho con 🦀 Rust y 📐 mucha geometría.
