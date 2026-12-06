/**
 * Pompei Explainer — animation renderer (Blueprint OS direction)
 *
 * Reproduces the Remotion composition (src/Scenes.tsx + src/index.tsx) in the
 * Blueprint OS visual language: deep blueprint-navy canvas, cyan schematic lines,
 * technical grid, annotated labels, square/minimal radii. Drawn with
 * @napi-rs/canvas, frames written as PNG, assembled to H.264 MP4 with ffmpeg.
 */
const { createCanvas } = require('@napi-rs/canvas')
const { spawn, spawnSync } = require('child_process')
const fs = require('fs')
const path = require('path')

const W = 1280
const H = 720
const FPS = 30

// ---- Blueprint OS palette (matches web/src/style.css + docs/STYLE.md) ----
const C = {
  bg: '#0a1628',
  bg2: '#081322',
  surface: '#0e1d33',
  surface2: '#122339',
  text: '#e2f6ff',
  muted: '#7fa8c9',
  faint: '#4d6b87',
  accent: '#22d3ee',
  accent2: '#38bdf8',
  grid: 'rgba(34, 211, 238, 0.12)',
  border: 'rgba(34, 211, 238, 0.45)'
}

const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const lerp = (a, b, t) => a + (b - a) * t
function spring(frame, fps, cfg = { damping: 14 }) {
  const omega = Math.sqrt(cfg.damping)
  const t = frame / fps
  return 1 - Math.exp(-omega * t) * Math.cos(omega * t * 1.2)
}
function interpolate(frame, stops, out) {
  if (frame <= stops[0]) return out[0]
  if (frame >= stops[stops.length - 1]) return out[out.length - 1]
  for (let i = 0; i < stops.length - 1; i++) {
    if (frame >= stops[i] && frame <= stops[i + 1]) {
      const t = (frame - stops[i]) / (stops[i + 1] - stops[i])
      return lerp(out[i], out[i + 1], t)
    }
  }
  return out[out.length - 1]
}

// ---- helpers ----
function drawGrid(ctx) {
  ctx.strokeStyle = 'rgba(34, 211, 238, 0.08)'
  ctx.lineWidth = 1
  const step = 40
  for (let x = 0; x <= W; x += step) {
    ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke()
  }
  for (let y = 0; y <= H; y += step) {
    ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(W, y); ctx.stroke()
  }
}
function rect(ctx, x, y, w, h) {
  ctx.beginPath()
  ctx.rect(x, y, w, h)
}
function node(ctx, x, y, w, h, label, sub) {
  ctx.fillStyle = C.bg2
  ctx.strokeStyle = C.accent
  ctx.lineWidth = 1.5
  rect(ctx, x, y, w, h)
  ctx.fill()
  ctx.stroke()
  ctx.fillStyle = C.text
  ctx.font = '700 20px "IBM Plex Mono", monospace'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillText(label, x + w / 2, y + (sub ? h / 2 - 10 : h / 2))
  if (sub) {
    ctx.fillStyle = C.faint
    ctx.font = '10px "IBM Plex Mono", monospace'
    ctx.fillText(sub, x + w / 2, y + h / 2 + 12)
  }
  ctx.textAlign = 'left'
  ctx.textBaseline = 'alphabetic'
}
function schematicLabel(ctx, text, x, y, align = 'left') {
  ctx.fillStyle = C.accent
  ctx.font = '700 13px "IBM Plex Mono", monospace'
  ctx.textAlign = align
  ctx.fillText(text, x, y)
  if (align === 'left') {
    ctx.strokeStyle = C.accent
    ctx.lineWidth = 1
    ctx.beginPath(); ctx.moveTo(x, y + 4); ctx.lineTo(x + ctx.measureText(text).width + 8, y + 4); ctx.stroke()
  }
}
function wire(ctx, x1, y1, x2, y2, dash = '6 5') {
  ctx.strokeStyle = C.accent
  ctx.globalAlpha = 0.5
  ctx.lineWidth = 1.5
  ctx.setLineDash(dash.split(' ').map(Number))
  ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke()
  ctx.setLineDash([])
  ctx.globalAlpha = 1
}

