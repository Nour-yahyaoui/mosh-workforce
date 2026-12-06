/**
 * Pompei Explainer — long animation renderer (Blueprint OS) — v2
 *
 * Rebuilt to match the ~3:01 ElevenLabs voiceover, at a slower pace, with
 * stronger typing, following the user's "long videos" notes in the
 * video-maker skill (the-video-maker / dlong-videos):
 *
 *   - Longer, slower, more detailed scenes (181 s, 9 scenes @ 30 fps).
 *   - Char-by-char typewriter with a blinking cursor on titles and code
 *     blocks (the "better typing" request), ported from the approved
 *     javascript-dlong-source-v3 reference (Editor / Typed components).
 *   - Anchored WordStream captions: the current word grows in (0.78 -> 1),
 *     older words turn white and shrink + fade OUT IN PLACE (no slide left)
 *     — R-005 rule from the skill notes.
 *   - Smooth crossfade transitions between scenes, NO black screen.
 *   - Slow zoom in/out on content (peak ~1.045x); captions/header excluded.
 *   - Staggered intros, schematic diagrams, progress bar.
 *   - Voiceover muxed as the main track, with keyboard-typing and zoom SFX
 *     from the user's effects folder placed under the voice.
 *
 * Drawn with @napi-rs/canvas, frames written as PNG, assembled + mixed to
 * H.264 MP4 with ffmpeg.
 */
const { createCanvas } = require('@napi-rs/canvas')
const { spawnSync } = require('child_process')
const fs = require('fs')
const path = require('path')

const FPS = 30
const W = 1280
const H = 720

// ---- Scene timing: 9 scenes, total 181 s (matches the 3:01 voiceover) ----
const DUR_S = [17, 19, 19, 23, 27, 20, 18, 16, 22]
const SECN = DUR_S.map((d) => d * FPS)
const START = []
let acc = 0
for (const n of SECN) {
  START.push(acc)
  acc += n
}
const TOTAL = acc // 5430 frames = 181 s
const TRANSITION = 12 // crossfade frames (~0.4 s)

// ---- Blueprint OS palette ----
const C = {
  bg: '#0a1322',
  bg2: '#0d1a2e',
  panel: '#122036',
  panel2: '#0f1a2b',
  edge: '#21405e',
  grid: '#16273c',
  text: '#e8f0fb',
  muted: '#7e93b0',
  faint: '#54687f',
  cyan: '#22d3ee',
  blue: '#3b82f6',
  sky: '#7dd3fc',
  green: '#34d399',
  amber: '#fbbf24',
  white: '#f5f9ff',
}

// ---- math / easing ----
const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const lerp = (a, b, t) => a + (b - a) * t
const easeOut = (t) => 1 - Math.pow(1 - t, 3)
const easeInOut = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2)
// eased 0->1 over [a,b] frames, clamped
const seg = (f, a, b, x = 0, y = 1, e = easeOut) => {
  if (f <= a) return x
  if (f >= b) return y
  return lerp(x, y, e((f - a) / (b - a)))
}

// ---- fonts / text ----
const setFont = (ctx, size, weight = 400, family = 'sans-serif') => {
  ctx.font = `${weight} ${size}px ${family}`
}
function text(ctx, s, x, y, o = {}) {
  setFont(ctx, o.size || 24, o.weight || 400, o.family || 'sans-serif')
  ctx.fillStyle = o.color || C.text
  ctx.textAlign = o.align || 'left'
  ctx.textBaseline = o.baseline || 'alphabetic'
  ctx.fillText(s, x, y)
}
function measure(ctx, s, size, weight, family) {
  setFont(ctx, size, weight, family)
  return ctx.measureText(s).width
}

// ---- primitives ----
function rr(ctx, x, y, w, h, r) {
  const rad = Math.min(r, w / 2, h / 2)
  ctx.beginPath()
  ctx.moveTo(x + rad, y)
  ctx.arcTo(x + w, y, x + w, y + h, rad)
  ctx.arcTo(x + w, y + h, x, y + h, rad)
  ctx.arcTo(x, y + h, x, y, rad)
  ctx.arcTo(x, y, x + w, y, rad)
  ctx.closePath()
}
function panel(ctx, x, y, w, h, o = {}) {
  ctx.save()
  rr(ctx, x, y, w, h, o.r || 14)
  ctx.fillStyle = o.fill || C.panel
  ctx.fill()
  if (o.stroke !== false) {
    ctx.lineWidth = o.lw || 2
    ctx.strokeStyle = o.stroke || C.edge
    ctx.stroke()
  }
  if (o.shadow) {
    ctx.restore()
    ctx.save()
    rr(ctx, x, y, w, h, o.r || 14)
    ctx.fillStyle = o.shadow
    // offset hard shadow drawn behind
  }
  ctx.restore()
}
function node(ctx, x, y, r, fill, stroke, glow) {
  if (glow) {
    ctx.save()
    ctx.shadowColor = glow
    ctx.shadowBlur = 22
    ctx.beginPath()
    ctx.arc(x, y, r, 0, Math.PI * 2)
    ctx.fillStyle = fill
    ctx.fill()
    ctx.restore()
  }
  ctx.beginPath()
  ctx.arc(x, y, r, 0, Math.PI * 2)
  ctx.fillStyle = fill
  ctx.fill()
  if (stroke) {
    ctx.lineWidth = 2.5
    ctx.strokeStyle = stroke
    ctx.stroke()
  }
}
function arrow(ctx, x1, y1, x2, y2, color, lw = 2) {
  ctx.save()
  ctx.strokeStyle = color
  ctx.fillStyle = color
  ctx.lineWidth = lw
  const a = Math.atan2(y2 - y1, x2 - x1)
  const head = 9
  ctx.beginPath()
  ctx.moveTo(x1, y1)
  ctx.lineTo(x2 - head * 0.7 * Math.cos(a), y2 - head * 0.7 * Math.sin(a))
  ctx.stroke()
  ctx.beginPath()
  ctx.moveTo(x2, y2)
  ctx.lineTo(x2 - head * Math.cos(a - 0.4), y2 - head * Math.sin(a - 0.4))
  ctx.lineTo(x2 - head * Math.cos(a + 0.4), y2 - head * Math.sin(a + 0.4))
  ctx.closePath()
  ctx.fill()
  ctx.restore()
}

