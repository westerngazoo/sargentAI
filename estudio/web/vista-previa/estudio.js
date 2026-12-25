// The web preview's host (SPEC-0069 §2.13a): forwards the controls to the
// wasm Estudio as actions, answers its effects from `datos.json`, and paints
// its frames. No layout, no numbers: everything drawn comes from the wasm.

import init, { Estudio } from './pkg/estudio_web.js';
import { decodificar, pintar } from './primlist.js';

const FONDO = '#101633'; // monito-marino
const CARGA_INICIAL = 100;
// The layers' transitions run on the clock, not on an action: the skin peels
// over 0.5 s and the x-ray sweeps over 0.6 s (§2.10), and a turn made
// meanwhile lands when the peel ends. Keep drawing this long after an action.
const TRANSICION_S = 1;

const lienzo = document.getElementById('lienzo');
const ctx = lienzo.getContext('2d');
const estado = document.getElementById('estado');
const deslizador = document.getElementById('profundidad');
const botonReproducir = document.getElementById('reproducir');
const tarjeta = document.getElementById('tarjeta');
const botonHoja = document.getElementById('hoja');

const ahora = () => performance.now() / 1000;

let estudio = null;
let dibujarHasta = 0;
let cuadroPedido = false;

// One fetch, shared by every request. A failed fetch answers every request
// with `SinConexion`, which the Estudio shows on its own.
const datos = fetch('./datos.json')
  .then((r) => (r.ok ? r.json() : Promise.reject(new Error(`datos.json: HTTP ${r.status}`))))
  .catch((e) => {
    mostrarError(e);
    return {};
  });

function mostrarError(e) {
  estado.textContent = e instanceof Error ? e.message : String(e);
}

// Applies `accion`; true when the Estudio accepted it. The wasm throws an
// Error naming the bad value, and the state is then unchanged.
function enviar(accion) {
  if (!estudio) return false;
  try {
    const efectos = estudio.accion(JSON.stringify(accion), ahora());
    estado.textContent = '';
    dibujarHasta = ahora() + TRANSICION_S;
    pedirCuadro();
    atender(efectos).catch(mostrarError);
    return true;
  } catch (e) {
    mostrarError(e);
    return false;
  }
}

// Runs the effects (a JSON array) the Estudio asked for.
async function atender(efectosJson) {
  for (const efecto of JSON.parse(efectosJson)) {
    const pedido = efecto.PedirRango;
    if (!pedido) {
      mostrarError(`efecto desconocido: ${JSON.stringify(efecto)}`);
      continue;
    }
    const fila = (await datos)[String(Math.round(pedido.carga_kg))];
    enviar(
      fila
        ? { Datos: { ficha: pedido.ficha, descripcion: fila.descripcion, rango: fila.rango } }
        : { DatosFallidos: { ficha: pedido.ficha, motivo: 'SinConexion' } },
    );
  }
}

function pedirCuadro() {
  if (!cuadroPedido) {
    cuadroPedido = true;
    requestAnimationFrame(dibujar);
  }
}

function dibujar() {
  cuadroPedido = false;
  const t = ahora();
  try {
    const prims = decodificar(estudio.cuadro(t));
    ctx.fillStyle = FONDO;
    ctx.fillRect(0, 0, lienzo.width, lienzo.height);
    pintar(ctx, prims);
    const reproduciendo = estudio.reproduciendo();
    botonReproducir.textContent = reproduciendo ? '❚❚ PAUSA' : '▶ REPRODUCIR';
    if (reproduciendo) deslizador.value = estudio.profundidad(t);
    if (reproduciendo || t < dibujarHasta) pedirCuadro();
  } catch (e) {
    mostrarError(e);
  }
}

// Marks the pressed button of a group (`data-grupo`) once its action is taken.
function marcar(boton) {
  for (const b of document.querySelectorAll(`[data-grupo="${boton.dataset.grupo}"]`)) {
    b.setAttribute('aria-pressed', String(b === boton));
  }
}