// ---- scenes ----
function drawIntro(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  drawGrid(ctx)

  const coreScale = clamp(spring(Math.max(0, frame - 6), FPS, { damping: 12 }), 0, 1.2)
  const titleOpacity = interpolate(frame, [18, 42], [0, 1])

  // pulse rings (square, schematic)
  for (let i = 0; i < 3; i++) {
    const start = 20 + i * 14
    const opacity = interpolate(frame, [start, start + 45], [0.5, 0])
    const scale = 1 + Math.max(0, frame - start) * 0.012
    const d = 200 * scale
    ctx.strokeStyle = C.accent
    ctx.globalAlpha = opacity
    ctx.lineWidth = 1.5
    ctx.strokeRect(W / 2 - d / 2, H / 2 - 20 - d / 2, d, d)
  }
  ctx.globalAlpha = 1

  // core node
  const cs = 130 * coreScale
  ctx.fillStyle = C.bg2
  ctx.strokeStyle = C.accent
  ctx.lineWidth = 2
  rect(ctx, W / 2 - cs / 2, H / 2 - 20 - cs / 2, cs, cs)
  ctx.fill(); ctx.stroke()
  // inner dashed frame
  ctx.setLineDash([6, 5])
  ctx.strokeRect(W / 2 - cs / 2 + 10, H / 2 - 20 - cs / 2 + 10, cs - 20, cs - 20)
  ctx.setLineDash([])
  ctx.fillStyle = C.accent
  ctx.font = `700 ${cs * 0.6}px "IBM Plex Mono", monospace`
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle'
  ctx.fillText('P', W / 2, H / 2 - 16)
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'

  // title block
  ctx.globalAlpha = titleOpacity
  ctx.textAlign = 'center'
  ctx.fillStyle = C.accent
  ctx.font = '16px "IBM Plex Mono", monospace'
  ctx.fillText('THE AI WORKFORCE OPERATING SYSTEM', W / 2, H / 2 + 60)
  ctx.fillStyle = C.text
  ctx.font = '700 68px "IBM Plex Mono", monospace'
  ctx.fillText('POMPEI', W / 2, H / 2 + 118)
  ctx.fillStyle = C.muted
  ctx.font = '16px "IBM Plex Mono", monospace'
  ctx.fillText('ONE BRAIN · A WORKFORCE · ONE SYSTEM', W / 2, H / 2 + 152)
  ctx.globalAlpha = 1
  ctx.textAlign = 'left'
}