// ---- typewriter (char-by-char + blinking block cursor) ----
// Reveals text one character at a time. Returns chars shown.
function typed(ctx, s, f, t0, x, y, o = {}) {
  const sp = o.speed || 1.2
  const n = clamp(Math.floor((f - t0) * sp), 0, s.length)
  setFont(ctx, o.size || 28, o.weight || 700, o.family || 'sans-serif')
  ctx.textAlign = 'left'
  ctx.textBaseline = 'alphabetic'
  ctx.fillStyle = o.color || C.text
  ctx.fillText(s.slice(0, n), x, y)
  if (n > 0 && n < s.length && f >= t0 && Math.sin(f / 7) > 0) {
    const cw = ctx.measureText(s.slice(0, n)).width
    ctx.fillStyle = o.cursor || C.cyan
    ctx.fillRect(x + cw + 3, y - (o.size || 28) * 0.78, 3, (o.size || 28) * 1.0)
  }
  return n
}

// simple code colorizer -> [{t,c}]
function colorize(s) {
  const kw = /^(function|return|const|let|var|if|else|for|await|async|import|from|class|def|console|log|new|true|false|null|undefined)$/
  return s.split(/("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\/\/[^\n]*|[A-Za-z_]\w*|\d+(?:\.\d+)?|[^\sA-Za-z_0-9]+)/g)
    .filter((v) => v !== '')
    .map((v) => {
      let c = C.text
      if (/^"/.test(v) || /^'/.test(v)) c = C.amber
      else if (kw.test(v)) c = C.sky
      else if (/^\d/.test(v)) c = C.green
      else if (/^\/\//.test(v)) c = C.faint
      else if (v === '>' || v === '{' || v === '}' || v === '(' || v === ')' || v === ';' || v === ',') c = C.cyan
      return { t: v, c }
    })
}
// typed code line with per-line start; draws line number + cursor on active line
function codeBlock(ctx, lines, f, t0, x, y, o = {}) {
  const size = o.size || 22
  const lh = size * 1.7
  const sp = o.speed || 1.1
  setFont(ctx, size * 0.62, 400, 'monospace')
  ctx.textBaseline = 'alphabetic'
  let activeLine = -1
  for (let i = 0; i < lines.length; i++) {
    const lineStart = t0 + (lines[i].t || 0) * FPS
    const n = clamp(Math.floor((f - lineStart) * sp), 0, lines[i].s.length)
    const ly = y + i * lh
    // line number
    setFont(ctx, size * 0.62, 400, 'monospace')
    ctx.fillStyle = C.faint
    ctx.textAlign = 'right'
    ctx.fillText(String(i + 1).padStart(2, '0'), x - 16, ly)
    // typed colored chars
    const rev = lines[i].s.slice(0, n)
    setFont(ctx, size, o.weight || 500, 'monospace')
    ctx.textAlign = 'left'
    let cx = x
    for (const p of colorize(rev)) {
      ctx.fillStyle = p.c
      ctx.fillText(p.t, cx, ly)
      cx += ctx.measureText(p.t).width
    }
    if (n > 0 && n < lines[i].s.length && f >= lineStart) activeLine = i
  }
  // cursor on the active (last incomplete) line
  if (activeLine >= 0) {
    const lineStart = t0 + (lines[activeLine].t || 0) * FPS
    const n = clamp(Math.floor((f - lineStart) * sp), 0, lines[activeLine].s.length)
    const rev = lines[activeLine].s.slice(0, n)
    setFont(ctx, size, o.weight || 500, 'monospace')
    let cx = x
    for (const p of colorize(rev)) cx += ctx.measureText(p.t).width
    const ly = y + activeLine * lh
    if (Math.sin(f / 7) > 0) {
      ctx.fillStyle = C.cyan
      ctx.fillRect(cx + 2, ly - size * 0.78, 3, size)
    }
  }
}

// ---- captions (anchored WordStream, R-005: shrink + fade in place) ----
function makeCaptions(text, sceneStart, durFrames) {
  const lead = 8
  const tail = 10
  const words = text.split(/\s+/).filter(Boolean)
  const span = durFrames - lead - tail
  const slot = words.length ? span / words.length : durFrames
  return {
    words: words.map((w, k) => ({
      w,
      start: sceneStart + lead + Math.round(k * slot),
      end: sceneStart + lead + Math.round((k + 1) * slot) - Math.round(slot * 0.15),
    })),
  }
}
function drawCaptions(ctx, f, caps) {
  const words = caps.words
  const active = words.findLastIndex((w) => f >= w.start)
  if (active < 0) return
  // fade captions in at scene start / out near end
  if (f < caps.words[0].start) return
  const barW = 900
  const barH = 92
  const bx = (W - barW) / 2
  const by = H - 132
  // group window: active + up to 2 before + 1 exiting
  const win = []
  for (let k = Math.max(0, active - 3); k <= active; k++) win.push(k)
  // measure
  const items = win.map((k) => {
    const w = words[k]
    return { k, w, width: measure(ctx, w.w, 40, 700, 'sans-serif') }
  })
  const gap = 18
  const total = items.reduce((a, b) => a + b.width, 0) + gap * (items.length - 1)
  let cx = (W - total) / 2
  ctx.save()
  rr(ctx, bx, by, barW, barH, 16)
  ctx.fillStyle = 'rgba(8,16,28,0.82)'
  ctx.fill()
  ctx.lineWidth = 2
  ctx.strokeStyle = 'rgba(34,211,238,0.35)'
  ctx.stroke()
  ctx.restore()
  for (const it of items) {
    const isActive = it.k === active
    const enter = seg(f, it.w.start, it.w.start + 8, 0.78, 1, easeOut)
    const age = active - it.k // how many words ago
    let exit = 0
    if (age > 2) exit = clamp(age - 2, 0, 1)
    const scale = enter * (1 - 0.32 * exit)
    const op = (isActive ? 1 : 1) * enter * (1 - exit)
    ctx.save()
    ctx.globalAlpha = clamp(op, 0, 1)
    ctx.translate(cx + it.width / 2, by + barH / 2)
    ctx.scale(scale, scale)
    setFont(ctx, 40, 700, 'sans-serif')
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'
    ctx.fillStyle = isActive ? C.cyan : C.white
    ctx.fillText(it.w.w, 0, 2)
    ctx.restore()
    cx += it.width + gap
  }
}

// ---- background ----
function drawBackground(ctx, f) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  // radial glow
  const g = ctx.createRadialGradient(W / 2, 120, 40, W / 2, 120, 620)
  g.addColorStop(0, 'rgba(34,211,238,0.10)')
  g.addColorStop(1, 'rgba(34,211,238,0)')
  ctx.fillStyle = g
  ctx.fillRect(0, 0, W, H)
  // blueprint grid
  ctx.save()
  ctx.strokeStyle = 'rgba(56,130,170,0.10)'
  ctx.lineWidth = 1
  const off = (f * 0.25) % 48
  for (let x = -off; x < W; x += 48) {
    ctx.beginPath()
    ctx.moveTo(x, 0)
    ctx.lineTo(x, H)
    ctx.stroke()
  }
  for (let y = -off; y < H; y += 48) {
    ctx.beginPath()
    ctx.moveTo(0, y)
    ctx.lineTo(W, y)
    ctx.stroke()
  }
  // accent vertical rules
  ctx.strokeStyle = 'rgba(34,211,238,0.18)'
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(64, 0)
  ctx.lineTo(64, H)
  ctx.moveTo(W - 64, 0)
  ctx.lineTo(W - 64, H)
  ctx.stroke()
  ctx.restore()
}

// ---- header + progress ----
function drawHeader(ctx, f, i, kicker, title) {
  // top bar
  ctx.save()
  ctx.fillStyle = 'rgba(10,19,34,0.55)'
  ctx.fillRect(0, 0, W, 70)
  ctx.strokeStyle = 'rgba(34,211,238,0.18)'
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(0, 70)
  ctx.lineTo(W, 70)
  ctx.stroke()
  ctx.restore()
  const p = seg(f, 0, 18, 0, 1)
  ctx.save()
  ctx.globalAlpha = p
  text(ctx, 'POMPEI', 64, 44, { size: 24, weight: 700, color: C.cyan })
  text(ctx, ' / AI WORKFORCE OPERATING SYSTEM', 64 + measure(ctx, 'POMPEI', 24, 700) + 8, 44, {
    size: 18,
    weight: 400,
    color: C.muted,
  })
  text(ctx, `0${i + 1} / 09`, W - 64, 44, { size: 18, weight: 700, color: C.faint, align: 'right' })
  ctx.restore()
  // kicker + title (staggered)
  const kt = seg(f, 24, 40, 0, 1)
  const tt = seg(f, 44, 66, 0, 1)
  ctx.save()
  ctx.globalAlpha = kt
  setFont(ctx, 20, 700, 'monospace')
  ctx.fillStyle = C.cyan
  ctx.textAlign = 'left'
  ctx.fillText(kicker, 64, 120)
  ctx.restore()
  ctx.save()
  ctx.globalAlpha = tt
  text(ctx, title, 64, 168, { size: 52, weight: 700, color: C.white })
  ctx.restore()
}
function drawProgress(ctx, f) {
  const y = H - 20
  ctx.save()
  ctx.fillStyle = 'rgba(255,255,255,0.06)'
  ctx.fillRect(64, y, W - 128, 4)
  ctx.fillStyle = C.cyan
  ctx.fillRect(64, y, (W - 128) * clamp(f / TOTAL, 0, 1), 4)
  ctx.restore()
}

// zoom wrapper for content (excludes captions/progress)
function withZoom(ctx, f, peak, start) {
  const s = 1 + peak * 0.045 * seg(f, start, start + SECN[zoomScene] - 6, 0, 1, easeInOut)
  ctx.save()
  ctx.translate(W / 2, H / 2)
  ctx.scale(s, s)
  ctx.translate(-W / 2, -H / 2)
}
let zoomScene = 0

// =====================================================================
// SCENES
// =====================================================================

// S0 — Intro
function S0(ctx, f) {
  drawBackground(ctx, f)
  const tx = W / 2
  // title typed char by char
  setFont(ctx, 120, 800, 'sans-serif')
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  const name = 'POMPEI'
  const n = clamp(Math.floor(f * 1.1), 0, name.length)
  ctx.fillStyle = C.white
  ctx.fillText(name.slice(0, n), tx, 300)
  if (n > 0 && n < name.length && Math.sin(f / 7) > 0) {
    const w = ctx.measureText(name.slice(0, n)).width
    ctx.fillStyle = C.cyan
    ctx.fillRect(tx + w / 2 + 6, 300 - 50, 4, 100)
  }
  // subtitle
  const sub = 'AI WORKFORCE OPERATING SYSTEM'
  const sp = seg(f, 48, 70, 0, 1)
  ctx.globalAlpha = sp
  setFont(ctx, 28, 500, 'monospace')
  ctx.fillStyle = C.sky
  ctx.fillText(sub, tx, 372)
  ctx.globalAlpha = 1
  // blueprint hub drawing progressively
  const hp = seg(f, 80, 200, 0, 1)
  ctx.save()
  ctx.globalAlpha = hp
  const cx = tx, cy = 470
  // orbit rings
  ctx.strokeStyle = 'rgba(34,211,238,0.35)'
  ctx.lineWidth = 2
  for (let r = 90; r <= 170; r += 40) {
    ctx.beginPath()
    ctx.arc(cx, cy, r, 0, Math.PI * 2)
    ctx.stroke()
  }
  // central node
  node(ctx, cx, cy, 30, C.cyan, C.white, C.cyan)
  // orbiting nodes
  const dots = 6
  for (let k = 0; k < dots; k++) {
    const a = (k / dots) * Math.PI * 2 + f * 0.01
    const rr2 = 130
    if (seg(f, 90 + k * 12, 120 + k * 12, 0, 1) > 0) {
      node(ctx, cx + Math.cos(a) * rr2, cy + Math.sin(a) * rr2, 10, C.blue, C.sky, C.blue)
    }
  }
  ctx.restore()
}

// S1 — The Problem
function S1(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 1, '01 / THE PROBLEM', 'A world of disconnected tools')
  const tools = ['Email', 'CRM', 'Database', 'Website', 'Apps', 'Projects']
  const cy = 380
  const spread = 460
  const startX = W / 2 - spread / 2
  // tangled lines first
  ctx.save()
  ctx.strokeStyle = 'rgba(239,68,68,0.30)'
  ctx.lineWidth = 2
  for (let i = 0; i < tools.length; i++)
    for (let j = i + 1; j < tools.length; j++) {
      if ((i + j) % 2 === 0) {
        const ax = startX + (i / (tools.length - 1)) * spread
        const bx = startX + (j / (tools.length - 1)) * spread
        ctx.beginPath()
        ctx.moveTo(ax, cy)
        ctx.bezierCurveTo(ax, cy - 90, bx, cy + 90, bx, cy)
        ctx.stroke()
      }
    }
  ctx.restore()
  // tool cards
  const slot = spread / (tools.length - 1)
  tools.forEach((t, i) => {
    const st = seg(f, 40 + i * 14, 70 + i * 14, 0, 1)
    const x = startX + i * slot
    const bob = Math.sin(f / 18 + i) * 6
    ctx.save()
    ctx.globalAlpha = st
    ctx.translate(x, cy + bob)
    panel(ctx, -84, -52, 168, 104, { fill: C.panel2, stroke: 'rgba(239,68,68,0.5)' })
    text(ctx, t, 0, 14, { size: 22, weight: 700, color: C.white, align: 'center' })
    ctx.restore()
  })
  // caption-ish typed line
  typed(ctx, 'Dozens of tools. No coordination.', f, 150, 64, 560, { size: 30, weight: 700, color: C.amber })
}

// S2 — The Answer
function S2(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 2, '02 / THE ANSWER', 'One ecosystem, one brain')
  const cx = W / 2, cy = 360
  const tools = ['Email', 'CRM', 'DB', 'Web', 'Apps']
  // hub forms
  const hp = seg(f, 40, 90, 0, 1)
  ctx.save()
  ctx.globalAlpha = hp
  node(ctx, cx, cy, 46, C.cyan, C.white, C.cyan)
  // label
  text(ctx, 'POMPEI', cx, cy + 70, { size: 22, weight: 700, color: C.sky, align: 'center' })
  ctx.restore()
  // spokes draw + tool chips
  const n = tools.length
  tools.forEach((t, i) => {
    const a = -Math.PI / 2 + (i - (n - 1) / 2) * 0.5
    const r = 230
    const tx = cx + Math.cos(a) * r
    const ty = cy + Math.sin(a) * r
    const draw = seg(f, 80 + i * 16, 120 + i * 16, 0, 1)
    if (draw > 0) {
      arrow(ctx, cx + Math.cos(a) * 50, cy + Math.sin(a) * 50, tx, ty, C.cyan, 2)
    }
    const ch = seg(f, 110 + i * 16, 145 + i * 16, 0, 1)
    ctx.save()
    ctx.globalAlpha = ch
    panel(ctx, tx - 70, ty - 44, 140, 88, { fill: C.panel2, stroke: C.edge })
    text(ctx, t, tx, ty + 8, { size: 22, weight: 700, color: C.white, align: 'center' })
    ctx.restore()
  })
  typed(ctx, 'Everything connects to one system.', f, 200, 64, 580, { size: 30, weight: 700, color: C.green })
}

// S3 — Central Brain (code typing)
function S3(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 3, '03 / THE CENTRAL BRAIN', 'The orchestrator plans the work')
  // left: brain node
  const cx = 250, cy = 360
  const pulse = 1 + 0.06 * Math.sin(f / 14)
  const bp = seg(f, 30, 80, 0, 1)
  ctx.save()
  ctx.globalAlpha = bp
  node(ctx, cx, cy, 56 * pulse, 'rgba(34,211,238,0.25)', C.cyan, C.cyan)
  node(ctx, cx, cy, 34, C.cyan, C.white, C.cyan)
  text(ctx, 'ORCHESTRATOR', cx, cy + 92, { size: 18, weight: 700, color: C.sky, align: 'center' })
  ctx.restore()
  // arrows to task boxes
  const tasks = ['Plan', 'Decompose', 'Delegate', 'Verify']
  tasks.forEach((t, i) => {
    const tx = cx + 150
    const ty = 200 + i * 90
    const d = seg(f, 90 + i * 18, 120 + i * 18, 0, 1)
    if (d > 0) arrow(ctx, cx + 56, cy, tx, ty, C.blue, 2)
    const cp = seg(f, 120 + i * 18, 150 + i * 18, 0, 1)
    ctx.save()
    ctx.globalAlpha = cp
    panel(ctx, tx - 70, ty - 34, 140, 68, { fill: C.panel2, stroke: C.edge })
    text(ctx, t, tx, ty + 8, { size: 22, weight: 700, color: C.white, align: 'center' })
    ctx.restore()
  })
  // right: code block typing
  panel(ctx, 560, 200, 640, 320, { fill: '#0c1830', stroke: C.edge, r: 14 })
  // header bar
  ctx.save()
  rr(ctx, 560, 200, 640, 46, 14)
  ctx.fillStyle = '#0a1322'
  ctx.fill()
  ctx.restore()
  text(ctx, '●  brain.js', 584, 232, { size: 18, weight: 700, color: C.faint, family: 'monospace' })
  text(ctx, 'ORCHESTRATION', 1140, 232, { size: 16, weight: 700, color: C.faint, align: 'right', family: 'monospace' })
  codeBlock(
    ctx,
    [
      { s: 'const brain = orchestrate(request)', t: 0.4 },
      { s: 'brain.plan(objective)            // understand', t: 3.0 },
      { s: 'const tasks = brain.decompose()   // split', t: 6.2 },
      { s: 'for (task of tasks) {', t: 9.4 },
      { s: '  brain.run(task)   // direct | tool | agent', t: 11.0 },
      { s: '}', t: 13.6 },
      { s: 'return brain.verify(result)', t: 14.4 },
    ],
    f,
    180,
    584,
    286,
    { size: 21 }
  )
}

