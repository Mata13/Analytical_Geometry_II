# 🌀 Tarea 6 · Eliminar el término mixto $xy$

Animaciones de las 6 ecuaciones de la Tarea 6 (Hasser, tomo 1, pág. 259):
**se giran los ejes para borrar el término $Bxy$, se trasladan al centro (o vértice) y se leen los puntos notables.**

![Ecuación 1 · Elipse](salida/ecuacion1.gif)

---

## 📑 Índice

1. [Qué hace](#-qué-hace)
2. [Cómo ejecutarlo, paso a paso](#️-cómo-ejecutarlo-paso-a-paso)
3. [La matemática: el método general](#-la-matemática-el-método-general)
4. [Solución de las 6 ecuaciones](#-solución-de-las-6-ecuaciones)
5. [Galería](#️-galería)
6. [Cómo está hecho el código](#-cómo-está-hecho-el-código)

---

## 🎬 Qué hace

Por cada ecuación se genera `salida/ecuacionN.gif` con **4 fases**:

| Fase | Qué se ve en el plano | Qué se ve a la derecha |
|---|---|---|
| **1 · Giro** | Los ejes $x', y'$ giran de $0$ a $\theta$ dejando un abanico de ejes fantasma. **La curva no se mueve**: lo que cambia es desde dónde la miramos. | La gráfica de $A'(\varphi)$, $B'(\varphi)$, $C'(\varphi)$ se va trazando; $B'$ cruza el cero justo en $\varphi = \theta$. La ecuación en $x'y'$ cambia en vivo y el término $B'x'y'$ se apaga hasta $0.00$. |
| **2 · Traslado** | El origen viaja de $(0,0)$ al centro $O'$ (o al vértice, en la parábola). | Se completan cuadrados y aparece la forma canónica. |
| **3 · Elementos** | Aparecen uno por uno: centro, vértices, focos, asíntotas o directriz. | Sus coordenadas en el sistema **original** $xy$. |
| **4 · Definición** | Un punto $P$ recorre la curva con sus segmentos a los focos (o al foco y a la directriz). | Las distancias medidas en vivo: $PF_1 + PF_2 = 2a$, $\lvert PF_1 - PF_2 \rvert = 2a$ o $PF = PD$. |

Además, el último cuadro de cada fase se guarda como PNG: `salida/ecuacionN_1.png` … `salida/ecuacionN_4.png` (útiles para entregar la tarea).

> La ecuación 3 no tiene término $xy$ ($B = 0$), así que se salta la fase 1.

---

## ▶️ Cómo ejecutarlo, paso a paso

1. Abro VSCode con la carpeta **`Analytical_Geometry_II`** (**File → Open Folder…**).
2. Abro una terminal: **Terminal → New Terminal** (es PowerShell).
3. Entro a la carpeta del ejercicio (**no** a `src`):
   ```powershell
   cd tarea6_animacion
   ```
4. Genero las 6 animaciones:
   ```powershell
   cargo run --release
   ```
   Tarda unos segundos por ecuación. Va diciendo `cuadro 120/242` y al terminar cada una escribe `✅ salida/ecuacionN.gif`.
5. Si solo quiero algunas (por ejemplo la 2 y la 6):
   ```powershell
   cargo run --release -- 2 6
   ```
6. Abro la carpeta `tarea6_animacion\salida` y doy doble clic al GIF. También lo puedo arrastrar al navegador.

### ✅ Comprobar que la matemática está bien

```powershell
cargo test
```

Corre 11 pruebas. Revisan, por ejemplo, que en la ecuación 1 salga $\tan\theta = 2$, el centro $(1, -2)$ y $X^2/2 + Y^2/12 = 1$ (resuelto a mano). También revisan que **cada punto** que se dibuja cumpla la ecuación original y su definición métrica.

> 💡 El programa **se detiene con un mensaje** si algo no cuadra (por ejemplo, un punto que no está en la curva, o una cónica degenerada). Es a propósito: es mejor un error que un dibujo bonito pero falso.

---

## 🧮 La matemática: el método general

Toda la tarea usa la misma receta sobre

$$A x^2 + B xy + C y^2 + D x + E y + F = 0.$$

### Paso 0 · ¿Qué cónica es? (discriminante)

$$B^2 - 4AC \;\begin{cases} < 0 & \text{elipse (o círculo)} \\ = 0 & \text{parábola} \\ > 0 & \text{hipérbola} \end{cases}$$

### Paso 1 · Girar los ejes un ángulo $\theta$

Se sustituye

$$x = x'\cos\theta - y'\sin\theta, \qquad y = x'\sin\theta + y'\cos\theta$$

y, agrupando, los coeficientes nuevos son

$$
\begin{aligned}
A' &= A\cos^2\theta + B\sin\theta\cos\theta + C\sin^2\theta \\
B' &= B(\cos^2\theta - \sin^2\theta) + 2(C - A)\sin\theta\cos\theta \\
C' &= A\sin^2\theta - B\sin\theta\cos\theta + C\cos^2\theta \\
D' &= D\cos\theta + E\sin\theta, \qquad E' = -D\sin\theta + E\cos\theta, \qquad F' = F
\end{aligned}
$$

Para que **$B' = 0$**:

$$\boxed{\cot 2\theta = \frac{A - C}{B}}, \qquad 0^\circ < \theta < 90^\circ.$$

**Invariantes** (no cambian con el giro, y la animación lo muestra en vivo):

$$A' + C' = A + C, \qquad B'^2 - 4A'C' = B^2 - 4AC.$$

Por eso en la gráfica de coeficientes $A'$ y $C'$ son espejo uno del otro respecto a la línea punteada $(A + C)/2$.

### Paso 2 · Trasladar (completar cuadrados)

- **Central** ($A' \neq 0$, $C' \neq 0$):
  $$A'(x' - h')^2 + C'(y' - k')^2 + F'' = 0, \quad h' = -\frac{D'}{2A'},\; k' = -\frac{E'}{2C'},\; F'' = F - \frac{D'^2}{4A'} - \frac{E'^2}{4C'}.$$
- **Parábola** ($C' = 0$): $A'(x' - h')^2 + E'(y' - k') = 0 \;\Rightarrow\; X^2 = -\dfrac{E'}{A'}\,Y = 4pY$.

Con $X = x' - h'$, $Y = y' - k'$. El nuevo origen en coordenadas originales es

$$O' = (h'\cos\theta - k'\sin\theta,\; h'\sin\theta + k'\cos\theta).$$

### Paso 3 · Puntos notables

En el marco del eje focal ($U$ a lo largo del eje focal, $V$ perpendicular):

| Cónica | Forma | Vértices | Focos | Extra |
|---|---|---|---|---|
| Elipse | $U^2/a^2 + V^2/b^2 = 1$ | $(\pm a, 0)$ | $(\pm c, 0)$, $c^2 = a^2 - b^2$ | extremos del eje menor $(0, \pm b)$ |
| Hipérbola | $U^2/a^2 - V^2/b^2 = 1$ | $(\pm a, 0)$ | $(\pm c, 0)$, $c^2 = a^2 + b^2$ | asíntotas $U/a = \pm V/b$ |
| Parábola | $V^2 = 4pU$ | $(0, 0)$ | $(p, 0)$ | directriz $U = -p$ |

y se regresan a $xy$ con $(x, y) = O' + U\,\vec u + V\,\vec w$.

---

## 📋 Solución de las 6 ecuaciones

> Coordenadas redondeadas a 2 decimales; entre paréntesis el valor exacto cuando es bonito.

### 1 · $2x^2 + 4xy + 5y^2 + 4x + 16y + 2 = 0$ → **Elipse**

| | |
|---|---|
| Discriminante | $16 - 40 = -24 < 0$ |
| Giro | $\cot 2\theta = -3/4 \Rightarrow \tan\theta = 2$, $\theta = 63.43^\circ$ |
| Ecuación girada | $6x'^2 + y'^2 + \frac{36}{\sqrt5}x' + \frac{8}{\sqrt5}y' + 2 = 0$ |
| Forma canónica | $\dfrac{X^2}{2} + \dfrac{Y^2}{12} = 1$ (eje focal sobre $y'$) |
| Centro | $(1, -2)$ |
| $a,\ b,\ c,\ e$ | $2\sqrt3 \approx 3.46$, $\sqrt2 \approx 1.41$, $\sqrt{10} \approx 3.16$, $e \approx 0.913$ |
| Vértices | $(-2.10, -0.45)$ y $(4.10, -3.55)$ |
| Extremos eje menor | $(0.37, -3.26)$ y $(1.63, -0.74)$ |
| Focos | $(1 - 2\sqrt2,\ -2 + \sqrt2) \approx (-1.83, -0.59)$ y $(1 + 2\sqrt2,\ -2 - \sqrt2) \approx (3.83, -3.41)$ |

### 2 · $8x^2 + 8xy - 7y^2 + 36y + 36 = 0$ → **Hipérbola**

| | |
|---|---|
| Discriminante | $64 + 224 = 288 > 0$ |
| Giro | $\cot 2\theta = 15/8 \Rightarrow \tan\theta = 1/4$, $\theta = 14.04^\circ$ |
| Ecuación girada | $9x'^2 - 8y'^2 + \frac{36}{\sqrt{17}}x' + \frac{144}{\sqrt{17}}y' + 36 = 0$ |
| Forma canónica | $\dfrac{Y^2}{9} - \dfrac{X^2}{8} = 1$ (eje focal sobre $y'$) |
| Centro | $(-1, 2)$ |
| $a,\ b,\ c,\ e$ | $3$, $2\sqrt2$, $\sqrt{17}$, $e = \sqrt{17}/3 \approx 1.374$ |
| Vértices | $(-1.73, 4.91)$ y $(-0.27, -0.91)$ |
| Focos | $(-2, 6)$ y $(0, -2)$ (¡exactos!) |
| Asíntotas | $y = 1.78x + 3.78$ y $y = -0.64x + 1.36$ |

### 3 · $4x^2 + 4y^2 - 8x - 16y - 5 = 0$ → **Circunferencia**

| | |
|---|---|
| Discriminante | $0 - 64 < 0$, y además $A = C$, $B = 0$ |
| Giro | **No hace falta** ($B = 0 \Rightarrow \theta = 0$). De hecho $B' = 0$ para **cualquier** $\varphi$. |
| Forma canónica | $(x - 1)^2 + (y - 2)^2 = \frac{25}{4}$, o sea $X^2 + Y^2 = 6.25$ |
| Centro y radio | $(1, 2)$, $r = 5/2$ |

### 4 · $3x^2 + 2xy + 2y^2 + 10x = 0$ → **Elipse**

| | |
|---|---|
| Discriminante | $4 - 24 = -20 < 0$ |
| Giro | $\cot 2\theta = 1/2 \Rightarrow \tan\theta = \frac{\sqrt5 - 1}{2} \approx 0.618$ (¡la razón áurea!), $\theta = 31.72^\circ$ |
| Ecuación girada | $\frac{5 + \sqrt5}{2}x'^2 + \frac{5 - \sqrt5}{2}y'^2 + 10\cos\theta\, x' - 10\sin\theta\, y' = 0$ |
| Forma canónica | $\dfrac{X^2}{5 - \sqrt5} + \dfrac{Y^2}{5 + \sqrt5} = 1$, o sea $\dfrac{X^2}{2.76} + \dfrac{Y^2}{7.24} = 1$ |
| Centro | $(-2, 1)$ |
| $a,\ b,\ c,\ e$ | $2.69$, $1.66$, $c^2 = 2\sqrt5$, $c \approx 2.11$, $e \approx 0.786$ |
| Vértices | $(-3.41, 3.29)$ y $(-0.59, -1.29)$ |
| Extremos eje menor | $(-3.41, 0.13)$ y $(-0.59, 1.87)$ |
| Focos | $(-3.11, 2.80)$ y $(-0.89, -0.80)$ |
| Dato curioso | Pasa por el origen ($F = 0$). |

### 5 · $2x^2 - 3xy - 2y^2 + 3x + y = 0$ → **Hipérbola equilátera**

| | |
|---|---|
| Discriminante | $9 + 16 = 25 > 0$ |
| Giro | $\cot 2\theta = -4/3 \Rightarrow \tan\theta = 3$, $\theta = 71.57^\circ$ |
| Ecuación girada | $-\frac52 x'^2 + \frac52 y'^2 + \frac{6}{\sqrt{10}}x' - \frac{8}{\sqrt{10}}y' = 0$ |
| Forma canónica | $Y^2 - X^2 = \frac{14}{125} = 0.112$ |
| Centro | $\left(-\frac{9}{25}, \frac{13}{25}\right) = (-0.36, 0.52)$ |
| $a,\ b,\ e$ | $a = b \approx 0.335$, $e = \sqrt2$ (porque $A + C = 0 \Rightarrow A' = -C'$) |
| Vértices | $(-0.68, 0.63)$ y $(-0.04, 0.41)$ |
| Focos | $(-0.81, 0.67)$ y $(0.09, 0.37)$ |
| Asíntotas | $y = \frac12 x + \frac{7}{10}$ y $y = -2x - \frac15$ (perpendiculares) |
| Dato curioso | $2x^2 - 3xy - 2y^2 = (2x + y)(x - 2y)$: las asíntotas son paralelas a $2x + y = 0$ y $x - 2y = 0$. |

### 6 · $x^2 + 2xy + y^2 - 4x + y - 2 = 0$ → **Parábola**

| | |
|---|---|
| Discriminante | $4 - 4 = 0$ |
| Giro | $A = C \Rightarrow \cot 2\theta = 0 \Rightarrow \theta = 45^\circ$ |
| Ecuación girada | $2x'^2 - \frac{3}{\sqrt2}x' + \frac{5}{\sqrt2}y' - 2 = 0$ |
| Forma canónica | $X^2 = -\dfrac{5}{2\sqrt2}\,Y \approx -1.77\,Y$ (abre hacia $-y'$) |
| $p$ | $-\frac{5\sqrt2}{16} \approx -0.442$ |
| Vértice | $\left(-\frac{11}{80}, \frac{71}{80}\right) \approx (-0.14, 0.89)$ |
| Foco | $\left(\frac{7}{40}, \frac{23}{40}\right) = (0.175, 0.575)$ |
| Directriz | $y = x + \frac{33}{20}$ |
| Eje | $y = -x + \frac34$ |

---

## 🖼️ Galería

| Elipse (1) | Hipérbola (2) | Circunferencia (3) |
|---|---|---|
| ![1](salida/ecuacion1.gif) | ![2](salida/ecuacion2.gif) | ![3](salida/ecuacion3.gif) |

| Elipse (4) | Hipérbola equilátera (5) | Parábola (6) |
|---|---|---|
| ![4](salida/ecuacion4.gif) | ![5](salida/ecuacion5.gif) | ![6](salida/ecuacion6.gif) |

> 💡 Se ven en GitHub después de ejecutar el programa y subir la carpeta `salida/`.

---

## 🧱 Cómo está hecho el código

A diferencia de `parcial3_animacion` (todo en un `main.rs`), aquí cada archivo tiene **una sola tarea**:

```
tarea6_animacion/src/
├── main.rs          ← lee los argumentos y escribe el GIF y los PNG
├── problemas.rs     ← las 6 ecuaciones (coeficientes y ventana del dibujo)
├── conica.rs        ← ⭐ la matemática: giro, traslación, forma canónica, puntos notables + pruebas
├── notables.rs      ← los puntos notables en el orden en que aparecen
├── escena.rs        ← lo que se calcula una vez por ecuación (curva, recorrido de P...)
├── guion.rs         ← las 4 fases y cuántos cuadros dura cada una
├── texto.rs         ← los textos de cada fase
├── formato.rs       ← números y ecuaciones bonitas ("−" de verdad, "x²", sin "+ −")
├── estilo.rs        ← colores del tema oscuro, gradiente plasma, suavizado
└── dibujo/
    ├── mod.rs           ← arma el cuadro: cabecera + 3 paneles
    ├── plano.rs         ← panel izquierdo (el plano xy)
    ├── coeficientes.rs  ← gráfica A'(φ), B'(φ), C'(φ)
    ├── info.rs          ← texto y barra de avance
    └── recorte.rs       ← recorta curvas infinitas a la ventana (Liang–Barsky)
```

**Para cambiar algo rápido:**

| Quiero… | Archivo | Qué cambio |
|---|---|---|
| Otra ecuación | `problemas.rs` | Agrego un `ec(7, [A, B, C, D, E, F], ((xmin, xmax), (ymin, ymax)))` |
| Animación más lenta o rápida | `guion.rs` | `CUADROS_GIRO`, `CUADROS_TRASLADO`... o `DELAY_MS` |
| GIF más ligero | `guion.rs` | Bajar los `CUADROS_*` |
| Otros colores | `estilo.rs` | Las constantes `BG`, `ORO`, `CIAN`, `VERDE`... |
