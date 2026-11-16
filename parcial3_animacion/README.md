# 🌀 Parcial 3 · Superficies de revolución y sus diagramas de fase

Animaciones en Rust 🦀 que **resuelven y visualizan** los 5 problemas de la tarea-examen del 3er parcial de Geometría Analítica II.

Cada animación muestra al mismo tiempo:

- **🧊 A la izquierda:** la superficie en 3D girando, con la curva original en **dorado** y un **plano de corte** que la recorre. Cada corte se queda pintado sobre la superficie.
- **📈 A la derecha:** el **diagrama de fase**, o sea la familia de curvas de nivel que deja el plano, coloreadas de violeta a naranja según el valor de *c*.
- **📝 Abajo:** el valor de *c*, la ecuación del corte, **qué cónica es**, cuándo **degenera** y qué **simetrías** tiene.

![Problema 5 · Silla de montar](salida/problema5.gif)

---

## 📑 Índice

1. [Cómo ejecutarlo](#️-cómo-ejecutarlo)
2. [Qué genera](#-qué-genera)
3. [Problema 1 · Parábola girando alrededor de Y](#problema-1--parábola-girando-alrededor-del-eje-y)
4. [Problema 2 · Cono](#problema-2--cono)
5. [Problema 3 · Elipsoide](#problema-3--elipsoide-de-revolución)
6. [Problema 4 · Hiperboloide de dos hojas](#problema-4--hiperboloide-de-dos-hojas)
7. [Problema 5 · Silla de montar](#problema-5--silla-de-montar)
8. [Cómo funciona el código](#-cómo-funciona-el-código)
9. [Personalizar](#️-personalizar)

---

## ▶️ Cómo ejecutarlo

1. En la terminal de VSCode, entro a **esta** carpeta (no a `src`):
   ```
   cd parcial3_animacion
   ```
2. Lo ejecuto:
   ```
   cargo run --release
   ```
3. Los resultados aparecen en la carpeta **`salida`**.

Para generar solo algunos problemas, pongo sus números al final:

```
cargo run --release -- 5
cargo run --release -- 2 4
```

> ⚠️ **Importante:** la carpeta `salida` se crea donde estoy parado en la terminal. Si ejecuto desde `src`, los resultados quedan en `src/salida` y las imágenes de este README no se ven.

> 💡 Tarda menos de un minuto en hacer los 5 problemas. `--release` es necesario: sin él es mucho más lento.

---

## 📦 Qué genera

| Archivo | Qué es |
|---|---|
| `salida/problemaN.gif` | Animación completa del problema N (todos sus incisos seguidos) |
| `salida/problemaN_b.png` | Diagrama de fase final del inciso b (todas las curvas juntas) |
| `salida/problemaN_c.png` | Diagrama de fase final del inciso c |
| `salida/problema5_a-b.png` | Cortes y = c, con las curvas trazadas en 3D |
| `salida/problema5_c-d.png` | Cortes x = c, con las curvas trazadas en 3D |
| `salida/problema5_e-f.png` | Cortes z = c, con las curvas trazadas en 3D |

**Simbología en las imágenes:**

| Elemento | Significado |
|---|---|
| Línea **dorada** | La curva original que se hace girar (generatriz) |
| Malla azul | La superficie |
| Plano translúcido | El plano de corte actual |
| Curva **blanca con brillo** | El corte actual |
| Curvas violeta → naranja | Cortes anteriores (violeta = *c* chico, naranja = *c* grande) |
| Punto blanco | La cónica degeneró en un solo punto |

---

## Problema 1 · Parábola girando alrededor del eje Y

**Curva:** $y^2 = 4x$ &nbsp;&nbsp; **Eje de rotación:** Y

![Problema 1](salida/problema1.gif)

### a) Ecuación de la superficie

Un punto de la parábola a la altura $y$ está a una distancia $x = \dfrac{y^2}{4}$ del eje Y. Al girar, esa distancia es el radio $\sqrt{x^2 + z^2}$:

$$
\sqrt{x^2 + z^2} = \frac{y^2}{4} \quad\Longrightarrow\quad \boxed{\,y^4 = 16\,(x^2 + z^2)\,}
$$

> ⚠️ **Ojo:** el eje Y **no** es el eje de la parábola (su eje es el X), así que la superficie **no es un paraboloide común**: es de 4º grado. Si se girara alrededor del eje X, sí saldría el paraboloide $y^2 + z^2 = 4x$.

### b) Cortes $y = c$

$$
x^2 + z^2 = \frac{c^4}{16} \qquad \text{circunferencias de radio } r = \frac{c^2}{4}
$$

| Valor de *c* | Corte |
|---|---|
| $c = 0$ | Degenerada: un punto (el origen) |
| $c \neq 0$ | Circunferencia; crece como $c^2$ |

**Simetría:** $c$ y $-c$ dan el mismo círculo (simetría respecto al plano $y = 0$).

![Problema 1 inciso b](salida/problema1_b.png)

### c) Cortes $z = c$

$$
y^4 = 16\,(x^2 + c^2)
$$

| Valor de *c* | Corte |
|---|---|
| $c = 0$ | Las dos parábolas $y^2 = 4x$ y $y^2 = -4x$, unidas en el origen con un pico |
| $c \neq 0$ | Curva de 4º grado con dos ramas $y = \pm 2\,(x^2 + c^2)^{1/4}$; vértices en $y = \pm 2\sqrt{\lvert c\rvert}$ |

Al crecer $|c|$ las ramas se separan del origen. Lejos del eje se parecen a $y^2 = 4|x|$.

![Problema 1 inciso c](salida/problema1_c.png)

---

## Problema 2 · Cono

**Recta:** $5(z - 1) = 3y$ &nbsp;&nbsp; **Eje de rotación:** Y

![Problema 2](salida/problema2.gif)

### a) Ecuación del cono

La recta es $z = 1 + \dfrac{3y}{5}$ y su distancia al eje Y es $|z|$. Al girar:

$$
x^2 + z^2 = \left(1 + \frac{3y}{5}\right)^2 \quad\Longrightarrow\quad \boxed{\,25\,(x^2 + z^2) = (5 + 3y)^2\,}
$$

**Vértice:** donde la recta corta al eje Y, en $y = -\dfrac{5}{3}$.

### b) Cortes $y = c$

$$
x^2 + z^2 = \left(1 + \frac{3c}{5}\right)^2 \qquad \text{circunferencias de radio } r = \left|1 + \tfrac{3c}{5}\right|
$$

| Valor de *c* | Corte |
|---|---|
| $c = -\tfrac{5}{3}$ | Degenerada: un punto (el vértice) |
| $c \neq -\tfrac{5}{3}$ | Circunferencia; el radio crece **linealmente** al alejarse del vértice |

![Problema 2 inciso b](salida/problema2_b.png)

### c) Cortes $z = c$

$$
(5 + 3y)^2 - 25x^2 = 25c^2
\quad\Longrightarrow\quad
\frac{\left(y + \frac{5}{3}\right)^2}{\left(\frac{5c}{3}\right)^2} - \frac{x^2}{c^2} = 1
$$

| Valor de *c* | Corte |
|---|---|
| $c = 0$ | Degenerada: **dos rectas** $y = \dfrac{-5 \pm 5x}{3}$ que se cruzan en el vértice |
| $c \neq 0$ | **Hipérbola** de eje focal vertical, centro $\left(0, -\tfrac{5}{3}\right)$ |

**Simetría:** $c$ y $-c$ dan la misma hipérbola. Todas comparten las asíntotas (las dos rectas de $c = 0$).

![Problema 2 inciso c](salida/problema2_c.png)

---

## Problema 3 · Elipsoide de revolución

**Elipse:** $\dfrac{x^2}{4} + \dfrac{(y-2)^2}{16} = 1$ &nbsp;&nbsp; **Eje de rotación:** Y

![Problema 3](salida/problema3.gif)

### a) Ecuación del elipsoide

Se cambia $x^2$ por $x^2 + z^2$ (la distancia al eje Y):

$$
\boxed{\,\frac{x^2 + z^2}{4} + \frac{(y - 2)^2}{16} = 1\,}
$$

Centro $(0, 2, 0)$, semiejes $2$ (en x y z) y $4$ (en y): es un elipsoide **alargado**.

### b) Cortes $y = c$

$$
x^2 + z^2 = 4 - \frac{(c - 2)^2}{4}
$$

| Valor de *c* | Corte |
|---|---|
| $-2 < c < 6$ | Circunferencia; radio máximo $2$ en el ecuador $y = 2$ |
| $c = -2$ o $c = 6$ | Degenerada: un punto (los polos) |
| $c < -2$ o $c > 6$ | Vacío |

**Simetría:** respecto al plano $y = 2$.

![Problema 3 inciso b](salida/problema3_b.png)

### c) Cortes $z = c$

$$
\frac{x^2}{4} + \frac{(y - 2)^2}{16} = 1 - \frac{c^2}{4}
$$

| Valor de *c* | Corte |
|---|---|
| $\lvert c\rvert < 2$ | **Elipse** de centro $(0, 2)$; semiejes $2\sqrt{k}$ y $4\sqrt{k}$, con $k = 1 - \tfrac{c^2}{4}$ |
| $\lvert c\rvert = 2$ | Degenerada: un punto $(0, 2)$ |
| $\lvert c\rvert > 2$ | Vacío |

Todas las elipses tienen **la misma forma** (excentricidad $\tfrac{\sqrt{3}}{2}$); solo cambian de tamaño.

![Problema 3 inciso c](salida/problema3_c.png)

---

## Problema 4 · Hiperboloide de dos hojas

**Hipérbola:** $\dfrac{(z-1)^2}{4} - \dfrac{x^2}{9} = 1$ &nbsp;&nbsp; **Eje de rotación:** Z

![Problema 4](salida/problema4.gif)

### a) Ecuación del hiperboloide

Se cambia $x^2$ por $x^2 + y^2$ (la distancia al eje Z):

$$
\boxed{\,\frac{(z - 1)^2}{4} - \frac{x^2 + y^2}{9} = 1\,}
$$

Dos hojas con vértices en $z = 3$ y $z = -1$.

### b) Cortes $x = c$

$$
\frac{(z - 1)^2}{4} - \frac{y^2}{9} = 1 + \frac{c^2}{9}
$$

- **Siempre** es una **hipérbola** de eje focal vertical, para todo $c$.
- Sus vértices están en $z = 1 \pm 2\sqrt{1 + \tfrac{c^2}{9}}$ y se alejan al crecer $|c|$.
- Todas comparten las asíntotas $z - 1 = \pm \tfrac{2}{3}\,y$.

**Simetría:** respecto a $y = 0$ y a $z = 1$. Además, $x = c$ y $x = -c$ dan la misma curva.

![Problema 4 inciso b](salida/problema4_b.png)

### c) Cortes $z = c$

$$
x^2 + y^2 = 9\left(\frac{(c - 1)^2}{4} - 1\right)
$$

| Valor de *c* | Corte |
|---|---|
| $c < -1$ o $c > 3$ | **Circunferencia** de radio $\tfrac{3}{2}\sqrt{(c - 1)^2 - 4}$ |
| $c = -1$ o $c = 3$ | Degenerada: un punto (los vértices) |
| $-1 < c < 3$ | **Vacío**: el plano pasa entre las dos hojas |

**Simetría:** respecto al plano $z = 1$; $z = c$ y $z = 2 - c$ dan el mismo círculo.

![Problema 4 inciso c](salida/problema4_c.png)

---

## Problema 5 · Silla de montar

**Superficie:** $\dfrac{x^2}{4} - y - \dfrac{z^2}{16} = 0 \quad\Longleftrightarrow\quad y = \dfrac{x^2}{4} - \dfrac{z^2}{16}$

Es un **paraboloide hiperbólico**, con punto silla en el origen.

![Problema 5](salida/problema5.gif)

### a) y b) Cortes $y = c$

$$
\frac{x^2}{4} - \frac{z^2}{16} = c
$$

| Valor de *c* | Corte | Extensión |
|---|---|---|
| $c > 0$ | **Hipérbola** que abre en dirección **X**; vértices $x = \pm 2\sqrt{c}$ | $\lvert x\rvert \ge 2\sqrt{c}$, $z$ libre |
| $c = 0$ | Degenerada: **dos rectas** $z = \pm 2x$ | Todo el plano |
| $c < 0$ | **Hipérbola invertida**, abre en dirección **Z**; vértices $z = \pm 4\sqrt{\lvert c\rvert}$ | $\lvert z\rvert \ge 4\sqrt{\lvert c\rvert}$, $x$ libre |

**Lo importante:** al pasar $c$ por $0$, la hipérbola se aplasta en sus asíntotas $z = \pm 2x$ y luego **cambia su eje focal** de X a Z. Todas las hipérbolas comparten esas mismas asíntotas.

![Problema 5 incisos a y b](salida/problema5_a-b.png)

### c) y d) Cortes $x = c$

$$
y = \frac{c^2}{4} - \frac{z^2}{16} \quad\Longleftrightarrow\quad z^2 = -16\left(y - \frac{c^2}{4}\right)
$$

- **Parábolas que abren hacia abajo**, con vértice $(z, y) = \left(0, \tfrac{c^2}{4}\right)$.
- Todas son **iguales** (mismo parámetro: $4p = 16$, es decir $p = 4$); solo **suben** al crecer $|c|$.
- Nunca degeneran.

**Simetría:** $x = c$ y $x = -c$ dan la misma parábola.

![Problema 5 incisos c y d](salida/problema5_c-d.png)

### e) y f) Cortes $z = c$

$$
y = \frac{x^2}{4} - \frac{c^2}{16} \quad\Longleftrightarrow\quad x^2 = 4\left(y + \frac{c^2}{16}\right)
$$

- **Parábolas que abren hacia arriba**, con vértice $(x, y) = \left(0, -\tfrac{c^2}{16}\right)$.
- Todas son **iguales** (mismo parámetro: $4p = 4$, es decir $p = 1$); solo **bajan** al crecer $|c|$.
- Nunca degeneran.

**Simetría:** $z = c$ y $z = -c$ dan la misma parábola.

![Problema 5 incisos e y f](salida/problema5_e-f.png)

---

## 🧠 Cómo funciona el código

### 1. Cada superficie es una ecuación $F(x, y, z) = 0$

Por ejemplo, el elipsoide es:

```rust
fn p3_f(p: P3) -> f64 {
    let [x, y, z] = p;
    (x * x + z * z) / 4.0 + (y - 2.0).powi(2) / 16.0 - 1.0
}
```

### 2. Cortar es fijar una variable

Con el plano $y = c$ queda una función de dos variables $g(x, z) = F(x, c, z)$. La curva de nivel es donde $g = 0$.

### 3. Marching squares encuentra la curva

Es el mismo algoritmo para **todas** las superficies:

1. Se pone una rejilla de 220 × 220 cuadritos sobre el plano.
2. Se calcula $g$ en cada esquina.
3. Si en una arista $g$ cambia de signo (de + a −), la curva pasa por ahí. El punto exacto se encuentra con interpolación lineal.
4. Los pedacitos de cada cuadrito se unen en líneas continuas.

Gracias a esto no hace falta despejar nada a mano: el programa encuentra solo círculos, elipses, hipérbolas, rectas y hasta curvas de 4º grado.

### 4. La animación

- El valor de $c$ avanza de `c_min` a `c_max` con un movimiento suave (arranca y frena despacio).
- La cámara 3D da media vuelta durante toda la animación.
- 13 cortes fijos se quedan pintados como "fantasmas" para formar el diagrama de fase.
- El corte actual se dibuja en tres capas (ancha y translúcida, media, y delgada blanca) para el efecto neón.

### Partes del archivo `src/main.rs`

| Parte | Qué hace |
|---|---|
| Constantes al inicio | Tamaño, número de cuadros, velocidad, colores |
| `p1_f` … `p5_f` | Ecuación $F(x, y, z) = 0$ de cada superficie |
| `p1_malla` … `p5_malla` | Líneas de la malla 3D |
| `p1_y`, `p2_z`, … | Texto de cada corte: ecuación, tipo de cónica, simetría |
| `problemas()` | Junta todo: rangos, incisos y valores de *c* |
| `curva_de_nivel` | El algoritmo de marching squares |
| `dibujar_cuadro` | Dibuja un cuadro completo (3D + diagrama + texto) |
| `generar` | Hace el GIF y los PNG de un problema |

---

## 🎛️ Personalizar

Al inicio de `src/main.rs`:

| Constante | Valor | Qué cambia |
|---|---|---|
| `ANCHO`, `ALTO` | 1120 × 630 | Tamaño de la imagen en píxeles |
| `CUADROS_BARRIDO` | 70 | Cuadros mientras se mueve el plano (más = más fluido) |
| `CUADROS_PAUSA` | 12 | Cuadros quietos al final de cada inciso |
| `DELAY_MS` | 50 | Milisegundos por cuadro (más = más lento) |
| `CURVAS_FANTASMA` | 13 | Cuántas curvas forman el diagrama de fase |
| `REJILLA` | 220 | Precisión de las curvas (más = más fino pero más lento) |

> 💡 Cada GIF pesa entre 10 y 18 MB. Para que pesen menos, baja `ANCHO`, `ALTO` o `CUADROS_BARRIDO`.

---

## 🗂️ Estructura

```
parcial3_animacion/
├── Cargo.toml        ← nombre del ejercicio y la librería plotters
├── README.md         ← este archivo
├── src/
│   └── main.rs       ← el código
└── salida/           ← se crea al ejecutar
    ├── problema1.gif
    ├── problema1_b.png
    └── ...
```

---

Hecho con 🦀 Rust, [plotters](https://crates.io/crates/plotters) y 📐 mucha geometría.