// S4 — The Workforce
function S4(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 4, '04 / THE WORKFORCE', 'A team of specialized agents')
  const agents = ['Engineer', 'QA', 'Researcher', 'DevOps', 'Analyst', 'Communicator', 'Security', 'Operator']
  // central brain top
  const cx = W / 2, cy = 180
  const bp = seg(f, 20, 60, 0, 1)
  ctx.save()
  ctx.globalAlpha = bp
  node(ctx, cx, cy, 40, C.cyan, C.white, C.cyan)
  text(ctx, 'BRAIN', cx, cy + 70, { size: 18, weight: 700, color: C.sky, align: 'center' })
  ctx.restore()
  // grid of agents
  const cols = 4, rows = 2
  const gw = 240, gh = 110
  const totalW = cols * gw
  const startX = (W - totalW) / 2 + gw / 2
  const startY = 340
  agents.forEach((a, i) => {
    const r = Math.floor(i / cols), c = i % cols
    const x = startX + c * gw
    const y = startY + r * gh
    const st = seg(f, 70 + i * 22, 110 + i * 22, 0, 1)
    const dy = (1 - st) * 30
    ctx.save()
    ctx.globalAlpha = st
    // connector
    if (st > 0.2) arrow(ctx, cx, cy + 40, x, y - 30, 'rgba(59,130,246,0.5)', 1.5)
    panel(ctx, x - 96, y - 44 + dy, 192, 88, { fill: C.panel2, stroke: C.edge })
    node(ctx, x - 74, y - 12 + dy, 9, C.cyan, C.sky, C.cyan)
    text(ctx, a, x + 6, y + 4 + dy, { size: 22, weight: 700, color: C.white })
    ctx.restore()
  })
  typed(ctx, 'When a role is missing, Pompei engineers a new agent.', f, 360, 64, 590, { size: 26, weight: 700, color: C.amber })
}

