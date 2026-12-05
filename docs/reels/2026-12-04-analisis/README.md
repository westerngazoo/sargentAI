# Reel de prueba: «¿Por qué la sentadilla le pide más a tu cadera?» (2026-12-04)

Un **prototipo** del Estudio en la vista Análisis (R-0070, antes de su spec), para
@fisicobuenfisico. La sentadilla trasera con 100 kg en la persona estándar (1.75 m,
80 kg), en 1080 × 1920 a 30 cuadros por segundo, 29.4 s.

- **El generador** es `estudio/examples/reel_analisis.rs`. El dueño dispensó el §1 de
  `CLAUDE.md` para este ejemplo el 2026-12-04 (no hay requisito ni spec detrás). Lo
  reemplazan el slice 69-h de R-0069 (el guion del reel) y R-0070.
- **Los números** son los de la biblioteca de fitAI (`fitai-core`), servidos como los
  sirve la API. La parte de la barra, `F·d`, la calcula el ejemplo con los puntos
  servidos; R-0070 OQ-1 la pasa al servidor.
- **Rehacerlo:** `./armar.sh` (necesita `ffmpeg`). Escribe `reel-fbf-analisis.mp4`.

## La línea de tiempo

| s | Imagen | Voz |
|---|---|---|
| 0–4.4 | Piel a 125°, el gancho en pantalla | «¿Por qué la sentadilla le pide más a tu cadera que a tu rodilla?» |
| 4.5–5.3 | El escaneo rojo (R-0070 AC2: 0.8 s); pasa a Músculo | «Iniciando análisis.» |
| 5.4–6.4 | Gira a perfil; las métricas en verde | |
| 6.5–26.4 | La sentadilla se repite: `F`, su línea de acción, `d` en cadera y rodilla, el panel | «La barra pesa novecientos ochenta y un newtons…», «De tu rodilla, apenas once.», «Más brazo, más momento.» (con el remate en pantalla), «El color es el momento en cada articulación. No es activación muscular.», «Calculado con un modelo de cuerpos rígidos.» |
| 26.4–29.4 | Una sola imagen, sin voz: MUY PRONTO · FÍSICO BUEN FÍSICO · 100% INTERACTIVO · EN APP y el logo de Goosethropic Blade Systems | |

Los números que dice la voz son los del modelo en el pico de la cadera (cuadro 47 de 61):
cadera 384 N·m, de los que 284 son de la barra (d = 29 cm); rodilla 260 N·m, 111 de la
barra (d = 11 cm).

## La voz (`voz/`)

Una voz femenina cálida, tipo asistente de IA, hecha en esta máquina con Qwen3-TTS
(Apache-2.0), como la voz «entrenador» de fbf (`rotorf-sico/fbf/brand/voz/entrenador.toml`):

1. **Diseño:** `Qwen3-TTS-12Hz-1.7B-VoiceDesign`, español, semilla 11, con la instrucción
   de `voz/disena.py` (mujer de unos treinta, español mexicano neutro, cálida, clara, tono
   medio, como una asistente de IA que guía un análisis). El texto de la muestra está en
   `voz/referencia.txt`; la muestra, en `voz/referencia.wav`.
2. **Clon:** `Qwen3-TTS-12Hz-0.6B-Base`, semilla 7, una toma por frase de `voz/lineas.json`:
   `voz/l0.wav` a `voz/l6.wav`. Las tomas se guardan: el muestreo es aleatorio y una toma
   no se repite.

`disena.py` corre con el entorno de `rotorf-sico/tools/setup.sh`
(`~/.rotorfisico/qwen-tts`, los modelos en `~/.rotorfisico/modelos/`):
`python -I voz/disena.py voz/` reescribe la muestra y las tomas (otra toma, otra voz).

## El logo (`logo/`)

`goosethropic-lockup-blanco.png` es `goosethropic/brand/logo-set/goose-lockup-white.svg`
del dueño, rasterizado a 2048 px con su transparencia reconstruida (el lockup en negro
sobre blanco, invertido como canal alfa).

## Marca y derechos

El logo y el nombre Goosethropic Blade Systems son marcas de Goosethropic. Que estén en
este repo público no da permiso de usarlos. La voz de `voz/` (la muestra y las tomas)
también es del dueño. Qwen3-TTS es Apache-2.0, pero esa licencia cubre el modelo, no esta
voz. Este repo no publica una licencia, así que nada de esta carpeta queda licenciado
para reuso.

## Texto sugerido para la publicación

> ¿Por qué la sentadilla le pide más a tu cadera? 🦾
> La barra cae lejos de tu cadera: ese brazo de palanca (d) multiplica el peso de la barra
> (F). Más brazo, más momento.
> Con 100 kg, en el pico de la cadera: 384 N·m, 284 de ellos solo de la barra (d = 29 cm).
> En la rodilla: 260 N·m, 111 de la barra (d = 11 cm). El resto es el peso de tu propio
> cuerpo.
> El color es el momento en la articulación, no es activación muscular.
> Calculado con un modelo de cuerpos rígidos · persona estándar de 1.75 m y 80 kg · las dos
> piernas juntas.
> Muy pronto: Físico Buen Físico, 100% interactivo, en app.
