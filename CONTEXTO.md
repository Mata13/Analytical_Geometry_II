# 🧭 CONTEXTO DEL PROYECTO · Geometría Analítica II en Rust

> **¿Para qué es este archivo?** Para empezar una conversación nueva con Claude (o cualquier asistente) sin perder el avance.
> Adjunto este archivo al primer mensaje y pego el prompt de abajo. Así el asistente sabe qué hay, cómo está hecho y cómo quiero que me ayude.
>
> **Última actualización:** 4 de diciembre de 2026 (Parcial 1 animado: `parcial1_animacion`, motor de álgebra lineal con pizarra)

---

## 🚀 Cómo pedir una animación nueva (examen, tarea o parcial)

**Qué adjunto:**
1. ✅ El **PDF del examen o tarea**: es lo único indispensable.
2. ✅ Este `CONTEXTO.md`. El asistente también lo puede leer directo de mi carpeta, pero adjuntarlo no estorba.
3. ❌ **No** hace falta pegar código. Las dos veces que pegué una "base" en `.txt`, llegó **cortada a la mitad** y no sirvió. El asistente lee el código de mi carpeta.

**Qué escribo** (copio, pego y relleno los `[...]`):

```text
Hola. Te adjunto CONTEXTO.md con todo el avance de mi repositorio de Geometría
Analítica II en Rust y el PDF de [mi examen parcial 01 / la tarea N].
Léelo completo antes de responder y sigue sus reglas de estilo, de código y de
explicación.

Hoy quiero: una animación brutal y hermosa de [todos los problemas / el
problema N] del PDF, con el mismo nivel que tarea6_animacion y tarea7_animacion.

[Opcional: lo que más quiero que se vea, p. ej. "que se vea cómo se mueve el
foco cuando cambia la excentricidad" o "que se note por qué es una hipérbola".]
[Opcional: si ya resolví el examen a mano y quiero que lo compare con mis
respuestas, lo digo aquí y adjunto la foto.]

Mi carpeta del curso está en:
C:\Users\matma\Documents\Developer\Courses\Analytical_Geometry_II
```

**Qué va a pasar** (para saber qué esperar):
1. Me pide acceso a la carpeta del curso: acepto.
2. Resuelve los problemas a mano y me manda una **vista previa** (GIF) en el chat.
3. Escribe el ejercicio nuevo directo en mi carpeta (`parcial1_animacion`, `tarea8_animacion`...), con su README, y actualiza el README principal y este CONTEXTO.
4. Yo lo corro en VSCode (`cd nombre_del_ejercicio` y `cargo run --release`), reviso los GIF y lo subo (`git add .`, `git commit -m "..."`, `git push`).

---

## 👤 Sobre mí y cómo quiero que me ayuden