// S5 — Tools & Factories
function S5(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 5, '05 / TOOLS & FACTORIES', 'Reusable tools, built automatically')
  // left: registry list typing
  panel(ctx, 64, 200, 480, 320, { fill: '#0c1830', stroke: C.edge, r: 14 })
  text(ctx, 'TOOL REGISTRY', 88, 238, { size: 18, weight: 700, color: C.sky, family: 'monospace' })
  const reg = ['search', 'fetch', 'deploy', 'analyze', 'notify', 'render']
  reg.forEach((t, i) => {
    const st = seg(f, 70 + i * 40, 110 + i * 40, 0, 1)
    ctx.save()
    ctx.globalAlpha = st
    ctx.fillStyle = C.green
    ctx.beginPath()
    ctx.arc(108, 286 + i * 42, 6, 0, Math.PI * 2)
    ctx.fill()
    text(ctx, t, 128, 292 + i * 42, { size: 24, weight: 600, color: C.text, family: 'monospace' })
    ctx.restore()
  })
  // right: factory assembling a tool
  const fx = 820, fy = 360
  const fp = seg(f, 40, 110, 0, 1)
  ctx.save()
  ctx.globalAlpha = fp
  // conveyor / assembly
  panel(ctx, fx - 150, fy - 70, 300, 140, { fill: C.panel2, stroke: C.edge })
  text(ctx, 'FACTORY', fx, fy - 30, { size: 18, weight: 700, color: C.amber, align: 'center', family: 'monospace' })
  // animated tool part
  const build = seg(f, 90, 200, 0, 1)
  const bx = fx - 90 + build * 120
  node(ctx, bx, fy + 25, 22, C.cyan, C.white, C.cyan)
  // arrows in
  arrow(ctx, fx - 130, fy + 25, bx - 30, fy + 25, C.blue, 2)
  ctx.restore()
  // code typing
  panel(ctx, 64, 540, 980, 120, { fill: '#0c1830', stroke: C.edge, r: 14 })
  text(ctx, '●  factory.js', 88, 578, { size: 16, weight: 700, color: C.faint, family: 'monospace' })
  codeBlock(
    ctx,
    [
      { s: 'const tool = factory.build("search")', t: 0.4 },
      { s: 'factory.test(tool)', t: 3.2 },
      { s: 'registry.register(tool)   // shared by all agents', t: 5.6 },
    ],
    f,
    150,
    88,
    614,
    { size: 21 }
  )
}

