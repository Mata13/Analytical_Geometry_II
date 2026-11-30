# 🌀 Tarea 7 · Superficies de revolución

Animaciones de los 4 problemas de la Tarea 7 (6 superficies en total): **una curva del plano $xy$ gira alrededor de un eje y va dejando una superficie.**

![Problema 2b · Hiperboloide de una hoja](salida/problema2b.gif)

---

## 📑 Índice

1. [Qué hace](#-qué-hace)
2. [Cómo ejecutarlo, paso a paso](#️-cómo-ejecutarlo-paso-a-paso)
3. [La idea clave: ¿por qué se sustituye $y^2$ por $y^2 + z^2$?](#-la-idea-clave-por-qué-se-sustituye-y2-por-y2--z2)
4. [Solución de los 4 problemas](#-solución-de-los-4-problemas)
5. [Galería](#️-galería)
6. [Cómo está hecho el código](#-cómo-está-hecho-el-código)

---

## 🎬 Qué hace

Por cada superficie se genera `salida/problemaN.gif` con **3 fases**:

| Fase | Qué se ve en 3D (izquierda) | Qué se ve en 2D (derecha arriba) |
|---|---|---|
| **1 · Curva** | La curva dorada en el "piso" (el plano $xy$), el eje de giro en cian y un punto $P$ con su distancia $r$ al eje. | El plano $xy$: la curva, el eje y la distancia $r = \lvert y \rvert$ (o $\lvert x \rvert$). |
| **2 · Giro** | La curva se levanta del piso y gira; **la superficie va naciendo** detrás de ella (caras sombreadas y translúcidas). $P$ y su reflejo $P'$ dibujan su círculo. | El plano perpendicular al eje que pasa por $P$: el círculo que dibujan $P$ y $P'$. Abajo, la sustitución y la ecuación nueva, con $P$ comprobado en vivo. |
| **3 · Cortes** | Un plano perpendicular al eje recorre la superficie y deja pintados los cortes. | Los círculos de cada corte, vistos de frente (o "vacío", o un punto). |

Además se guarda el último cuadro de cada fase como PNG: `salida/problemaN_1.png`, `_2.png` y `_3.png`.

> 💡 **¿Por qué la curva da solo media vuelta?** Porque la curva es simétrica respecto al eje: su mitad de arriba ($P$) y su mitad de abajo ($P'$) barren cada una la mitad de la superficie. Con $180^\circ$ ya está completa.

---

## ▶️ Cómo ejecutarlo, paso a paso

1. Abro VSCode con la carpeta **`Analytical_Geometry_II`** (**File → Open Folder…**).
2. Abro una terminal: **Terminal → New Terminal**.
3. Entro a la carpeta del ejercicio (**no** a `src`):
   ```powershell
   cd tarea7_animacion
   ```
4. Genero las 6 animaciones (tarda unos 16 segundos cada una):
   ```powershell
   cargo run --release
   ```
5. Si solo quiero algunas:
   ```powershell
   cargo run --release -- 1       # 1a y 1b
   cargo run --release -- 2b 3    # solo 2b y 3
   ```
6. Abro `tarea7_animacion\salida` y doy doble clic al GIF (o lo arrastro al navegador).

### ✅ Comprobar la matemática

```powershell
cargo test
```

Corre 7 pruebas. La más importante: **gira los puntos de la curva sin usar la ecuación deducida**, y comprueba que todos cumplen la ecuación deducida. Así se verifica de verdad que $x^2/9 + (y^2 + z^2)/4 = 1$ es la superficie correcta, y no solo que el programa está de acuerdo consigo mismo.

---

## 🧮 La idea clave: ¿por qué se sustituye $y^2$ por $y^2 + z^2$?

Tomo un punto $P = (x_0, y_0)$ de la curva y lo giro alrededor del **eje X**:

1. Su coordenada $x$ **no cambia** (gira alrededor de ese eje).
2. Su distancia al eje X es $r = \lvert y_0 \rvert$ y **tampoco cambia**: dibuja un círculo de radio $r$ en el plano $x = x_0$.
3. Cualquier punto $(x, y, z)$ de ese círculo cumple
   $$y^2 + z^2 = r^2 = y_0^2.$$

Entonces, si la curva cumplía $f(x_0, y_0^2) = 0$, todo punto de la superficie cumple

$$\boxed{f\big(x,\; y^2 + z^2\big) = 0}\qquad\text{(giro alrededor de X: } y^2 \to y^2 + z^2\text{)}$$

Alrededor del **eje Y** es lo mismo con los papeles cambiados: la distancia al eje es $\lvert x \rvert$, así que

$$\boxed{x^2 \to x^2 + z^2}\qquad\text{(giro alrededor de Y)}$$

**Consecuencia:** todo corte perpendicular al eje de giro es un **círculo** (o un punto, o vacío). La fase 3 de cada animación lo muestra.

---

## 📋 Solución de los 4 problemas

### 1 · Elipse $\dfrac{x^2}{9} + \dfrac{y^2}{4} = 1$

| | **1a · gira sobre el eje X** | **1b · gira sobre el eje Y** |
|---|---|---|
| Sustitución | $y^2 \to y^2 + z^2$ | $x^2 \to x^2 + z^2$ |
| **Ecuación** | $$\frac{x^2}{9} + \frac{y^2 + z^2}{4} = 1$$ | $$\frac{x^2 + z^2}{9} + \frac{y^2}{4} = 1$$ |
| Superficie | **Elipsoide prolato** (alargado, como un balón de fútbol americano) | **Elipsoide oblato** (achatado, como una lenteja) |
| Por qué | Gira sobre su eje **mayor** | Gira sobre su eje **menor** |
| Cortes $\text{eje} = c$ | $y^2 + z^2 = 4\left(1 - \frac{c^2}{9}\right)$, radio máx. 2 | $x^2 + z^2 = 9\left(1 - \frac{c^2}{4}\right)$, radio máx. 3 |
| Puntos (polos) | $x = \pm 3$ | $y = \pm 2$ |

### 2 · Hipérbola $\dfrac{x^2}{4} - \dfrac{y^2}{4} = 1$

| | **2a · gira sobre el eje X** | **2b · gira sobre el eje Y** |
|---|---|---|
| Sustitución | $y^2 \to y^2 + z^2$ | $x^2 \to x^2 + z^2$ |
| **Ecuación** | $$\frac{x^2}{4} - \frac{y^2 + z^2}{4} = 1 \iff x^2 - y^2 - z^2 = 4$$ | $$\frac{x^2 + z^2}{4} - \frac{y^2}{4} = 1 \iff x^2 + z^2 - y^2 = 4$$ |
| Superficie | **Hiperboloide de dos hojas** | **Hiperboloide de una hoja** |
| Por qué | Gira sobre su eje **focal**: cada rama hace su propia hoja | Gira sobre su eje **conjugado**: las dos ramas forman una sola hoja |
| Cortes $\text{eje} = c$ | $y^2 + z^2 = c^2 - 4$ | $x^2 + z^2 = 4 + c^2$ |
| Detalle | **Vacío** para $-2 < x < 2$; un punto en $x = \pm 2$ (los vértices) | **Nunca vacío**; la "cintura" más angosta, de radio 2, está en $y = 0$ |

> 💡 Como $a = b = 2$, la hipérbola es equilátera y sus asíntotas $y = \pm x$ giran formando el **cono** $x^2 = y^2 + z^2$ (en 2a) o $x^2 + z^2 = y^2$ (en 2b), al que las superficies se pegan cada vez más.

### 3 · Parábola vertical $y = x^2$, gira sobre el eje Y

| | |
|---|---|
| Sustitución | $x^2 \to x^2 + z^2$ |
| **Ecuación** | $$y = x^2 + z^2$$ |
| Superficie | **Paraboloide circular** que abre hacia $+y$ |
| Por qué | Gira sobre su propio eje de simetría |
| Cortes $y = c$ | $x^2 + z^2 = c$: círculo de radio $\sqrt c$; un punto en $c = 0$ (el vértice); **vacío** si $c < 0$ |

### 4 · Parábola horizontal $x = y^2$, gira sobre el eje X

| | |
|---|---|
| Sustitución | $y^2 \to y^2 + z^2$ |
| **Ecuación** | $$x = y^2 + z^2$$ |
| Superficie | **Paraboloide circular** que abre hacia $+x$ |
| Por qué | Gira sobre su propio eje de simetría |
| Cortes $x = c$ | $y^2 + z^2 = c$: círculo de radio $\sqrt c$; un punto en $c = 0$; **vacío** si $c < 0$ |

> 💡 El 3 y el 4 son **la misma superficie**, solo acostada en otra dirección: en el código usan exactamente el mismo perfil $(h, r) = (s^2, s)$.

---

## 🖼️ Galería

| 1a · Elipsoide prolato | 1b · Elipsoide oblato |
|---|---|
| ![1a](salida/problema1a.gif) | ![1b](salida/problema1b.gif) |

| 2a · Hiperboloide de dos hojas | 2b · Hiperboloide de una hoja |
|---|---|
| ![2a](salida/problema2a.gif) | ![2b](salida/problema2b.gif) |

| 3 · Paraboloide (eje Y) | 4 · Paraboloide (eje X) |
|---|---|
| ![3](salida/problema3.gif) | ![4](salida/problema4.gif) |

> 💡 Se ven en GitHub después de ejecutar el programa y subir la carpeta `salida/`.

---

## 🧱 Cómo está hecho el código

Igual que en `tarea6_animacion`, cada archivo tiene **una sola tarea**:

```
tarea7_animacion/src/
├── main.rs          ← lee los argumentos y escribe el GIF y los PNG
├── superficies.rs   ← ⭐ las 6 superficies: curva, eje, ecuación, perfil, cortes + pruebas
├── revolucion.rs    ← la geometría del giro: girar(h, r, α), lo barrido, normales + pruebas
├── escena.rs        ← lo que se calcula una vez; las caras ya barridas para cada α
├── guion.rs         ← las 3 fases, cuántos cuadros dura cada una y la cámara
├── texto.rs         ← los textos de cada fase
├── formato.rs       ← números bonitos ("−" de verdad, sin "−0.00")
├── estilo.rs        ← colores del tema oscuro, gradiente plasma, suavizado
└── dibujo/
    ├── mod.rs       ← arma el cuadro (cabecera + 3 paneles) y el efecto neón
    ├── espacio.rs   ← panel 3D: superficie sombreada pintada de atrás hacia adelante
    ├── plano.rs     ← panel 2D: la curva, el círculo de P o los cortes
    └── info.rs      ← texto y barra de avance
```

**Cómo se pinta la superficie "brutal":** se divide en caras de 4 lados. Cada cara se colorea con el gradiente plasma según su posición sobre el eje y se ilumina según el ángulo entre su normal y una luz fija ($\lvert \vec n \cdot \vec L \rvert$). Luego se ordenan **de la más lejana a la más cercana** (algoritmo del pintor). Como son translúcidas, se alcanza a ver la parte de atrás.

**Para cambiar algo rápido:**

| Quiero… | Archivo | Qué cambio |
|---|---|---|
| Otra curva | `superficies.rs` | Copio una función de perfil y un bloque `Superficie { ... }` |
| Animación más lenta o rápida | `guion.rs` | `CUADROS_GIRO`, `CUADROS_CORTES`... o `DELAY_MS` |
| Superficie más lisa | `escena.rs` | `COLUMNAS` (y `PUNTOS_PERFIL` en `superficies.rs`) |
| Otra iluminación | `escena.rs` | La dirección `LUZ` |
