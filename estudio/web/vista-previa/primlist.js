// The frame's binary list (SPEC-0069 §2.13a): decode it, paint it with
// Canvas 2D. It mirrors `estudio::primlist::decodificar`, the contract.

const VERSION = 1;
const ALINEACION = ['left', 'center', 'right']; // motoreel's Align, in order

// Image units (x right, y up, centred) to canvas px on the 1080-wide canvas.
// Mirrors `estudio::reparto::ESCALA` and `reparto::px`; change together.
const ESCALA = 600;
const px = (x) => x * ESCALA + 540;
const py = (y) => 960 - y * ESCALA;

// One decoder for every text: fatal on bad UTF-8, and a leading U+FEFF is
// kept as text, as Rust's `str::from_utf8` keeps it.
const UTF8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

// A cursor over the bytes that refuses to read past their end.
class Lector {
  constructor(bytes) {
    this.vista = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    this.bytes = bytes;
    this.pos = 0;
  }

  tomar(n) {
    if (this.pos + n > this.vista.byteLength) {
      throw new Error(`primlist truncada en el byte ${this.pos}`);
    }
    const en = this.pos;
    this.pos += n;
    return en;
  }

  u8() { return this.vista.getUint8(this.tomar(1)); }
  u32() { return this.vista.getUint32(this.tomar(4), true); }
  f32() { return this.vista.getFloat32(this.tomar(4), true); }
  punto() { return { x: this.f32(), y: this.f32() }; }

  // `n` items read by `leer`; a count beyond the bytes left fails on the
  // first missing item, never by allocating `n` up front.
  lista(n, leer) {
    const items = [];
    for (let i = 0; i < n; i++) items.push(leer());
    return items;
  }

  texto(n) {
    const en = this.tomar(n);
    return UTF8.decode(this.bytes.subarray(en, en + n));
  }
}

function leerColor(l) {
  return { r: l.u8(), g: l.u8(), b: l.u8() };
}

function leerEstilo(l) {
  const estilo = { trazo: leerColor(l), ancho: l.f32(), alfa: l.f32(), relleno: null };
  const tipo = l.u8();
  if (tipo === 1) {
    estilo.relleno = { color: leerColor(l), alfa: l.f32() };
  } else if (tipo !== 0) {
    throw new Error(`relleno desconocido: ${tipo}`);
  }
  return estilo;
}

function leerSegmento(l) {
  const tag = l.u8();
  if (tag === 0) return { tipo: 'linea', fin: l.punto() };
  if (tag === 1) return { tipo: 'cubica', c1: l.punto(), c2: l.punto(), fin: l.punto() };
  throw new Error(`segmento desconocido: ${tag}`);
}

function leerSubtrazo(l) {
  const inicio = l.punto();
  const cerrado = l.u8();
  if (cerrado > 1) throw new Error(`«closed» no es 0 ni 1: ${cerrado}`);
  return { inicio, cerrado: cerrado === 1, segmentos: l.lista(l.u32(), () => leerSegmento(l)) };
}

function leerPrim(l) {
  const clase = l.u8();
  // The kind is judged before the style is read, as Rust judges it.
  if (clase > 5) throw new Error(`primitiva desconocida: ${clase}`);
  const estilo = leerEstilo(l);
  switch (clase) {
    case 0:
      return { clase: 'punto', estilo, en: l.punto() };
    case 1:
      return { clase: 'segmento', estilo, a: l.punto(), b: l.punto() };
    case 2:
      return { clase: 'polilinea', estilo, puntos: l.lista(l.u32(), () => l.punto()) };
    case 3:
      // The count is of segments (pairs), as motoreel's `Edges.segments`.
      return { clase: 'aristas', estilo, pares: l.lista(l.u32(), () => [l.punto(), l.punto()]) };
    case 4: {
      const en = l.punto();
      const tamano = l.f32();
      const a = l.u8();
      if (a >= ALINEACION.length) throw new Error(`alineación desconocida: ${a}`);
      const cara = l.u32();
      return { clase: 'texto', estilo, en, tamano, alineacion: ALINEACION[a], cara, texto: l.texto(l.u32()) };
    }
    default: // 5, the only kind left
      return { clase: 'trazo', estilo, subtrazos: l.lista(l.u32(), () => leerSubtrazo(l)) };
  }
}

