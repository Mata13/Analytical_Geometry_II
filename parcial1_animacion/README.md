# 📝 Parcial 1 · Vectores, rectas, planos, matrices y cónicas

Animaciones de **todos** los problemas del Primer Parcial (10 animaciones, una por inciso). Cada una se cuenta en fases que explican **por qué** sale el resultado, con la cuenta escrita en una pizarra que se va llenando.

![Problema 6 · La hipérbola gira π/3](salida/problema6.gif)

---

## 📑 Índice

1. [Qué hace](#-qué-hace)
2. [Cómo ejecutarlo, paso a paso](#️-cómo-ejecutarlo-paso-a-paso)
3. [Solución de los 6 problemas](#-solución-de-los-6-problemas)
4. [Galería](#️-galería)
5. [Cómo está hecho el código](#-cómo-está-hecho-el-código)

---

## 🎬 Qué hace

Cada cuadro (1120 × 630) tiene el mismo diseño que las Tareas 6 y 7:

- **Izquierda:** la figura, en el plano $xy$ o en el espacio 3D (con la cámara dando vueltas).
- **Derecha arriba, la pizarra:** la cuenta del problema, renglón por renglón, con matrices y determinantes dibujados como se escriben a mano.
- **Derecha abajo:** qué está pasando en la fase actual, con números calculados en vivo, y la barra de avance.

| ID | Problema | Fases de la animación |
|---|---|---|
| `1i` | Área del paralelogramo | vectores → **la matriz deforma el cuadrado unitario** (el determinante es el factor de área) → base × altura |
| `1ii` | Volumen del paralelepípedo | aristas → base $\lvert u \times v \rvert$ → **la base sube y el sólido nace** |
| `2a`, `2b` | Ecuaciones de la recta | datos → $X(t) = P_0 + t\,d$ **recorre la recta** → rectas paralelas $n \cdot X = c$ barren hasta la nuestra |
| `3` | Plano por tres puntos | puntos → normal $n = AB \times AC$ → el plano, con $n \cdot AX = 0$ en vivo |
| `4a` | Matriz de rotación | $v$ y $w$ → **todo el plano gira** → las columnas de $R$ |
| `4b` | Matriz de reflexión | $v$ y $w$ → el espejo → **una "F" se refleja** (se aplasta en el espejo a la mitad) |
| `5a`, `5b` | Traslación de ejes | el origen viaja al centro → puntos notables → la definición se cumple |
| `6` | Rotar la hipérbola $\pi/3$ | la original (azul, ejes negros) → **todo gira** → elementos nuevos (roja, ejes verdes) → la definición |

Además se guarda el último cuadro de cada fase como PNG: `salida/problemaID_1.png`, `_2.png`, ...

---

## ▶️ Cómo ejecutarlo, paso a paso

1. Abro VSCode con la carpeta **`Analytical_Geometry_II`** (**File → Open Folder…**).
2. Abro una terminal: **Terminal → New Terminal**.
3. Entro a la carpeta del ejercicio (**no** a `src`):
   ```powershell
   cd parcial1_animacion
   ```
4. Genero las 10 animaciones (cada una tarda de 10 a 20 segundos):
   ```powershell
   cargo run --release
   ```
5. Si solo quiero algunas:
   ```powershell
   cargo run --release -- 6        # solo el problema 6
   cargo run --release -- 2        # 2a y 2b
   cargo run --release -- 1i 4b    # solo esos dos incisos
   ```
6. Abro `parcial1_animacion\salida` y doy doble clic al GIF (o lo arrastro al navegador).

### ✅ Comprobar la matemática

```powershell
cargo test
```

Corre 42 pruebas. Además de los valores resueltos a mano, cada problema tiene una prueba **independiente**, que llega al resultado por otro camino:

| Problema | Prueba independiente |
|---|---|
| 1i | El área por base × altura (con el pie de la perpendicular), sin determinante |
| 1ii | El volumen por área de la base × altura, sin el determinante 3×3 |
| 2 | Cada punto de la paramétrica cumple la ecuación general |
| 3 | Los **tres** puntos cumplen la ecuación (solo se usó A para sacar D) |
| 4a | $R v = w$, y $R$ es rotación: columnas unitarias y perpendiculares, $\det R = 1$ |
| 4b | Reflejar "a mano" (proyectar y pasarse del otro lado) da lo mismo que $V v$ |
| 5 | El centro de la pizarra (con fracciones) coincide con el del motor de la Tarea 6 (con flotantes) |
| 6 | Girar a mano vértices y focos da lo mismo que leer la ecuación **nueva** con el motor de cónicas |

Si algo no cuadra, el programa **truena con un mensaje**: preferimos un error ruidoso a un dibujo bonito pero falso.

---

## 🧮 Solución de los 6 problemas

### 1 i) · Área del paralelogramo con lados $\vec a = (-5, 1)$, $\vec b = (4, 8)$

El área es el valor absoluto del determinante con $\vec a$ y $\vec b$ como columnas:

$$\text{Área} = \left|\det\begin{pmatrix} -5 & 4 \\ 1 & 8 \end{pmatrix}\right| = \lvert (-5)(8) - (1)(4) \rvert = \lvert -44 \rvert = \boxed{44\ \text{u}^2}$$

**¿Por qué el determinante?** La matriz $M = [\vec a\ \vec b]$ manda $e_1 \to \vec a$ y $e_2 \to \vec b$: deforma el cuadrado unitario (área 1) en el paralelogramo. El determinante es el **factor de área**. Su signo dice la orientación: es negativo porque para ir de $\vec a$ a $\vec b$ se gira a favor del reloj. (En la animación, el camino $(1-s)I + sM$ pasa por área 0 en $s = (1+\sqrt{185})/92 \approx 0.159$: ahí el cuadrado se aplasta y se voltea.)

**Comprobación con base × altura:** $\lvert \vec a \rvert = \sqrt{26}$ y la altura es $h = 44/\sqrt{26} \approx 8.63$, así que $\lvert \vec a \rvert\, h = 44$. Deslizar $\vec b$ paralelo a $\vec a$ no cambia la altura, por eso $\det(\vec a, \vec b + k\vec a) = \det(\vec a, \vec b)$.

### 1 ii) · Volumen del paralelepípedo con aristas $-2\mathbf i$, $\mathbf j$, $3\mathbf k$

> El enunciado dice "artistas": se entiende **aristas**.

$$V = \lvert \vec u \cdot (\vec v \times \vec w) \rvert = \left|\det\begin{pmatrix} -2 & 0 & 0 \\ 0 & 1 & 0 \\ 0 & 0 & 3 \end{pmatrix}\right| = \lvert -2\,(1 \cdot 3 - 0 \cdot 0) \rvert = \lvert -6 \rvert = \boxed{6\ \text{u}^3}$$

**Comprobación:** la base es el paralelogramo de $\vec u$ y $\vec v$, con área $\lvert \vec u \times \vec v \rvert = \lvert (0, 0, -2) \rvert = 2$; la altura es $\lvert \vec w \cdot \hat n \rvert = 3$. Volumen $= 2 \times 3 = 6$. El signo $-$ dice que $\vec u, \vec v, \vec w$ (en ese orden) forman un sistema izquierdo.

### 2 · Ecuaciones de las rectas

| | **a) por $(3, -1)$, ortogonal a $(2, 1)$** | **b) por $(4, 5)$, paralela a $(-3, 4)$** |
|---|---|---|
| Vector dado | normal $\vec n = (2, 1)$ | dirección $\vec d = (-3, 4)$ |
| El otro (girar 90°) | $\vec d = (-1, 2)$, porque $\vec n \cdot \vec d = 0$ | $\vec n = (4, 3)$, porque $\vec n \cdot \vec d = 0$ |
| **Vectorial** | $(x, y) = (3, -1) + t\,(-1, 2)$ | $(x, y) = (4, 5) + t\,(-3, 4)$ |
| **Paramétrica** | $x = 3 - t,\quad y = -1 + 2t$ | $x = 4 - 3t,\quad y = 5 + 4t$ |
| Punto-normal | $2(x - 3) + 1(y + 1) = 0$ | $4(x - 4) + 3(y - 5) = 0$ |
| **General** | $2x + y - 5 = 0$ | $4x + 3y - 31 = 0$ |

**¿Por qué la general es $\vec n \cdot X = c$?** Todas las rectas $n_1 x + n_2 y = c$ son paralelas entre sí (perpendiculares a $\vec n$); cambiar $c$ las mueve sin girarlas. La nuestra es la que pasa por $P_0$: $c = \vec n \cdot P_0$.

### 3 · Plano por $A = (-1, 2, 4)$, $B = (0, 1, -5)$, $C = (0, -2, 3)$

$$\vec{AB} = (1, -1, -9), \qquad \vec{AC} = (1, -4, -1)$$

$$\vec n = \vec{AB} \times \vec{AC} = \det\begin{pmatrix} \mathbf i & \mathbf j & \mathbf k \\ 1 & -1 & -9 \\ 1 & -4 & -1 \end{pmatrix} = (-35, -8, -3)$$

Se usa $\vec n = (35, 8, 3)$ (la misma recta normal, apuntando al otro lado):

| Forma | Ecuación |
|---|---|
| Punto-normal $\vec n \cdot (X - A) = 0$ | $35(x + 1) + 8(y - 2) + 3(z - 4) = 0$ |
| **General** | $\boxed{35x + 8y + 3z + 7 = 0}$ |
| **Normal (Hesse)**, dividiendo entre $-\lvert \vec n \rvert = -\sqrt{1298}$ | $-\dfrac{35}{\sqrt{1298}}x - \dfrac{8}{\sqrt{1298}}y - \dfrac{3}{\sqrt{1298}}z - \dfrac{7}{\sqrt{1298}} = 0$ |
| Con decimales | $-0.971x - 0.222y - 0.083z - 0.194 = 0$ |

En la forma normal $x\cos\alpha + y\cos\beta + z\cos\gamma - p = 0$ se divide entre $\pm\lvert \vec n \rvert$ con el signo **contrario** al de $D = 7$, para que $p = 7/\sqrt{1298} \approx 0.194 \ge 0$: es la distancia del origen al plano.

**Comprobación:** $B$: $0 + 8 - 15 + 7 = 0$ ✔; $C$: $0 - 16 + 9 + 7 = 0$ ✔.

### 4 a) · Rotación con $R(5, 3) = (-3, 5)$

Una rotación no cambia longitudes: $\lvert (5,3) \rvert = \lvert (-3,5) \rvert = \sqrt{34}$, así que sí existe. Con $\vec v = (5,3)$ y $\vec w = (-3,5)$:

$$\cos\theta = \frac{\vec v \cdot \vec w}{\lvert \vec v \rvert^2} = \frac{-15 + 15}{34} = 0, \qquad \sin\theta = \frac{\det(\vec v, \vec w)}{\lvert \vec v \rvert^2} = \frac{25 + 9}{34} = 1 \quad\Rightarrow\quad \theta = 90^\circ$$

$$R = \begin{pmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{pmatrix} = \boxed{\begin{pmatrix} 0 & -1 \\ 1 & 0 \end{pmatrix}}, \qquad R\begin{pmatrix}5\\3\end{pmatrix} = 5\begin{pmatrix}0\\1\end{pmatrix} + 3\begin{pmatrix}-1\\0\end{pmatrix} = \begin{pmatrix}-3\\5\end{pmatrix}$$

Las columnas de $R$ son $R e_1$ y $R e_2$: la animación las muestra girando con todo el plano.

### 4 b) · Reflexión con $V(-4, 5) = (5, 4)$ y su recta

$\lvert (-4,5) \rvert = \lvert (5,4) \rvert = \sqrt{41}$. El espejo **biseca** el ángulo entre $\vec v$ y $\vec w$, así que su dirección es

$$\vec u = \vec v + \vec w = (1, 9) \qquad\Rightarrow\qquad \boxed{\text{recta de reflexión: } y = 9x \iff 9x - y = 0}$$

También es la **mediatriz** del segmento de $\vec v$ a $\vec w$: pasa por $M = (\tfrac12, \tfrac92)$ y es perpendicular a $\vec w - \vec v = (9, -1)$. Con $\alpha$ el ángulo de la recta (sin calcularlo):

$$\cos 2\alpha = \frac{u_1^2 - u_2^2}{\lvert \vec u \rvert^2} = \frac{1 - 81}{82} = -\frac{40}{41}, \qquad \sin 2\alpha = \frac{2u_1u_2}{\lvert \vec u \rvert^2} = \frac{18}{82} = \frac{9}{41}$$

$$V = \begin{pmatrix} \cos 2\alpha & \sin 2\alpha \\ \sin 2\alpha & -\cos 2\alpha \end{pmatrix} = \boxed{\frac{1}{41}\begin{pmatrix} -40 & 9 \\ 9 & 40 \end{pmatrix}}$$

**Comprobación:** $V(-4, 5) = \tfrac{1}{41}(160 + 45,\ -36 + 200) = (5, 4)$ ✔; $\det V = -1$ (voltea) y $V^2 = I$ (reflejar dos veces no hace nada).

### 5 · Traslación de ejes

| | **a) $4x^2 + 2y^2 - 16x + 8y - 11 = 0$** | **b) $3x^2 - 5y^2 - 12x + 10y - 1 = 0$** |
|---|---|---|
| Agrupar | $4(x^2 - 4x) + 2(y^2 + 4y) = 11$ | $3(x^2 - 4x) - 5(y^2 - 2y) = 1$ |
| Completar cuadrados | $4(x - 2)^2 + 2(y + 2)^2 = 11 + 16 + 8 = 35$ | $3(x - 2)^2 - 5(y - 1)^2 = 1 + 12 - 5 = 8$ |
| Traslación | $X = x - 2,\ Y = y + 2$ | $X = x - 2,\ Y = y - 1$ |
| **Forma canónica** | $$\frac{X^2}{35/4} + \frac{Y^2}{35/2} = 1$$ | $$\frac{X^2}{8/3} - \frac{Y^2}{8/5} = 1$$ |
| Cónica | **Elipse** vertical, centro $(2, -2)$ | **Hipérbola** horizontal, centro $(2, 1)$ |
| $a^2,\ b^2,\ c^2$ | $\tfrac{35}{2},\ \tfrac{35}{4},\ \tfrac{35}{4}$ | $\tfrac83,\ \tfrac85,\ \tfrac{64}{15}$ |
| $a,\ b,\ c$ | $\tfrac{\sqrt{70}}{2} \approx 4.18,\ \tfrac{\sqrt{35}}{2} \approx 2.96,\ \tfrac{\sqrt{35}}{2}$ | $\tfrac{2\sqrt6}{3} \approx 1.63,\ \tfrac{2\sqrt{10}}{5} \approx 1.26,\ \tfrac{8\sqrt{15}}{15} \approx 2.07$ |
| Excentricidad | $e = \tfrac{\sqrt2}{2} \approx 0.707$ | $e = \tfrac{2\sqrt{10}}{5} \approx 1.265$ |
| Vértices | $(2,\ -2 \pm 4.18)$ | $(2 \pm 1.63,\ 1)$ |
| Focos | $(2,\ -2 \pm 2.96)$ | $(2 \pm 2.07,\ 1)$ |

### 6 · Rotar $\theta = \pi/3$ la hipérbola $\dfrac{x^2}{9} - \dfrac{y^2}{4} = 1$

Se gira la **curva** (con sus ejes) $60^\circ$ en contra del reloj. Un punto $(x, y)$ está en la curva girada si al regresarlo $-\theta$ cae en la original:

$$x' = x\cos\theta + y\sin\theta = \frac{x + \sqrt3\,y}{2}, \qquad y' = -x\sin\theta + y\cos\theta = \frac{-\sqrt3\,x + y}{2}$$

Sustituyendo en $\dfrac{x'^2}{9} - \dfrac{y'^2}{4} = 1$ y multiplicando por 144:

$$\boxed{23x^2 - 26\sqrt3\,xy - 3y^2 + 144 = 0}$$

$B^2 - 4AC = 2028 + 276 = 2304 > 0$: sigue siendo hipérbola, con la misma $e = \sqrt{13}/3$.

| | Antes (azul, ejes negros) | Después (roja, ejes verdes) |
|---|---|---|
| Vértices | $(\pm 3,\ 0)$ | $\pm\left(\tfrac32,\ \tfrac{3\sqrt3}{2}\right) \approx \pm(1.50,\ 2.60)$ |
| Focos | $(\pm\sqrt{13},\ 0)$ | $\pm\left(\tfrac{\sqrt{13}}{2},\ \tfrac{\sqrt{39}}{2}\right) \approx \pm(1.80,\ 3.12)$ |
| Asíntotas | $y = \pm\tfrac23 x$ | $(2 - 3\sqrt3)x + (3 + 2\sqrt3)y = 0$ ⟹ $y \approx 0.494x$ |
| | | $(2 + 3\sqrt3)x + (2\sqrt3 - 3)y = 0$ ⟹ $y \approx -15.51x$ |

Las asíntotas nuevas salen de girar las viejas: $2x' \pm 3y' = 0$ con la sustitución de arriba.

> 💡 Si el profesor quería girar los **ejes** (y no la curva), la ecuación en los ejes nuevos sería la misma con $-\theta$: $23x'^2 + 26\sqrt3\,x'y' - 3y'^2 + 144 = 0$.

---

## 🖼️ Galería

| 1 i) · Área | 1 ii) · Volumen |
|---|---|
| ![1i](salida/problema1i.gif) | ![1ii](salida/problema1ii.gif) |