function drawCentralBrain(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  drawGrid(ctx)
  const enter = clamp(spring(frame, FPS, { damping: 14 }), 0, 1)

  schematicLabel(ctx, '01 — THE CENTRAL BRAIN', 60, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px "IBM Plex Mono", monospace'
  ctx.textAlign = 'left'
  ctx.fillText('A SINGLE BRAIN UNDERSTANDS', 60, 158)
  ctx.fillText('EVERY REQUEST', 60, 202)

  // brain node with wires
  const d = 150 * enter
  const bx = W / 2 - d / 2, by = 300
  ctx.fillStyle = C.bg2
  ctx.strokeStyle = C.accent
  ctx.lineWidth = 2
  rect(ctx, bx, by, d, d)
  ctx.fill(); ctx.stroke()
  ctx.setLineDash([6, 5])
  ctx.strokeRect(bx + 12, by + 12, d - 24, d - 24)
  ctx.setLineDash([])
  ctx.fillStyle = C.accent
  ctx.font = `700 ${d * 0.5}px "IBM Plex Mono", monospace`
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle'
  ctx.fillText('🧠', W / 2, by + d / 2)

  // wires out to capability nodes
  const caps = ['UNDERSTAND', 'PLAN', 'DECIDE', 'ORCHESTRATE', 'VERIFY']
  const totalW = 5 * 160 + 4 * 24
  let sx = W / 2 - totalW / 2
  caps.forEach((c, i) => {
    const cx = sx + i * (160 + 24) + 80
    const cy = 560
    wire(ctx, W / 2, by + d, cx, cy)
    node(ctx, cx - 70, cy - 24, 140, 48, c)
    sx += 0
  })
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
}

function drawWorkforce(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  drawGrid(ctx)

  schematicLabel(ctx, '02 — THE WORKFORCE', 60, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px "IBM Plex Mono", monospace'
  ctx.fillText('SPECIALIZED AGENTS,', 60, 158)
  ctx.fillStyle = C.accent
  ctx.fillText('ORGANIZED TOGETHER', 60, 202)

  // central hub
  ctx.fillStyle = C.bg2
  ctx.strokeStyle = C.accent
  ctx.lineWidth = 2
  rect(ctx, 60, 280, 120, 120)
  ctx.fill(); ctx.stroke()
  ctx.fillStyle = C.accent
  ctx.font = '700 52px "IBM Plex Mono", monospace'
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle'
  ctx.fillText('P', 120, 342)

  // agent nodes
  const agents = ['ENG', 'QA', 'RES', 'OPS', 'ANA', 'COM', 'MED', 'DOC']
  const startDelay = 30
  const colX = 250
  const colW = (W - colX - 60) / 2
  agents.forEach((a, i) => {
    const col = i % 2
    const row = Math.floor(i / 2)
    const enter = clamp(spring(Math.max(0, frame - startDelay - i * 8), FPS, { damping: 16 }), 0, 1)
    const x = colX + col * colW + 12
    const y = 280 + row * 80
    wire(ctx, 180, 340, x + 60, y + 28)
    ctx.globalAlpha = enter
    ctx.translate(0, (1 - enter) * 30)
    node(ctx, x, y, colW - 24, 56, a, 'AGENT')
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.globalAlpha = 1
  })
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
}

function drawFactories(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  drawGrid(ctx)

  schematicLabel(ctx, '03 — EXTENSIBLE', 60, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px "IBM Plex Mono", monospace'
  ctx.fillText('WHEN A CAPABILITY IS', 60, 158)
  ctx.fillStyle = C.accent
  ctx.fillText('MISSING, POMPEI BUILDS IT', 60, 202)

  const blocks = [
    { id: 'F01', title: 'TOOL FACTORY', desc: 'builds + registers' },
    { id: 'F02', title: 'AGENT FACTORY', desc: 'builds new agents' },
    { id: 'F03', title: 'SKILL LAYER', desc: 'reusable playbooks' },
    { id: 'F04', title: 'MEMORY', desc: 'remembers reviews' }
  ]
  const colW = (W - 120 - 18) / 2
  blocks.forEach((b, i) => {
    const col = i % 2
    const row = Math.floor(i / 2)
    const enter = clamp(spring(Math.max(0, frame - i * 12), FPS, { damping: 15 }), 0, 1)
    const x = 60 + col * (colW + 18)
    const y = 280 + row * 160
    ctx.globalAlpha = enter
    ctx.translate(0, (1 - enter) * 30)
    ctx.fillStyle = C.surface
    ctx.strokeStyle = C.border
    ctx.lineWidth = 1
    rect(ctx, x, y, colW, 140)
    ctx.fill(); ctx.stroke()
    schematicLabel(ctx, b.id, x + 20, y + 30)
    ctx.fillStyle = C.text
    ctx.font = '700 22px "IBM Plex Mono", monospace'
    ctx.fillText(b.title, x + 20, y + 66)
    ctx.fillStyle = C.muted
    ctx.font = '14px "IBM Plex Mono", monospace'
    ctx.fillText(b.desc, x + 20, y + 96)
    // corner ticks
    ctx.strokeStyle = C.accent
    ctx.lineWidth = 1.5
    const t = 12
    ctx.beginPath()
    ctx.moveTo(x, y + t); ctx.lineTo(x, y); ctx.lineTo(x + t, y)
    ctx.moveTo(x + colW - t, y); ctx.lineTo(x + colW, y); ctx.lineTo(x + colW, y + t)
    ctx.moveTo(x, y + 140 - t); ctx.lineTo(x, y + 140); ctx.lineTo(x + t, y + 140)
    ctx.moveTo(x + colW - t, y + 140); ctx.lineTo(x + colW, y + 140); ctx.lineTo(x + colW, y + 140 - t)
    ctx.stroke()
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.globalAlpha = 1
  })
  ctx.textAlign = 'left'
}

function drawOutro(ctx, frame, total) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  drawGrid(ctx)
  const opacity = interpolate(frame, [total - 35, total - 12], [0, 1])
  const fadeOut = interpolate(frame, [total - 20, total], [1, 0])
  ctx.globalAlpha = opacity * fadeOut
  ctx.textAlign = 'center'
  ctx.fillStyle = C.accent
  ctx.font = '22px "IBM Plex Mono", monospace'
  ctx.fillText('BUILD AN AI WORKFORCE', W / 2, 350)
  ctx.fillStyle = C.text
  ctx.font = '700 60px "IBM Plex Mono", monospace'
  ctx.fillText('AROUND YOUR BUSINESS', W / 2, 418)
  ctx.fillStyle = C.muted
  ctx.font = '18px "IBM Plex Mono", monospace'
  ctx.fillText('POMPEI — THE AI WORKFORCE OPERATING SYSTEM', W / 2, 470)
  ctx.fillStyle = C.faint
  ctx.font = '15px "IBM Plex Mono", monospace'
  ctx.fillText('FOUNDED BY NOUR YAHYAOUI · TUNISIA', W / 2, 508)
  ctx.globalAlpha = 1
  ctx.textAlign = 'left'
}

function getFfmpeg() {
  try {
    return require('imageio-ffmpeg').getFFmpegExe()
  } catch (e) {
    const r = spawnSync('python3', ['-c', 'import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())'])
    return r.stdout.toString().trim()
  }
}

async function main() {
  const ffmpegPath = getFfmpeg()

  const scenes = [
    { draw: drawIntro, from: 0, dur: 90 },
    { draw: drawCentralBrain, from: 90, dur: 90 },
    { draw: drawWorkforce, from: 180, dur: 90 },
    { draw: drawFactories, from: 270, dur: 90 },
    { draw: drawOutro, from: 360, dur: 90 }
  ]
  const totalFrames = scenes.reduce((s, x) => s + x.dur, 0)

  const framesDir = path.join(__dirname, 'frames')
  fs.rmSync(framesDir, { recursive: true, force: true })
  fs.mkdirSync(framesDir, { recursive: true })

  const canvas = createCanvas(W, H)
  const ctx = canvas.getContext('2d')

  console.log(`Rendering ${totalFrames} frames @ ${FPS}fps (${W}x${H}) → pompei.mp4 [Blueprint OS]`)
  for (let f = 0; f < totalFrames; f++) {
    const scene = scenes.find((s) => f >= s.from && f < s.from + s.dur)
    scene.draw(ctx, f - scene.from, scene.dur - 1)
    const buf = canvas.toBuffer('image/png')
    fs.writeFileSync(path.join(framesDir, `frame-${String(f).padStart(5, '0')}.png`), buf)
    if ((f + 1) % 60 === 0) console.log(`  frame ${f + 1}/${totalFrames}`)
  }
  console.log('  frames written, encoding with ffmpeg...')

  const outDir = path.join(__dirname, 'out')
  fs.mkdirSync(outDir, { recursive: true })
  const outPath = path.join(outDir, 'pompei.mp4')

  const res = spawnSync(ffmpegPath, [
    '-y',
    '-framerate', String(FPS),
    '-i', path.join(framesDir, 'frame-%05d.png'),
    '-c:v', 'libx264',
    '-preset', 'medium',
    '-crf', '20',
    '-pix_fmt', 'yuv420p',
    '-movflags', '+faststart',
    outPath
  ], { stdio: 'inherit' })

  if (res.status !== 0) throw new Error('ffmpeg failed with code ' + res.status)

  const stat = fs.statSync(outPath)
  console.log(`✓ Done: ${outPath} (${(stat.size / 1024 / 1024).toFixed(2)} MB)`)
  fs.rmSync(framesDir, { recursive: true, force: true })
}

main().catch((e) => {
  console.error(e)
  process.exit(1)
})