// S6 — Memory & Skills
function S6(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 6, '06 / MEMORY & SKILLS', 'Playbooks you reuse, rules you keep')
  // left: memory node + rule chips
  const mx = 260, my = 360
  const mp = seg(f, 30, 80, 0, 1)
  ctx.save()
  ctx.globalAlpha = mp
  node(ctx, mx, my, 48, C.green, C.white, C.green)
  text(ctx, 'MEMORY', mx, my + 78, { size: 18, weight: 700, color: C.sky, align: 'center' })
  ctx.restore()
  const rules = ['“this is good” → rule', '“remember X” → note', 'feedback → next time']
  rules.forEach((r, i) => {
    const st = seg(f, 90 + i * 40, 130 + i * 40, 0, 1)
    const y = 250 + i * 70
    ctx.save()
    ctx.globalAlpha = st
    arrow(ctx, mx, my - 48, 430, y, C.green, 2)
    panel(ctx, 430, y - 30, 320, 60, { fill: C.panel2, stroke: C.edge })
    text(ctx, r, 446, y + 6, { size: 20, weight: 600, color: C.white, family: 'monospace' })
    ctx.restore()
  })
  // right: skills as playbook cards
  text(ctx, 'SKILLS', 760, 220, { size: 18, weight: 700, color: C.amber, family: 'monospace' })
  const skills = ['research.md', 'deploy.md', 'review.md']
  skills.forEach((s, i) => {
    const st = seg(f, 120 + i * 45, 165 + i * 45, 0, 1)
    const y = 270 + i * 90
    ctx.save()
    ctx.globalAlpha = st
    panel(ctx, 760, y, 440, 74, { fill: C.panel2, stroke: C.edge })
    node(ctx, 786, y + 37, 8, C.amber, C.white, C.amber)
    text(ctx, s, 810, y + 44, { size: 24, weight: 700, color: C.white, family: 'monospace' })
    text(ctx, 'portable · composable · reusable', 1010, y + 44, { size: 16, weight: 400, color: C.muted, align: 'right' })
    ctx.restore()
  })
}