| 2 a) · Recta ortogonal a (2, 1) | 2 b) · Recta paralela a (−3, 4) |
|---|---|
| ![2a](salida/problema2a.gif) | ![2b](salida/problema2b.gif) |

| 3 · Plano por tres puntos | 4 a) · Rotación |
|---|---|
| ![3](salida/problema3.gif) | ![4a](salida/problema4a.gif) |

| 4 b) · Reflexión | 5 a) · Elipse trasladada |
|---|---|
| ![4b](salida/problema4b.gif) | ![5a](salida/problema5a.gif) |

| 5 b) · Hipérbola trasladada | 6 · Hipérbola girada |
|---|---|
| ![5b](salida/problema5b.gif) | ![6](salida/problema6.gif) |

> 💡 Se ven en GitHub después de ejecutar el programa y subir la carpeta `salida/`.

---

## 🧱 Cómo está hecho el código

Un archivo por tarea. Cada problema tiene **dos** archivos con el mismo nombre: uno con la matemática y los textos (`problemas/`) y otro con el dibujo (`dibujo/`).

```
parcial1_animacion/src/
├── main.rs            ← lee los argumentos y escribe los GIF y PNG
├── algebra.rs         ← vectores en R² y R³: det, cruz, rotación, reflexión, plano ∩ caja + pruebas
├── conica.rs          ← el motor de cónicas de la Tarea 6 (sin cambios en la matemática)
├── notables.rs        ← puntos notables de una cónica (de la Tarea 6)
├── recorte.rs         ← recortar líneas a la ventana (Liang–Barsky, de la Tarea 6)
├── guion.rs           ← fases, cuadros y pausas (genérico: cada problema dice sus fases)
├── texto.rs           ← renglones del panel y de la pizarra (texto y matrices)
├── formato.rs         ← "−" de verdad, fracciones reducidas, raíces exactas (3√3/2, √13/2)
├── estilo.rs          ← tema oscuro, gradiente plasma y los colores del Problema 6
├── problemas/
│   ├── mod.rs         ← la lista de las 10 animaciones
│   ├── area.rs        ← 1 i)      ├── plano.rs      ← 3
│   ├── volumen.rs     ← 1 ii)     ├── rotacion.rs   ← 4 a)
│   ├── rectas.rs      ← 2 a), b)  ├── reflexion.rs  ← 4 b)
│   ├── traslacion.rs  ← 5 a), b)  └── giro.rs       ← 6
└── dibujo/
    ├── mod.rs         ← arma el cuadro: cabecera, pizarra, panel, neón y flechas
    ├── lienzo.rs      ← el plano xy (aspecto 1:1, recortes, puntos, flechas)
    ├── espacio.rs     ← el espacio 3D (z hacia arriba, caras de atrás hacia adelante)
    └── area.rs, volumen.rs, rectas.rs, plano3d.rs, rotacion.rs,
        reflexion.rs, traslacion.rs, giro.rs   ← un dibujo por problema
```

