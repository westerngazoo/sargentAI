#!/usr/bin/env bash
# Builds reel-fbf-analisis.mp4 from the prototype example (estudio/examples/
# reel_analisis.rs), the narration takes in voz/ and the Goosethropic lockup.
# Needs ffmpeg. Run from this folder: ./armar.sh
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd)
cuadros=$(mktemp -d)
trap 'rm -rf "$cuadros"' EXIT
(cd "$aqui/../../../estudio" && cargo run --release --locked --example reel_analisis -- "$cuadros")
# Each take at its instant (s): the script of the example's timeline.
ffmpeg -loglevel error -y \
  -i "$aqui/voz/l0.wav" -i "$aqui/voz/l1.wav" -i "$aqui/voz/l2.wav" -i "$aqui/voz/l3.wav" \
  -i "$aqui/voz/l4.wav" -i "$aqui/voz/l5.wav" -i "$aqui/voz/l6.wav" \
  -filter_complex "[0:a]adelay=0|0[a0];[1:a]adelay=4400|4400[a1];[2:a]adelay=6400|6400[a2];[3:a]adelay=13800|13800[a3];[4:a]adelay=16200|16200[a4];[5:a]adelay=18400|18400[a5];[6:a]adelay=23300|23300[a6];[a0][a1][a2][a3][a4][a5][a6]amix=inputs=7:normalize=0,apad,loudnorm=I=-16:TP=-1.5:LRA=7[o]" \
  -map "[o]" -ar 48000 -t 29.4 "$cuadros/narracion.wav"
# The closing card (from 26.4 s) gets the lockup; nothing narrates it.
ffmpeg -loglevel error -y -framerate 30 -i "$cuadros/frame_%05d.ppm" \
  -i "$aqui/logo/goosethropic-lockup-blanco.png" -i "$cuadros/narracion.wav" \
  -filter_complex "[1:v]scale=620:-1[logo];[0:v][logo]overlay=x=(W-w)/2:y=1090:enable='gte(t,26.4)'[v]" \
  -map "[v]" -map 2:a -c:v libx264 -pix_fmt yuv420p -crf 18 -c:a aac -b:a 160k -t 29.4 \
  "$aqui/reel-fbf-analisis.mp4"
echo "$aqui/reel-fbf-analisis.mp4"