/**
 * Decodes one frame.
 *
 * @param {Uint8Array} bytes the list as `Estudio.cuadro` returns it.
 * @returns {Array<object>} the primitives, in paint order.
 * @throws {Error} on a truncated list (the 5-byte header is read whole
 *   before its version is judged), a version other than 1, an unknown
 *   kind, fill, align, closing byte or segment tag, invalid UTF-8, or
 *   trailing bytes.
 */
export function decodificar(bytes) {
  const l = new Lector(bytes);
  const version = l.u8();
  const n = l.u32();
  if (version !== VERSION) throw new Error(`versión de primlist desconocida: ${version}`);
  const prims = l.lista(n, () => leerPrim(l));
  if (l.pos !== bytes.byteLength) {
    throw new Error(`primlist con ${bytes.byteLength - l.pos} bytes de sobra`);
  }
  return prims;
}

const css = ({ r, g, b }) => `rgb(${r},${g},${b})`;

// Strokes as motoreel's SVG sink draws them: round caps and joins.
function trazar(ctx, estilo) {
  if (estilo.ancho === 0 || estilo.alfa === 0) return;
  ctx.globalAlpha = estilo.alfa;
  ctx.strokeStyle = css(estilo.trazo);
  ctx.lineWidth = estilo.ancho * ESCALA;
  ctx.stroke();
}

function pintarTrazo(ctx, { subtrazos, estilo }) {
  ctx.beginPath();
  for (const s of subtrazos) {
    ctx.moveTo(px(s.inicio.x), py(s.inicio.y));
    for (const g of s.segmentos) {
      if (g.tipo === 'linea') {
        ctx.lineTo(px(g.fin.x), py(g.fin.y));
      } else {
        ctx.bezierCurveTo(px(g.c1.x), py(g.c1.y), px(g.c2.x), py(g.c2.y), px(g.fin.x), py(g.fin.y));
      }
    }
    if (s.cerrado) ctx.closePath();
  }
  // Fill, then stroke (SVG's paint order). Canvas fills every subpath as
  // closed, which is the contract; the stroke closes only where `closed`.
  const relleno = estilo.relleno;
  if (relleno && relleno.alfa !== 0) {
    ctx.globalAlpha = relleno.alfa;
    ctx.fillStyle = css(relleno.color);
    ctx.fill('nonzero');
  }
  trazar(ctx, estilo);
}

function pintarPrim(ctx, p) {
  const { estilo } = p;
  switch (p.clase) {
    case 'punto':
      if (estilo.ancho === 0 || estilo.alfa === 0) return;
      ctx.beginPath();
      ctx.arc(px(p.en.x), py(p.en.y), (estilo.ancho * ESCALA) / 2, 0, 2 * Math.PI);
      ctx.globalAlpha = estilo.alfa;
      ctx.fillStyle = css(estilo.trazo);
      ctx.fill();
      return;
    case 'segmento':
      ctx.beginPath();
      ctx.moveTo(px(p.a.x), py(p.a.y));
      ctx.lineTo(px(p.b.x), py(p.b.y));
      trazar(ctx, estilo);
      return;
    case 'polilinea':
      ctx.beginPath();
      p.puntos.forEach((q, i) => (i === 0 ? ctx.moveTo(px(q.x), py(q.y)) : ctx.lineTo(px(q.x), py(q.y))));
      trazar(ctx, estilo);
      return;
    case 'aristas':
      ctx.beginPath();
      for (const [a, b] of p.pares) {
        ctx.moveTo(px(a.x), py(a.y));
        ctx.lineTo(px(b.x), py(b.y));
      }
      trazar(ctx, estilo);
      return;
    case 'texto':
      // The Estudio sets its text as paths; this only keeps the format whole.
      // `cara` indexes the sink's font registry, which the page lacks.
      ctx.globalAlpha = estilo.alfa;
      ctx.fillStyle = css(estilo.trazo);
      ctx.font = `${p.tamano * ESCALA}px sans-serif`;
      ctx.textAlign = p.alineacion;
      ctx.textBaseline = 'alphabetic';
      ctx.fillText(p.texto, px(p.en.x), py(p.en.y));
      return;
    case 'trazo':
      pintarTrazo(ctx, p);
      return;
  }
}

/**
 * Paints decoded primitives, in order, onto a 1080 × 2215 canvas context.
 *
 * @param {CanvasRenderingContext2D} ctx the target; its state is restored.
 * @param {Array<object>} prims what `decodificar` returned.
 */
export function pintar(ctx, prims) {
  ctx.save();
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  for (const p of prims) pintarPrim(ctx, p);
  ctx.restore();
}
