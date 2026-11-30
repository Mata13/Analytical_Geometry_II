# 🧭 CONTEXTO DEL PROYECTO · Geometría Analítica II en Rust

> **¿Para qué es este archivo?** Para empezar una conversación nueva con Claude (o cualquier asistente) sin perder el avance.
> Adjunto este archivo al primer mensaje y pego el prompt de abajo. Así el asistente sabe qué hay, cómo está hecho y cómo quiero que me ayude.
>
> **Última actualización:** 29 de noviembre de 2026 (se agregó `tarea7_animacion`)

---

## 🚀 Prompt para iniciar una sesión nueva

Copio y pego esto en el primer mensaje, adjuntando este `CONTEXTO.md` (y el `main.rs` o el problema nuevo si aplica):

```text
Hola. Te adjunto CONTEXTO.md con todo el avance de mi repositorio de Geometría
Analítica II en Rust. Léelo completo antes de responder y sigue sus reglas de
estilo, de código y de explicación.

Hoy quiero: [describir aquí, por ejemplo: "una animación brutal y hermosa del
nuevo problema que adjunto, siguiendo el mismo estilo de parcial3_animacion"].

Mi carpeta del curso está en:
C:\Users\matma\Documents\Developer\Courses\Analytical_Geometry_II
```

---

## 👤 Sobre mí y cómo quiero que me ayuden

- **Idioma:** español (México).
- **Nivel de explicación:** paso a paso, "como si fuera un bebé". Cada paso numerado, diciendo **dónde** dar clic y **qué** escribir.
- **Sistema:** Windows, VSCode, terminal **PowerShell** (`pwsh`). Los comandos deben ser de PowerShell (por ejemplo `Remove-Item -Recurse -Force`, no `rm -rf`).
- **Repositorio en GitHub:** `https://github.com/Mata13/Analytical_Geometry_II` (rama `main`).
- **Me gusta:** visualizaciones "brutales y hermosas", tema oscuro, efectos neón, gradientes, que se vea la matemática y no solo el dibujo.
- **Quiero aprender:** que me expliquen **por qué** pasa un error, no solo cómo arreglarlo.
- **Cuando entrego código:** que esté **compilado y probado** antes de dármelo, y documentado con `///` y `//` explicando la matemática.

---

## 🗂️ Estado actual del repositorio

Todo el curso es un **workspace de Cargo**: una carpeta principal con un proyecto por ejercicio.

```
Analytical_Geometry_II/
├── Cargo.toml              ← SOLO [workspace] con la lista members
├── Cargo.lock              ← se sube a GitHub
├── README.md               ← portada del repo: tabla de ejercicios, galería, guía
├── CONTEXTO.md             ← este archivo
├── .gitignore              ← ignora target/, .vscode/, basura del sistema, prueba_*
├── target/                 ← compilación compartida (NO se sube)
│
├── conica_visualizer/      ← Ej. 1: elipse, hipérbola y parábola desde Ax²+Bxy+Cy²+Dx+Ey+F=0 (PNG)
├── conica_animacion/       ← Ej. 2: GIF círculo→elipse→parábola→hipérbola variando e (PF/PD = e)
├── parcial3_visualizer/    ← Ej. 3: diagramas de fase del elipsoide (PNG en src/)
├── parcial3_animacion/     ← Ej. 4: ⭐ animaciones 3D + diagramas de fase de los 5 problemas del Parcial 3
│   ├── Cargo.toml
│   ├── README.md           ← solución matemática completa de los 5 problemas + galería
│   ├── src/main.rs         ← ~1100 líneas, el motor de animación
│   └── salida/             ← problemaN.gif y problemaN_inciso.png
├── tarea6_animacion/       ← Ej. 5: ⭐ rotación + traslación de ejes de las 6 cónicas de la Tarea 6
│   ├── README.md           ← método general + solución de las 6 ecuaciones + galería
│   ├── src/                ← dividido en módulos (ver abajo), 11 pruebas con `cargo test`
│   └── salida/             ← ecuacionN.gif y ecuacionN_F.png (F = fase 1..4)
└── tarea7_animacion/       ← Ej. 6: ⭐ superficies de revolución de la Tarea 7 (la superficie "nace")
    ├── README.md           ← por qué y² → y² + z², solución de los 4 problemas + galería
    ├── src/                ← módulos (ver abajo), 7 pruebas con `cargo test`
    └── salida/             ← problemaN.gif y problemaN_F.png (N = 1a, 1b, 2a, 2b, 3, 4; F = 1..3)
```