// S7 — Cloud & Contribution
function S7(ctx, f) {
  drawBackground(ctx, f)
  drawHeader(ctx, f, 7, '07 / CLOUD & CONTRIBUTION', 'Code contributed back to your repo')
  // cloud server
  const sx = 240, sy = 330
  const cp = seg(f, 30, 80, 0, 1)
  ctx.save()
  ctx.globalAlpha = cp
  panel(ctx, sx - 110, sy - 70, 220, 140, { fill: C.panel2, stroke: C.edge })
  text(ctx, 'CLOUD SERVER', sx, sy - 30, { size: 18, weight: 700, color: C.sky, align: 'center', family: 'monospace' })
  text(ctx, 'keys · AI gateway', sx, sy + 18, { size: 16, weight: 400, color: C.muted, align: 'center' })
  node(ctx, sx, sy + 45, 12, C.green, C.white, C.green)
  ctx.restore()
  // arrow to repo / PR
  const prx = 760, pry = 330
  const dp = seg(f, 90, 140, 0, 1)
  if (dp > 0) arrow(ctx, sx + 110, sy, prx - 120, pry, C.cyan, 2)
  // PR card
  const pp = seg(f, 130, 180, 0, 1)
  ctx.save()
  ctx.globalAlpha = pp
  panel(ctx, prx - 130, pry - 90, 280, 180, { fill: '#0c1830', stroke: C.cyan })
  text(ctx, 'PULL REQUEST', prx, pry - 50, { size: 18, weight: 700, color: C.cyan, align: 'center', family: 'monospace' })
  text(ctx, 'feat: new tool + agent', prx, pry - 6, { size: 22, weight: 700, color: C.white, align: 'center' })
  text(ctx, 'opened on GitHub →', prx, pry + 34, { size: 18, weight: 400, color: C.muted, align: 'center' })
  node(ctx, prx - 80, pry + 60, 9, C.green, C.white, C.green)
  text(ctx, 'reusable', prx - 58, pry + 64, { size: 16, weight: 600, color: C.green })
  ctx.restore()
  // code typing
  panel(ctx, 64, 540, 980, 120, { fill: '#0c1830', stroke: C.edge, r: 14 })
  text(ctx, '●  ship.sh', 88, 578, { size: 16, weight: 700, color: C.faint, family: 'monospace' })
  codeBlock(
    ctx,
    [
      { s: 'git add tool agent', t: 0.4 },
      { s: 'git commit -m "feat: new capability"', t: 3.0 },
      { s: 'gh pr create   // every session reuses it', t: 6.0 },
    ],
    f,
    150,
    88,
    614,
    { size: 21 }
  )
}