- **Idioma:** español (México).
- **Nivel de explicación:** paso a paso, "como si fuera un bebé". Cada paso numerado, diciendo **dónde** dar clic y **qué** escribir.
- **Sistema:** Windows, VSCode, terminal **PowerShell** (`pwsh`). Los comandos deben ser de PowerShell (por ejemplo `Remove-Item -Recurse -Force`, no `rm -rf`).
- **Repositorio en GitHub:** `https://github.com/Mata13/Analytical_Geometry_II` (rama **`master`**).
- **Me gusta:** visualizaciones "brutales y hermosas", tema oscuro, efectos neón, gradientes, que se vea la matemática y no solo el dibujo.
- **Quiero aprender:** que me expliquen **por qué** pasa un error, no solo cómo arreglarlo.
- **Cuando entrego código:** que esté **compilado y probado** antes de dármelo, y documentado con `///` y `//` explicando la matemática.
- **Al terminar:** que me diga cómo correrlo en VSCode y cómo subirlo, paso a paso. Me gusta ver una **vista previa** en el chat antes de correrlo yo.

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
├── tarea7_animacion/       ← Ej. 6: ⭐ superficies de revolución de la Tarea 7 (la superficie "nace")
│   ├── README.md           ← por qué y² → y² + z², solución de los 4 problemas + galería
│   ├── src/                ← módulos (ver abajo), 7 pruebas con `cargo test`
│   └── salida/             ← problemaN.gif y problemaN_F.png (N = 1a, 1b, 2a, 2b, 3, 4; F = 1..3)
├── parcial1_animacion/     ← Ej. 7: ⭐ los 6 problemas del Parcial 1 (10 incisos) con pizarra
│   ├── README.md           ← solución completa de los 6 problemas + galería
│   ├── src/                ← problemas/ (matemática + textos) y dibujo/ (un dibujo por problema), 42 pruebas
│   └── salida/             ← problemaID.gif y problemaID_F.png (ID = 1i, 1ii, 2a, 2b, 3, 4a, 4b, 5a, 5b, 6)
│
└── herramientas/
    └── vista_previa/       ← NO es ejercicio: con esto el asistente revisa los cuadros con texto real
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
    "parcial1_animacion",
]
resolver = "2"
```

**Dependencia de todos los ejercicios:** `plotters = "0.3"` (versión 0.3.7 en el `Cargo.lock`).

**Commits en `master`** (todo subido a GitHub):
1. `Primer commit: ejercicios de Geometría Analítica II en Rust`
2. `Actualizo README con el Parcial 3 y la nota de cargo new`
3. `Agrego tarea6_animacion: rotación y traslación de ejes`
4. `Agrego tarea7`
5. `Actualiza el CONTEXTO y agregamos herramienta de vista previa`
6. *(pendiente de subir)* `Agrego parcial1_animacion: los 6 problemas del Parcial 1`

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

## 📝 El motor de álgebra lineal: `parcial1_animacion/src/`

Para vectores, determinantes, rectas, planos y matrices de R² y R³ (y cónicas sencillas, reusando `conica.rs`). La novedad es la **pizarra**: la cuenta del problema se escribe renglón por renglón, con matrices y determinantes.

| Archivo | Para qué |
|---|---|
| `problemas/mod.rs` | `enum Escena` (una variante por tipo de problema) y `escenas()` con los 10 IDs. La macro `en_cada!` reparte `fases()`, `cabecera()`, `pizarra(est)` e `info(est)` |
| `problemas/*.rs` | Un archivo por problema: datos (`examen()`), matemática, fases, textos y pruebas (a mano + una **independiente**) |
| `dibujo/*.rs` | Un dibujo por problema, con el mismo nombre (`plano3d.rs` es el del Problema 3) |
| `dibujo/lienzo.rs` | Plano 2D: `marco` (título) + `nuevo` (aspecto 1:1), y ayudantes que recortan: `recta`, `recta_neon`, `punteado`, `curva`, `flecha_crece`, `punto`, `angulo_recto`, `arco`, `circulo` |
| `dibujo/espacio.rs` | 3D con z arriba (`a3`), `caras` ordenadas por profundidad, `flecha_crece`, `punto` |
| `dibujo/mod.rs` | Cuadro: cabecera, **pizarra** (`Renglon` con `.texto/.fuerte/.matriz(x, ...)`), panel con barra; `neon`, `flecha` (punta calculada en pixeles: sirve en 2D y 3D), `brillo`, `etiqueta` |
| `guion.rs` | Genérico: `fase(nombre, cuadros)`, `plan(&fases)`; en el cuadro, `est.t(f)` (0 antes, suave durante, 1 después) y `est.tramo(f, a, b)` para encadenar cosas dentro de una fase |
| `formato.rs` | `fraccion(n, d)` reducida, `exacto(v)` (escribe $3\sqrt3/2$, $\sqrt{13}/2$ si $v^2$ es fracción), `con_raiz3(v)` ($2 - 3\sqrt3$), `lineal(&[(c, "x"), ...])`, `menos("x", h)` |
| `algebra.rs` | `det2`, `det3`, `cruz`, `rotacion(θ)`, `reflexion(u)` (sin calcular α), `hacia(M, s)` = $(1-s)I + sM$, `plano_en_caja` |

**Trucos aprendidos:**
- `ChartBuilder::on(&area)` presta el área: no se puede regresar una gráfica construida sobre un área local. Por eso `lienzo::marco` regresa el área y `lienzo::nuevo(&cuerpo, ...)` se llama en la función que dibuja.
- Composición de elementos en pixeles: `EmptyElement::at(p) + Polygon::new(vec![(0, 0), (dx, dy), ...], estilo)` (así se hacen las puntas de flecha).
- **Cámara en 3D:** si un vector importante apunta casi a lo largo de x, con `yaw ≈ π/2` se ve de punta. Revisar la cámara en los cuadros clave, no solo al final; en el Problema 3 la cámara se mueve **por fases** (`yaw = 1.0 + 0.3·t(0) + 1.4·t(1) + 1.2·t(2)`).
- La pizarra usa posiciones x **fijas** y columnas de ancho fijo (no mide textos): sale igual en Windows que en la vista previa.
- Glifos: evitar `⇔`, `n̂` (acento combinado) y subíndices `₀`; usar "si y solo si", `n/|n|`, `P0`. `ª`, `×`, `√`, `π`, `θ`, `φ`, `α` sí funcionan.
- "Negro" sobre fondo oscuro: núcleo negro con halo claro (`HALO_NEGRO`), el "neón invertido" del Problema 6.

---

## 🎬 Receta del asistente: de un PDF a una animación brutal

Esto es lo que funcionó en la Tarea 6 y la Tarea 7. Seguirlo en orden.

1. **Leer** el PDF completo y este CONTEXTO. Revisar el estado real de la carpeta (los archivos y `git log`): pudo cambiar desde la última vez.
2. **Resolver a mano** cada problema (ecuación, tipo, puntos notables, casos especiales) y comprobarlo con un script rápido **antes** de escribir Rust.
3. **Elegir el motor:**

   | El problema es... | Motor a copiar o extender |
   |---|---|
   | Cónicas en 2D: ecuación general, rotación/traslación, focos, directriz, excentricidad | `tarea6_animacion` (o `conica_animacion` para variar e) |
   | Una curva que gira alrededor de un eje | `tarea7_animacion` |
   | Una superficie `F(x, y, z) = 0` cualquiera, estudiada por cortes | `parcial3_animacion` (marching squares) |
   | Vectores, determinantes, rectas, planos, matrices 2×2 (rotación, reflexión) | `parcial1_animacion` (pizarra + `lienzo`/`espacio`) |
   | Algo nuevo | Ejercicio nuevo que copie el **sistema visual** |

4. **Ejercicio nuevo** con nombre `parcial1_animacion`, `tarea8_animacion`, etc. Un archivo por tarea (`problemas`/`superficies`, la matemática, `guion`, `escena`, `texto`, `formato`, `estilo`, `dibujo/`).
5. **La animación debe enseñar el porqué**, no solo dibujar el resultado. Se cuenta en fases (Tarea 6: girar → trasladar → puntos notables → la definición se cumple; Tarea 7: la curva → la superficie nace → cortes). Los números en pantalla se calculan en vivo, nunca se escriben a mano.
6. **Pruebas contra la matemática real:** valores resueltos a mano y, sobre todo, una prueba **independiente** (Tarea 7: girar la curva *sin* usar la ecuación deducida y comprobar que los puntos la cumplen). Si algo no cuadra, el programa debe **tronar con un mensaje**, no dibujar algo falso.
7. **Compilar y revisar:** `cargo test`, `cargo clippy --all-targets` y `cargo fmt --check` sin nada; vista previa con texto real (`herramientas/vista_previa`); revisar los cuadros finales de cada fase **mirándolos** y corregir textos encimados, cortados o glifos que no existen. Mandar un GIF de vista previa en el chat.
8. **Documentar:** README del ejercicio (qué hace, cómo correrlo, la deducción, una tabla por problema, galería), una fila en el README principal (y la galería si lo merece), `members` en el `Cargo.toml` principal, y este CONTEXTO.
9. **Escribir en la carpeta** cuidando no pisar cambios míos (comparar la fecha de modificación) y **verificar** que lo escrito es idéntico (md5).
10. **Cerrar** explicándome cómo correrlo en VSCode y cómo subirlo, paso a paso.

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

## 🧮 Matemática ya resuelta (Parcial 1)

| # | Problema | Resultado |
|---|---|---|
| 1i | Área, lados `(−5, 1)`, `(4, 8)` | `det = −44`, área **44** |
| 1ii | Volumen, aristas `−2i, j, 3k` ("artistas" en el PDF) | `u · (v × w) = −6`, volumen **6** |
| 2a | Por `(3, −1)` ortogonal a `(2, 1)` | `(x, y) = (3, −1) + t(−1, 2)`; `x = 3 − t, y = −1 + 2t`; **`2x + y − 5 = 0`** |
| 2b | Por `(4, 5)` paralela a `(−3, 4)` | `(x, y) = (4, 5) + t(−3, 4)`; `x = 4 − 3t, y = 5 + 4t`; **`4x + 3y − 31 = 0`** |
| 3 | Plano por `A(−1, 2, 4)`, `B(0, 1, −5)`, `C(0, −2, 3)` | `n = AB × AC = (−35, −8, −3)`; **`35x + 8y + 3z + 7 = 0`**; Hesse: dividir entre `−√1298`, `p = 7/√1298 ≈ 0.194` |
| 4a | `R(5, 3) = (−3, 5)` | `θ = 90°`, **`R = [[0, −1], [1, 0]]`** |
| 4b | `V(−4, 5) = (5, 4)` | espejo `u = v + w = (1, 9)`: **`y = 9x`**; **`V = (1/41)[[−40, 9], [9, 40]]`** |
| 5a | `4x² + 2y² − 16x + 8y − 11 = 0` | centro `(2, −2)`, **`X²/(35/4) + Y²/(35/2) = 1`** (elipse vertical) |
| 5b | `3x² − 5y² − 12x + 10y − 1 = 0` | centro `(2, 1)`, **`X²/(8/3) − Y²/(8/5) = 1`** (hipérbola horizontal) |
| 6 | Rotar `π/3` la curva `x²/9 − y²/4 = 1` | **`23x² − 26√3 xy − 3y² + 144 = 0`**; vértices `±(3/2, 3√3/2)`, focos `±(√13/2, √39/2)`, asíntotas `(2 − 3√3)x + (3 + 2√3)y = 0` y `(2 + 3√3)x + (2√3 − 3)y = 0` |

> **Interpretaciones elegidas** (el PDF no lo dice): en el 6 gira la **curva** 60° en contra del reloj (si giraran los ejes, el término sería `+26√3 x'y'`); en el 3 "ecuación normal" se dio en sus dos sentidos (punto-normal y forma de Hesse).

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
- **En Linux, plotters con `ttf` necesita fontconfig/freetype** (que no están en el caché de Windows), así que el programa real truena al escribir texto. Para probar: una **copia** del ejercicio con `default-features = false` y `features = ["bitmap_backend", "bitmap_gif", "bitmap_encoder", "all_elements", "all_series"]`; con ella corren `cargo test` y `cargo clippy`. **Nunca** dejar ese cambio en el código del usuario: su `Cargo.toml` queda con `plotters = "0.3"`.
- **Vista previa del Parcial 1:** el mismo `main_ejemplo.rs` con los `#[path]` de `parcial1_animacion` (algebra, conica, dibujo/mod, estilo, formato, guion, notables, problemas/mod, recorte, texto) y la escena con `problemas::escenas().iter().find(|(i, _)| i == id)` y `guion::plan(&esc.fases())`.
- **Vista previa con texto real:** usar `herramientas/vista_previa/` (backend `Registro` + `superponer_texto.py` con Liberation Sans, que mide igual que Arial + ffmpeg). Su README tiene la receta completa. Ya se verificó que da el mismo resultado que el arnés original de la Tarea 7.
- **Leer la carpeta del usuario sin romper Git:** `git --no-optional-locks status` / `log` (sin eso Git intenta crear `index.lock`, y en la carpeta conectada no se pueden borrar archivos). Para escribir, `device_commit_files` con `expectedMtimeMs` del archivo recién leído.
- El motor es **genérico sobre el backend** (`dibujar_cuadro<DB: DrawingBackend>` con `DB::ErrorType: 'static`), así se reutiliza para GIF y PNG.
- `target/tmp_registry.tar` (28 MB) es el `~/.cargo/registry` empacado: el asistente lo usa para compilar sin internet. Git lo ignora. **Mejor no borrarlo** (si `cargo clean` lo borra, se vuelve a crear pidiendo acceso a `C:\Users\matma\.cargo\registry`).

---

## 📋 Pendientes e ideas

- [ ] Confirmar con el profesor el eje de rotación del Problema 1.
- [ ] Agregar `.qodo/` al `.gitignore` (es la carpeta de la extensión Qodo; hoy no se sube solo porque está vacía).
- [ ] `parcial3_visualizer`: su `Cargo.toml` dice `name = "elipsoide_fase"`; renombrar a `parcial3_visualizer` para que coincida con la carpeta, y mover sus PNG de `src/` a la carpeta del ejercicio.
- [ ] `conica_animacion` y `conica_visualizer` todavía tienen `Cargo.lock` y `target/` internos que sobran (el workspace usa los de la carpeta principal); se pueden borrar.
- [x] Tarea 6: GIF generados y subidos (commit `Agrego tarea6_animacion...`).
- [x] Tarea 7: GIF generados y subidos (commit `Agrego tarea7`).
- [x] Parcial 1: `parcial1_animacion` escrito y probado (falta correrlo en Windows y subirlo).
- [ ] Confirmar con el profesor el Problema 6 del Parcial 1: ¿gira la curva (lo animado) o los ejes?
- [ ] Ideas de animaciones futuras con el mismo estilo:
  - ~~Rotación de ejes: ver cómo desaparece el término `Bxy` al girar.~~ ✅ `tarea6_animacion`
  - Familias de cónicas confocales.
  - Hiperboloide de **una** hoja y sus generatrices rectas (superficie reglada).
  - Superficies cuádricas generales `Ax² + By² + Cz² + ... = 0` clasificadas por sus cortes.
  - Coordenadas cilíndricas y esféricas.