// The muscle card (69-f2b1) opens only in the muscle layer, and a layer
// change closes it: the picker follows, until touch picks a muscle (69-g2).
for (const boton of document.querySelectorAll('[data-capa]')) {
  boton.addEventListener('click', () => {
    // The same layer again changes nothing, and keeps the card.
    const cambia = boton.getAttribute('aria-pressed') !== 'true';
    if (enviar({ Capa: boton.dataset.capa }) && cambia) {
      marcar(boton);
      tarjeta.disabled = boton.dataset.capa !== 'Musculo';
      tarjeta.value = '';
    }
  });
}
// One sheet at a time (§2.4): a card closes «Cómo se calcula», and the
// sheet closes the card.
tarjeta.addEventListener('change', () => {
  if (enviar({ Elegir: tarjeta.value || null }) && tarjeta.value) {
    botonHoja.setAttribute('aria-pressed', 'false');
  }
});
botonHoja.addEventListener('click', () => {
  const abrir = botonHoja.getAttribute('aria-pressed') !== 'true';
  if (enviar({ Hoja: abrir })) {
    botonHoja.setAttribute('aria-pressed', String(abrir));
    if (abrir) tarjeta.value = '';
  }
});
for (const boton of document.querySelectorAll('[data-carga]')) {
  boton.addEventListener('click', () => {
    if (enviar({ Carga: Number(boton.dataset.carga) })) marcar(boton);
  });
}
deslizador.addEventListener('input', () => enviar({ Profundidad: Number(deslizador.value) }));
botonReproducir.addEventListener('click', () => enviar(estudio?.reproduciendo() ? 'Pausar' : 'Reproducir'));
document.getElementById('vista-inicial').addEventListener('click', () => enviar('VistaInicial'));

// Drag to turn, tap to touch (SPEC-0069 §2.4: the host tells them apart).
// A drag starts once the pointer has moved `UMBRAL` CSS px; from then on the
// canvas's on-screen width is one full turn, each move sending the turn
// since the last one. A release before that is a tap, at canvas px.
const UMBRAL = 6;
let inicioX = null;
let inicioY = null;
let ultimoX = null;
let arrastra = false;
lienzo.addEventListener('pointerdown', (e) => {
  inicioX = e.clientX;
  inicioY = e.clientY;
  ultimoX = e.clientX;
  arrastra = false;
  lienzo.setPointerCapture(e.pointerId);
});
lienzo.addEventListener('pointermove', (e) => {
  if (ultimoX === null) return;
  if (!arrastra && Math.hypot(e.clientX - inicioX, e.clientY - inicioY) < UMBRAL) return;
  arrastra = true;
  const dx = e.clientX - ultimoX;
  ultimoX = e.clientX;
  if (dx !== 0) enviar({ Girar: (dx / lienzo.getBoundingClientRect().width) * 2 * Math.PI });
});
// The picker and the sheet's button follow what a tap opened or closed.
function sincronizar() {
  tarjeta.value = estudio.tarjeta() ?? '';
  botonHoja.setAttribute('aria-pressed', String(estudio.hoja()));
}
lienzo.addEventListener('pointerup', (e) => {
  const toque = ultimoX !== null && !arrastra;
  ultimoX = null;
  if (!toque) return;
  const r = lienzo.getBoundingClientRect();
  const x_px = ((e.clientX - r.left) / r.width) * lienzo.width;
  const y_px = ((e.clientY - r.top) / r.height) * lienzo.height;
  if (enviar({ Tocar: { x_px, y_px } })) sincronizar();
});
lienzo.addEventListener('pointercancel', () => {
  ultimoX = null;
});

try {
  await init();
  estudio = new Estudio('back_squat', CARGA_INICIAL, 'App');
  atender(estudio.efectos()).catch(mostrarError);
  pedirCuadro();
} catch (e) {
  mostrarError(e);
}