// S8 — Outro
function S8(ctx, f) {
  drawBackground(ctx, f)
  // big typed statements
  const a = seg(f, 20, 60, 0, 1)
  ctx.save()
  ctx.globalAlpha = a
  text(ctx, 'ONE REQUEST IN.', W / 2, 230, { size: 60, weight: 800, color: C.white, align: 'center' })
  const b = seg(f, 70, 120, 0, 1)
  ctx.globalAlpha = b
  text(ctx, 'A COORDINATED WORKFORCE OUT.', W / 2, 310, { size: 44, weight: 700, color: C.cyan, align: 'center' })
  ctx.restore()
  // chips
  const chips = ['PLAN', 'DELEGATE', 'EXECUTE', 'VERIFY', 'DELIVER']
  const cw = 170, gap = 18
  const total = chips.length * cw + (chips.length - 1) * gap
  let sx = (W - total) / 2
  const cy = 420
  chips.forEach((c, i) => {
    const st = seg(f, 150 + i * 22, 185 + i * 22, 0, 1)
    ctx.save()
    ctx.globalAlpha = st
    const dy = (1 - st) * 24
    panel(ctx, sx, cy - 36 + dy, cw, 72, { fill: i === 4 ? C.cyan : C.panel2, stroke: C.edge })
    text(ctx, c, sx + cw / 2, cy + 10 + dy, { size: 24, weight: 700, color: i === 4 ? '#062029' : C.white, align: 'center' })
    ctx.restore()
    sx += cw + gap
  })
  // repo link
  const lp = seg(f, 280, 330, 0, 1)
  ctx.save()
  ctx.globalAlpha = lp
  text(ctx, 'github.com/Nour-yahyaoui/pompei-workforce', W / 2, 540, {
    size: 24,
    weight: 700,
    color: C.sky,
    align: 'center',
    family: 'monospace',
  })
  text(ctx, 'POMPEI — THE AI WORKFORCE OPERATING SYSTEM', W / 2, 600, {
    size: 20,
    weight: 600,
    color: C.muted,
    align: 'center',
  })
  ctx.restore()
}

const SCENES = [S0, S1, S2, S3, S4, S5, S6, S7, S8]

// narration per scene (aligned to the ElevenLabs voiceover)
const NARRATION = [
  'Pompei is an AI Workforce Operating System. One brain. A growing workforce. One system.',
  'Every day, businesses run on dozens of disconnected tools — email, CRM, databases, websites, internal apps, project platforms. People drown in repetitive work, moving information between systems and coordinating operations by hand. Traditional automation needs rigid, predefined workflows. Traditional AI assistants answer questions, but they are not built to operate as an organized workforce.',
  'Pompei changes that. It brings everything together into one ecosystem. A central brain understands your request, plans the work, and coordinates a dynamic workforce of specialized agents.',
  'The central brain is the orchestrator. It receives a request and understands the objective, asking for clarification when it is needed. It decomposes the request into smaller tasks, identifies dependencies, and decides for each one whether to execute directly, use a reusable tool, or delegate to a specialized agent. It manages parallel work, handles failures, verifies results against the original request, and delivers the final outcome.',
  'The workforce is a team of specialized agents. An engineer writes and tests real code. QA reviews and verifies correctness. A researcher gathers and summarizes information. DevOps handles deployment and infrastructure. An analyst turns data into insight. A communicator writes clear messages. Security reviews permissions and safe execution. And an operator orchestrates the workflows end to end. When a capability does not exist, Pompei engineers a new agent to fill the gap.',
  'Tools are reusable, shared across every agent through a central registry, so no agent reinvents the wheel. When a new capability is needed, the Tool and Agent factories build it, test it, and register it automatically.',
  'Skills are portable playbooks, reusable, composable how-to guides that define how to do a job well, loaded by intent and reused across tasks. A dedicated memory agent remembers reviews and instructions. Every time you say this is good, it becomes a rule for next time.',
  'The cloud server holds your keys and secures the AI gateway. When Pompei builds a new tool or agent, it contributes the code back to your repository by opening a pull request, so every capability is reusable by every future session.',
  'Pompei is not about adapting your business to AI. It is about building an AI workforce around your business. One request in. A coordinated workforce out. Plan, delegate, execute, verify, deliver. Pompei. The AI Workforce Operating System.',
]
const CAPS = NARRATION.map((t, i) => makeCaptions(t, START[i], SECN[i]))

// =====================================================================
// RENDER
// =====================================================================
const OUT_DIR = path.join(__dirname, 'frames')
const OUT_MP4 = path.join(__dirname, 'out', 'pompei.mp4')