**Trucos nuevos de este ejercicio:**

- **Puntas de flecha en pixeles.** La punta se calcula después de proyectar (con `as_coord_spec().translate`), así la misma función sirve en 2D y en 3D.
- **Pizarra con posiciones fijas.** Las matrices se dibujan con columnas de ancho fijo (no se mide el texto), así salen igual en Windows que en la vista previa.
- **Cámara por fases en 3D.** En el Problema 3 la normal casi apunta en $x$: con la cámara mirando a lo largo de $x$ se vería de punta. La cámara se mueve por fases para que el triángulo, la normal y el plano se vean bien cada uno en su momento.
- **Números exactos.** `formato::exacto` busca $v^2 = N/d^2$ y saca los cuadrados de $N$: así escribe $\tfrac{3\sqrt3}{2}$ en vez de 2.598, sin escribir nada a mano.

**Para cambiar algo rápido:**

| Quiero… | Archivo | Qué cambio |
|---|---|---|
| Otros datos del examen | `problemas/<problema>.rs` | La función `examen()` |
| Animación más lenta o rápida | `problemas/<problema>.rs` | Los cuadros en `fases()`, o `DELAY_MS` en `guion.rs` |
| Otra ventana del plano | `problemas/<problema>.rs` | `ventana()` (se agranda sola para el aspecto 1:1) |
| Otros colores | `estilo.rs` | Las constantes |