**`Cargo.toml` principal actual:**

```toml
[workspace]
members = [
    "conica_visualizer",
    "conica_animacion",
    "parcial3_visualizer",
    "parcial3_animacion",
    "tarea6_animacion",
    "tarea7_animacion",
]
resolver = "2"
```

**Dependencia de todos los ejercicios:** `plotters = "0.3"` (versión 0.3.7 en el `Cargo.lock`).

**Commits en `main`:**
1. `Primer commit: ejercicios de Geometría Analítica II en Rust`
2. `Actualizo README con el Parcial 3 y la nota de cargo new`

---

## ⭐ El motor de animación: `parcial3_animacion/src/main.rs`

Es la **plantilla** para todas las animaciones nuevas de superficies y curvas de nivel. Para un problema nuevo de este tipo, **lo ideal es agregarlo a este motor**, no empezar de cero.

### Idea central

1. Cada superficie se escribe como **`F(x, y, z) = 0`**.
2. Un corte con el plano `eje = c` da `g(u, v) = F(..., c, ...)`.
3. La curva de nivel `g = 0` se encuentra con **marching squares** (rejilla de 220×220, interpolación lineal, caso ambiguo resuelto con el valor del centro). Los pedacitos se **encadenan en polilíneas** usando la identidad de las aristas de la rejilla (así las líneas gruesas no salen punteadas).
4. No hay que despejar nada a mano: funciona para cónicas, degeneradas y curvas de 4º grado.

### Estructuras

```rust
type P3 = [f64; 3];          // punto (x, y, z)
type P2 = (f64, f64);        // punto en el plano de corte (u, v)
type Curva = Vec<Vec<P2>>;   // varias polilíneas (p. ej. dos ramas)

struct Info {                // texto que se muestra para cada valor de c
    ecuacion: String,        // "x² + z² = 2.25"
    tipo: String,            // "Circunferencia de radio 1.50"
    nota: String,            // simetría / comentario (≤ ~65 caracteres)
    punto: Option<P2>,       // si degenera en un punto, dónde
}

struct Seccion {             // un inciso: familia de cortes eje = c
    inciso: &'static str,    // "b", "c", "a-b"...
    eje: usize,              // eje fijo: 0 = x, 1 = y, 2 = z
    u: usize, v: usize,      // ejes horizontal y vertical del diagrama 2D
    c_min: f64, c_max: f64,
    info: fn(f64) -> Info,
}

struct Problema {
    num: u32,
    nombre, curva, superficie: &'static str,
    vertical: usize,               // eje matemático que va hacia arriba en 3D (el de rotación)
    rangos: [(f64, f64); 3],       // caja de x, y, z
    f: fn(P3) -> f64,              // F(x, y, z)
    malla: fn() -> Vec<Vec<P3>>,   // líneas de la malla 3D
    generatriz: fn() -> Vec<Vec<P3>>, // curva original en dorado (puede ser vacía)
    secciones: Vec<Seccion>,
}
```

### Ayudantes que ya existen