function render() {
  fs.mkdirSync(OUT_DIR, { recursive: true })
  fs.mkdirSync(path.join(__dirname, 'out'), { recursive: true })
  // clean old frames
  if (fs.existsSync(OUT_DIR)) {
    for (const f of fs.readdirSync(OUT_DIR)) fs.unlinkSync(path.join(OUT_DIR, f))
  }

  const main = createCanvas(W, H)
  const mctx = main.getContext('2d')
  const prev = createCanvas(W, H)
  const pctx = prev.getContext('2d')

  const t0 = Date.now()
  for (let f = 0; f < TOTAL; f++) {
    // find scene
    let si = 0
    for (let i = 0; i < START.length; i++) {
      if (f >= START[i]) si = i
    }
    const local = f - START[si]

    // determine transition blend
    const inTrans = si > 0 && local < TRANSITION
    const alpha = inTrans ? local / TRANSITION : 1

    // draw current scene (with subtle zoom on content)
    zoomScene = si
    mctx.clearRect(0, 0, W, H)
    // content with zoom (header + scene), captions outside
    const drawContent = () => {
      SCENES[si](mctx, local)
    }
    // apply a slow push-in zoom over each scene (excludes captions/progress)
    const peak = [0.5, 0.4, 0.5, 0.4, 0.45, 0.4, 0.4, 0.4, 0.5][si]
    if (peak > 0) {
      const s = 1 + peak * 0.045 * seg(local, 0, SECN[si] - 6, 0, 1, easeInOut)
      mctx.save()
      mctx.translate(W / 2, H / 2)
      mctx.scale(s, s)
      mctx.translate(-W / 2, -H / 2)
      drawContent()
      mctx.restore()
    } else {
      drawContent()
    }
    // captions (no zoom)
    drawCaptions(mctx, local, CAPS[si])
    drawProgress(mctx, f)

    // crossfade: blend previous frame
    if (inTrans) {
      mctx.save()
      mctx.globalAlpha = 1 - alpha
      mctx.drawImage(prev, 0, 0)
      mctx.restore()
    }

    // write frame
    const buf = main.toBuffer('image/png')
    fs.writeFileSync(path.join(OUT_DIR, `frame-${String(f).padStart(5, '0')}.png`), buf)

    // store for next transition
    pctx.clearRect(0, 0, W, H)
    pctx.drawImage(main, 0, 0)

    if (f % 300 === 0) {
      const sec = ((Date.now() - t0) / 1000).toFixed(1)
      console.log(`frame ${f}/${TOTAL} (${(f / FPS).toFixed(1)}s) scene ${si + 1} — ${sec}s elapsed`)
    }
  }
  console.log('frames written, encoding video…')

  // encode silent video from PNG sequence
  const ffmpeg = '/usr/local/lib/python3.11/dist-packages/imageio_ffmpeg/binaries/ffmpeg-linux-x86_64-v9.0.2'
  const silent = path.join(__dirname, 'out', 'pompei-silent.mp4')
  const enc = spawnSync(
    ffmpeg,
    [
      '-y',
      '-framerate', String(FPS),
      '-i', path.join(OUT_DIR, 'frame-%05d.png'),
      '-c:v', 'libx264',
      '-preset', 'medium',
      '-crf', '20',
      '-pix_fmt', 'yuv420p',
      '-movflags', '+faststart',
      silent,
    ],
    { stdio: 'inherit' }
  )
  if (enc.status !== 0) {
    console.error('video encode failed')
    process.exit(enc.status || 1)
  }

  // mux: voiceover + typing/zoom SFX under the voice
  const voiceover = path.join(__dirname, '..', 'web', 'docs', 'audio', 'pompei-voiceover.mp3')
  const typing = path.join(__dirname, 'sfx', 'typing.mp3')
  const zoom = path.join(__dirname, 'sfx', 'zoom.mp3')

  // SFX placements (ms) — typing under code-typing moments, zoom at scene starts
  const typingAt = [2200, 55600, 61500, 66000, 106200, 111800, 144600, 149300]
  const zoomAt = [100, 51200, 108200, 165400, 234400, 315400, 375400, 429400, 477400]

  const args = ['-y', '-i', silent, '-i', voiceover]
  const filt = [`[1:a]aformat=sample_fmts=fltp:sample_rates=44100:channel_layouts=stereo[vo]`]
  let idx = 2
  let mixLabels = ['vo']
  const all = []
  for (const t of typingAt) {
    args.push('-i', typing)
    filt.push(`[${idx}:a]adelay=${t}|${t},volume=0.32[ty${idx}]`)
    mixLabels.push(`ty${idx}`)
    all.push(idx)
    idx++
  }
  for (const t of zoomAt) {
    args.push('-i', zoom)
    filt.push(`[${idx}:a]adelay=${t}|${t},volume=0.16[zz${idx}]`)
    mixLabels.push(`zz${idx}`)
    all.push(idx)
    idx++
  }
  filt.push(`${mixLabels.map((x) => '[' + x + ']').join('')}amix=inputs=${mixLabels.length}:normalize=0[aout]`)
  args.push(
    '-filter_complex', filt.join(';'),
    '-map', '0:v',
    '-map', '[aout]',
    '-c:v', 'copy',
    '-c:a', 'aac',
    '-b:a', '192k',
    '-shortest',
    OUT_MP4
  )
  const mux = spawnSync(ffmpeg, args, { stdio: 'inherit' })
  if (mux.status !== 0) {
    console.error('audio mux failed')
    process.exit(mux.status || 1)
  }
  console.log('done ->', OUT_MP4)
}

render()