| Función | Para qué |
|---|---|
| `malla_revolucion(eje, t_min, t_max, meridianos, paralelos, \|t\| (radio, altura))` | Malla de cualquier superficie de revolución alrededor de Y (`eje=1`) o Z (`eje=2`) |
| `rev(eje, r, h, th)` | Un punto de superficie de revolución |
| `linspace(a, b, n)` | n valores igualmente espaciados |
| `gradiente(t)` | Color plasma violeta→magenta→naranja, `t ∈ [0,1]` |
| `suave(p)` | Easing smoothstep para el movimiento del plano |
| `curva_de_nivel(g, ur, vr, n)` | Marching squares → `Curva` |
| `ajustar_aspecto(...)` | Agranda rangos para que los círculos se vean redondos |
| `dibujar_cuadro<DB>(...)` | Genérico sobre el backend: sirve para GIF y PNG |

### 📌 Receta: agregar un problema nuevo al motor

1. Escribir `pN_f(p: P3) -> f64` con la ecuación `F = 0`.
2. Escribir `pN_malla()` (con `malla_revolucion` si es de revolución, o rejilla de líneas si es una gráfica `y = f(x, z)`).
3. Escribir `pN_gen()` con la curva generatriz, o `Vec::new()` si no hay.
4. Escribir una función `Info` por inciso (`pN_x`, `pN_y`, `pN_z`), con los casos: cónica normal, **degenerada** (punto, rectas), **vacío**, y su **simetría**.
5. Agregar el `Problema { ... }` en `problemas()`.
6. Correr solo ese: `cargo run --release -- N`.
7. Actualizar `parcial3_animacion/README.md` (o el README del ejercicio nuevo) con la deducción matemática y tablas por valor de `c`.

> Si el tema ya no es "superficie + cortes" (por ejemplo: rotación de ejes, coordenadas polares, curvas paramétricas, sistemas de cónicas), conviene un **ejercicio nuevo** que copie el **sistema visual** de abajo. Para cónicas en 2D, la plantilla es `tarea6_animacion`.

---

## 🔄 El motor 2D de cónicas: `tarea6_animacion/src/`

A diferencia del Parcial 3, el código está **dividido en archivos, uno por tarea**:

| Archivo | Para qué |
|---|---|
| `conica.rs` | ⭐ Matemática: `Coeficientes` (con `girar(φ)`, `angulo_giro()`, `discriminante()`, `traza()`), `Canonica::de(coef)` (giro + traslación + `Forma`), `elementos()`, `ramas()`, `definicion(P)`. Verifica cada punto contra la ecuación original y **truena** si es degenerada. Pruebas con valores resueltos a mano. |
| `problemas.rs` | Las ecuaciones: `ec(n, [A, B, C, D, E, F], ventana)` |
| `notables.rs` | Puntos notables en 4 grupos (orden de aparición); el plano y el texto leen los mismos grupos |
| `escena.rs` | Lo que se calcula una vez por ecuación |
| `guion.rs` | Fases `Giro → Traslado → Elementos → Definicion`, cuadros por fase, `phi()`, `origen()`, `aparicion()` |
| `texto.rs` / `formato.rs` | Textos de cada fase; números con "−" tipográfico y ecuaciones sin "+ −" |
| `estilo.rs` | Tema oscuro + `VERDE` (segundo segmento de la definición) + `sobre_panel(color, alfa)` |
| `dibujo/` | `plano.rs` (izquierda), `coeficientes.rs` (A', B', C' vs φ), `info.rs` (texto + barra), `recorte.rs` (Liang–Barsky) |

**Convenciones matemáticas:** $\cot 2\theta = (A - C)/B$ con $0 < \theta < 90^\circ$; marco focal $(U, V)$ con $(x, y) = O' + U\vec u + V\vec w$; parábola $V^2 = 4pU$ con $p$ con signo.

**Trucos visuales aprendidos:**
- Las líneas **gruesas y translúcidas** hechas de muchos segmentos se ven "peludas" (cada traslape suma opacidad). Solución: `sobre_panel(color, alfa)` da el color ya mezclado y **opaco**.
- plotters **no recorta** líneas fuera de la gráfica: recortar con `Ventana::polilinea` / `Ventana::recta`.
- `DashedPathElement` existe en plotters 0.3.7 pero **no está en el prelude**: `use plotters::element::DashedPathElement;`.
- Etiquetas de puntos: se apartan en direcciones distintas según el tipo (vértices a un lado del eje focal, focos al otro) para que no choquen.

---

## 🌪️ El motor de superficies de revolución: `tarea7_animacion/src/`

Para curvas que **giran** alrededor de X o Y. A diferencia del Parcial 3 (marching squares sobre `F = 0`), aquí todo es analítico a partir del **perfil** $(h, r)$: $h$ = coordenada sobre el eje, $r \ge 0$ = distancia al eje.

| Archivo | Para qué |
|---|---|
| `revolucion.rs` | `Eje::{X, Y}` con `girar((h, r), α)` (X: $(h, r\cos α, r\sin α)$; Y: $(r\cos α, h, r\sin α)$), `a_plano`, `perpendiculares`, `sustitucion`; `barrido(b0, b1, α)` (perfil cubre $[0, α]$ y su reflejo $[π, π+α]$: con media vuelta queda completa); `normal` |
| `superficies.rs` | ⭐ Cada `Superficie { id, nombre, curva, eje, ecuacion, f, g, perfil, caja, cortes, muestra, info }`. **Prueba clave:** girar el perfil (sin usar la ecuación) da puntos que cumplen `f` (la ecuación deducida). La caja debe ser **cúbica** (si no, plotters deforma los círculos). |
| `escena.rs` | `caras(α)` (cuadriláteros barridos, la columna que crece se recorta en α), `malla(α)`, `curva(α)`, `arco(c, r, a0, a1)`; luz Lambert $\lvert \vec n \cdot \vec L \rvert$ |
| `guion.rs` | Fases `Curva → Giro → Cortes`, `alfa()`, `c()`, `yaw()` (la cámara gira 1.25π) |
| `dibujo/espacio.rs` | 3D con **z hacia arriba** (`a3(p) = (x, z, y)`): piso xy, superficie sombreada **ordenada por profundidad** |
| `dibujo/plano.rs` | 2D que cambia por fase: plano xy → plano perpendicular por P → cortes |

**Trucos aprendidos:**
- Profundidad en 3D: `ch.as_coord_spec().projected_depth(&x, &y, &z)`; en plotters **mayor = más lejos** → ordenar de mayor a menor (algoritmo del pintor).
- Las flechas largas `⟹` y `⟶` **no existen en Arial**: usar `→`.
- El neón translúcido va en 3D (deja ver la superficie); el opaco (`sobre_panel`) en 2D.

---

## 🎨 Sistema visual (para que todo se vea igual de brutal)

**Tema oscuro:**

```rust
const BG: RGBColor    = RGBColor(10, 10, 18);    // fondo
const PANEL: RGBColor = RGBColor(16, 16, 28);    // fondo de gráficas
const GRID: RGBColor  = RGBColor(38, 38, 58);    // rejilla
const TEXT: RGBColor  = RGBColor(225, 225, 240); // texto principal
const DIM: RGBColor   = RGBColor(140, 140, 170); // texto secundario / ejes
const MALLA: RGBColor = RGBColor(95, 115, 185);  // malla 3D (alpha 0.33)
const ORO: RGBColor   = RGBColor(255, 200, 70);  // curva original / generatriz

fn gradiente(t: f64) -> HSLColor {               // plasma: violeta → magenta → naranja
    let h = (0.78 + 0.34 * t.clamp(0.0, 1.0)) % 1.0;
    HSLColor(h, 0.95, 0.58)
}
```

**Composición de cada cuadro (1120 × 630):**

- **Cabecera (78 px):** "Problema N · Nombre" en 30 px negritas + curva y superficie en 19 px atenuado.
- **Izquierda:** 3D con `build_cartesian_3d`, `pitch = 0.32`, `scale = 0.82`, la cámara da **media vuelta** (`yaw` de 0.55 a 0.55+π) en toda la animación. Ejes por el origen con su nombre, malla tenue, generatriz dorada, **plano de corte translúcido** (`color.mix(0.16)`) con borde.
- **Derecha arriba:** diagrama de fase 2D con aspecto 1:1.
- **Derecha abajo (145 px):** `eje = c` grande en el color del gradiente, ecuación, tipo de cónica, nota de simetría y **barra de progreso** de `c`.
- **Efecto neón** de la curva actual: tres capas → ancha `color.mix(0.22–0.25)` (9–10 px), media `color.mix(0.7–0.75)` (5 px), núcleo `WHITE.mix(0.95)` (2 px).
- **Curvas fantasma:** 13 valores fijos de `c` que se quedan pintados en 2D **y sobre la superficie 3D**, coloreados con `gradiente`.
- **Degenerada en un punto:** círculo translúcido de 11–12 px + punto blanco de 5 px.

**Animación:** 70 cuadros de barrido + 12 de pausa por inciso, 50 ms por cuadro. El último cuadro de cada inciso también se guarda como **PNG** (para la tarea y el README).

**Peso:** cada GIF sale de 10 a 18 MB. Si hace falta más ligero: bajar `ANCHO/ALTO` o `CUADROS_BARRIDO`.

**Texto:** la fuente es la `sans-serif` de Windows (Arial). Funcionan `²`, `√`, `±`, `−`, `→`, `≈`. **Evitar `⁴` y otros superíndices raros** (escribir `(y²)²`). Notas cortas (≤ ~65 caracteres) para que quepan.

---

## 🧮 Matemática ya resuelta (Tarea 7)

Regla: girar sobre X ⟹ `y² → y² + z²`; girar sobre Y ⟹ `x² → x² + z²`.

| # | Curva → eje | Superficie | Cortes ⟂ al eje |
|---|---|---|---|
| 1a | `x²/9 + y²/4 = 1` → X | `x²/9 + (y² + z²)/4 = 1`, elipsoide prolato | círculos, radio máx. 2, puntos en x = ±3 |
| 1b | `x²/9 + y²/4 = 1` → Y | `(x² + z²)/9 + y²/4 = 1`, elipsoide oblato | círculos, radio máx. 3, puntos en y = ±2 |
| 2a | `x²/4 − y²/4 = 1` → X | `x² − y² − z² = 4`, hiperboloide de dos hojas | vacío en −2 < x < 2, puntos en x = ±2 |
| 2b | `x²/4 − y²/4 = 1` → Y | `x² + z² − y² = 4`, hiperboloide de una hoja | nunca vacío, cintura radio 2 en y = 0 |
| 3 | `y = x²` → Y | `y = x² + z²`, paraboloide circular | radio √c, vacío si c < 0 |
| 4 | `x = y²` → X | `x = y² + z²`, paraboloide circular | radio √c, vacío si c < 0 |

## 🧮 Matemática ya resuelta (Tarea 6)

| # | Ecuación | θ | Forma canónica | Centro / vértice |
|---|---|---|---|---|
| 1 | `2x² + 4xy + 5y² + 4x + 16y + 2 = 0` | tan θ = 2 (63.43°) | elipse `X²/2 + Y²/12 = 1` | (1, −2) |
| 2 | `8x² + 8xy − 7y² + 36y + 36 = 0` | tan θ = 1/4 (14.04°) | hipérbola `Y²/9 − X²/8 = 1`, focos (−2, 6), (0, −2) | (−1, 2) |
| 3 | `4x² + 4y² − 8x − 16y − 5 = 0` | 0 (B = 0) | círculo r = 5/2 | (1, 2) |
| 4 | `3x² + 2xy + 2y² + 10x = 0` | tan θ = (√5 − 1)/2 (31.72°) | elipse `X²/(5 − √5) + Y²/(5 + √5) = 1` | (−2, 1) |
| 5 | `2x² − 3xy − 2y² + 3x + y = 0` | tan θ = 3 (71.57°) | hipérbola equilátera `Y² − X² = 14/125` | (−9/25, 13/25) |
| 6 | `x² + 2xy + y² − 4x + y − 2 = 0` | 45° | parábola `X² = −(5/(2√2)) Y`, foco (7/40, 23/40), directriz y = x + 33/20 | (−11/80, 71/80) |

## 🧮 Matemática ya resuelta (Parcial 3)

| # | Curva → eje | Superficie | Cortes animados |
|---|---|---|---|
| 1 | `y² = 4x` → Y | `(y²)² = 16(x² + z²)` (⚠️ 4º grado, no paraboloide común) | `y = c` círculos r = c²/4; `z = c` curvas cuárticas |
| 2 | `5(z−1) = 3y` → Y | `25(x² + z²) = (5 + 3y)²`, vértice y = −5/3 | `y = c` círculos; `z = c` hipérbolas verticales, rectas en c = 0 |
| 3 | `x²/4 + (y−2)²/16 = 1` → Y | `(x² + z²)/4 + (y−2)²/16 = 1` | `y = c` círculos, polos y = −2, 6; `z = c` elipses de igual excentricidad √3/2 |
| 4 | `(z−1)²/4 − x²/9 = 1` → Z | `(z−1)²/4 − (x² + y²)/9 = 1` (dos hojas) | `x = c` hipérbolas siempre; `z = c` círculos, vacío en −1 < z < 3 |
| 5 | Silla `x²/4 − y − z²/16 = 0` | `y = x²/4 − z²/16` | `y = c` hipérbolas que se invierten en c = 0; `x = c` parábolas ↓; `z = c` parábolas ↑ |

> **Pendiente:** preguntar al profesor si en el Problema 1 el eje era el **X** (entonces sí sale el paraboloide `y² + z² = 4x`).

---

## ✅ Convenciones del repositorio

- **Ejercicio nuevo:** desde la carpeta principal
  ```
  cargo new nombre_del_ejercicio --vcs none
  ```
  (`--vcs none` evita el `.git` escondido que rompe `git add .`).
- **Nombres:** minúsculas con guion bajo, sin acentos ni ñ, sin empezar con número. El `name` del `Cargo.toml` del ejercicio debe coincidir con la carpeta.
- **Workspace:** agregar el ejercicio a `members` del `Cargo.toml` principal. El principal **nunca** lleva `[package]`.
- **Dependencias:** en el `Cargo.toml` **del ejercicio**, cada cosa en su línea: `plotters = "0.3"`.
- **Ejecutar:** entrar a la carpeta del ejercicio (**no a `src`**) y `cargo run --release`.
- **Resultados:** en `salida/` dentro del ejercicio. Las imágenes finales **sí** se suben (para la galería). Pruebas con prefijo `prueba_` se ignoran.
- **Documentación:** cada ejercicio grande tiene su `README.md` con: qué hace, cómo ejecutarlo, la deducción matemática, tablas por valor de `c` (degeneraciones, vacío, simetrías) y la galería. El README principal lleva una fila en la tabla de ejercicios y, si es espectacular, un lugar en la galería.
- **Matemática en Markdown de GitHub:** usar `$...$` y `$$...$$`. Dentro de tablas usar `\lvert c \rvert` en vez de `|c|`.
- **Antes de subir:** `cargo fmt` y `cargo clippy` sin advertencias.
- **Subir a GitHub:**
  ```
  git add .
  git commit -m "Mensaje claro de qué cambió"
  git push
  ```

---

## 🆘 Errores que ya me pasaron (y su solución)

| Error | Causa | Solución |
|---|---|---|
| `two packages named X in this workspace` | Copié el `Cargo.toml` de otro ejercicio con el mismo `name` | Cambiar `name` en el `Cargo.toml` del ejercicio |
| `no targets specified in the manifest` | El `Cargo.toml` principal tenía `[package]` | El principal solo lleva `[workspace]` |
| `does not have a commit checked out` / `unable to index file` | `cargo new` creó un `.git` dentro del ejercicio | `Remove-Item -Recurse -Force ejercicio\.git` y repetir `git add .` |
| Imágenes en `src/salida` | Ejecuté desde `src` | Ejecutar desde la carpeta del ejercicio |
| `gitignore` sin punto al descargar | Windows quitó el punto | Renombrar a `.gitignore` en VSCode |
| `LF will be replaced by CRLF` | Aviso normal de Windows | Ignorar |
| `adding embedded git repository: tarea6_animacion` | Apareció un `.git` escondido dentro del ejercicio (probablemente el botón **Initialize Repository** de VSCode), con un commit propio | `git rm --cached tarea6_animacion`, `Remove-Item -Recurse -Force tarea6_animacion\.git`, `git add .` |

---

## 🛠️ Notas técnicas para el asistente

- **Compilar y probar antes de entregar.** Si el entorno del asistente no tiene internet para descargar crates, se puede pedir acceso a `C:\Users\matma\.cargo\registry`, empaquetar `cache` e `index` en un `.tar` dentro de `target/` (lo ignora Git y lo borra `cargo clean`), copiarlo a `~/.cargo/registry` y compilar con `cargo build --offline`.
- **En Linux, plotters con `ttf` necesita fontconfig/freetype** (que no están en el caché de Windows). Para probar sin fuentes: compilar con `default-features = false` y `features = ["bitmap_backend", "bitmap_gif", "bitmap_encoder", "all_elements", "all_series"]`, y envolver el backend en un `SinTexto` que cambie `draw_text` por cajitas. **Nunca** dejar ese truco en el código del usuario: su `Cargo.toml` queda con `plotters = "0.3"`.
- **Vista previa con texto real en Linux:** un backend envoltorio que en `draw_text` **registra** (texto, posición, tamaño, color, negritas, ancla) en JSON, y luego Python/PIL pinta los textos con **Liberation Sans** (mismas métricas que Arial). Así se revisa el diseño tal como sale en Windows. Se arma el GIF de prueba con ffmpeg. Todo fuera del código del usuario.
- El motor es **genérico sobre el backend** (`dibujar_cuadro<DB: DrawingBackend>` con `DB::ErrorType: 'static`), así se reutiliza para GIF y PNG.
- Hay un archivo temporal `target/tmp_registry.tar` (28 MB) de la prueba anterior; se borra con `cargo clean`.

---

## 📋 Pendientes e ideas

- [ ] Confirmar con el profesor el eje de rotación del Problema 1.
- [ ] Agregar `.qodo/` al `.gitignore` (es la carpeta de la extensión Qodo; hoy no se sube solo porque está vacía).
- [ ] `parcial3_visualizer`: su `Cargo.toml` dice `name = "elipsoide_fase"`; renombrar a `parcial3_visualizer` para que coincida con la carpeta, y mover sus PNG de `src/` a la carpeta del ejercicio.
- [ ] `conica_animacion` y `conica_visualizer` todavía tienen `Cargo.lock` y `target/` internos que sobran (el workspace usa los de la carpeta principal); se pueden borrar.
- [x] Tarea 6: GIF generados y subidos (commit `Agrego tarea6_animacion...`).
- [ ] Tarea 7: ejecutar `cargo run --release` en `tarea7_animacion`, revisar los GIF y subirlos.
- [ ] Ideas de animaciones futuras con el mismo estilo:
  - ~~Rotación de ejes: ver cómo desaparece el término `Bxy` al girar.~~ ✅ `tarea6_animacion`
  - Familias de cónicas confocales.
  - Hiperboloide de **una** hoja y sus generatrices rectas (superficie reglada).
  - Superficies cuádricas generales `Ax² + By² + Cz² + ... = 0` clasificadas por sus cortes.
  - Coordenadas cilíndricas y esféricas.
