/**
 * Pompei Explainer — animation renderer
 *
 * Reproduces the Remotion composition defined in src/Scenes.tsx + src/index.tsx
 * (Intro → Central Brain → Workforce → Factories → Outro) by drawing each frame
 * with @napi-rs/canvas, writing it as a PNG, and assembling the sequence into an
 * H.264 MP4 with ffmpeg.
 *
 * The Remotion source is the animation's source of truth; this script renders it to
 * a real video in environments where Remotion's headless-Chrome renderer is unavailable.
 */
const { createCanvas } = require('@napi-rs/canvas')
const { spawn, spawnSync } = require('child_process')
const fs = require('fs')
const path = require('path')

const W = 1280
const H = 720
const FPS = 30

// ---- palette (matches Scenes.tsx) ----
const C = {
  bg: '#070a12',
  surface: '#11182e',
  text: '#eaf0ff',
  muted: '#9aa6c7',
  faint: '#6b7596',
  accent: '#34e3d0',
  accent2: '#8a7bff',
  accent3: '#ff7ad9'
}
const GRAD = `linear-gradient(120deg, ${C.accent} 0%, ${C.accent2} 55%, ${C.accent3} 100%)`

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

function roundRect(ctx, x, y, w, h, r) {
  r = Math.min(r, w / 2, h / 2)
  ctx.beginPath()
  ctx.moveTo(x + r, y)
  ctx.arcTo(x + w, y, x + w, y + h, r)
  ctx.arcTo(x + w, y + h, x, y + h, r)
  ctx.arcTo(x, y + h, x, y, r)
  ctx.arcTo(x, y, x + w, y, r)
  ctx.closePath()
}
function gradientText(ctx, text, x, y, size) {
  const w = ctx.measureText(text).width
  const g = ctx.createLinearGradient(x, y, x + w, y)
  g.addColorStop(0, C.accent)
  g.addColorStop(0.5, C.accent2)
  g.addColorStop(1, C.accent3)
  ctx.fillStyle = g
  ctx.font = `800 ${size}px Arial, sans-serif`
  ctx.fillText(text, x, y)
}

// ---- scenes ----
function drawIntro(ctx, frame) {
  const bg = ctx.createRadialGradient(W / 2, H * 0.42, 0, W / 2, H * 0.42, 600)
  bg.addColorStop(0, '#0c1426')
  bg.addColorStop(1, C.bg)
  ctx.fillStyle = bg
  ctx.fillRect(0, 0, W, H)

  const coreScale = clamp(spring(Math.max(0, frame - 6), FPS, { damping: 12 }), 0, 1.2)
  const titleOpacity = interpolate(frame, [18, 42], [0, 1])

  for (let i = 0; i < 3; i++) {
    const start = 20 + i * 14
    const opacity = interpolate(frame, [start, start + 45], [0.45, 0])
    const scale = 1 + Math.max(0, frame - start) * 0.012
    const d = 240 * scale
    ctx.strokeStyle = C.accent
    ctx.globalAlpha = opacity
    ctx.lineWidth = 1.5
    ctx.beginPath()
    ctx.arc(W / 2, H / 2 - 20, d / 2, 0, Math.PI * 2)
    ctx.stroke()
  }
  ctx.globalAlpha = 1

  const cs = 150 * coreScale
  ctx.save()
  ctx.shadowColor = C.accent
  ctx.shadowBlur = 60
  ctx.fillStyle = GRAD
  roundRect(ctx, W / 2 - cs / 2, H / 2 - 20 - cs / 2, cs, cs, 38)
  ctx.fill()
  ctx.restore()
  ctx.fillStyle = '#04121a'
  ctx.font = `800 ${cs * 0.62}px Arial, sans-serif`
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillText('P', W / 2, H / 2 - 14)
  ctx.textAlign = 'left'
  ctx.textBaseline = 'alphabetic'

  ctx.globalAlpha = titleOpacity
  ctx.textAlign = 'center'
  ctx.fillStyle = C.accent
  ctx.font = '22px monospace'
  ctx.fillText('THE AI WORKFORCE OPERATING SYSTEM', W / 2, H / 2 + 60)
  gradientText(ctx, 'POMPEI', W / 2, H / 2 + 110, 68)
  ctx.fillStyle = C.muted
  ctx.font = '18px Arial, sans-serif'
  ctx.fillText('One brain · A growing workforce · An extensible ecosystem', W / 2, H / 2 + 144)
  ctx.globalAlpha = 1
  ctx.textAlign = 'left'
}

function drawCentralBrain(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  const enter = clamp(spring(frame, FPS, { damping: 14 }), 0, 1)

  ctx.textAlign = 'center'
  ctx.fillStyle = C.accent
  ctx.font = '14px monospace'
  ctx.fillText('01 — THE CENTRAL BRAIN', W / 2, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px Arial, sans-serif'
  ctx.fillText('A ', W / 2 - 170, 160)
  gradientText(ctx, 'single brain', W / 2 - 50, 160, 38)
  ctx.fillStyle = C.text
  ctx.fillText(' understands every request', W / 2 + 140, 160)

  const d = 170 * enter
  ctx.save()
  ctx.shadowColor = C.accent2
  ctx.shadowBlur = 50
  ctx.strokeStyle = C.accent2
  ctx.lineWidth = 2
  const cg = ctx.createRadialGradient(W / 2, 400, 0, W / 2, 400, d / 2)
  cg.addColorStop(0, C.accent2 + '33')
  cg.addColorStop(1, C.bg)
  ctx.fillStyle = cg
  ctx.beginPath()
  ctx.arc(W / 2, 400, d / 2, 0, Math.PI * 2)
  ctx.fill()
  ctx.stroke()
  ctx.restore()
  ctx.font = `800 ${d * 0.45}px Arial, sans-serif`
  ctx.fillStyle = C.text
  ctx.fillText('🧠', W / 2, 400)

  const tags = ['Understands', 'Plans', 'Decides', 'Orchestrates', 'Verifies']
  ctx.font = '600 18px Arial, sans-serif'
  const gaps = 16
  const pad = 36
  const widths = tags.map((t) => ctx.measureText(t).width + pad * 2)
  const totalW = widths.reduce((s, w) => s + w, 0) + gaps * (tags.length - 1)
  let x = W / 2 - totalW / 2
  tags.forEach((t, i) => {
    const w = widths[i]
    roundRect(ctx, x, 540, w, 46, 23)
    ctx.fillStyle = C.accent + '12'
    ctx.fill()
    ctx.strokeStyle = C.accent + '55'
    ctx.lineWidth = 1
    ctx.stroke()
    ctx.fillStyle = C.text
    ctx.fillText(t, x + w / 2, 569)
    x += w + gaps
  })
  ctx.textAlign = 'left'
}

function drawWorkforce(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)

  ctx.fillStyle = C.accent
  ctx.font = '14px monospace'
  ctx.fillText('02 — THE WORKFORCE', 50, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px Arial, sans-serif'
  ctx.fillText('Specialized agents, ', 50, 160)
  gradientText(ctx, 'organized together', 50 + ctx.measureText('Specialized agents, ').width, 160, 38)

  ctx.save()
  ctx.shadowColor = C.accent
  ctx.shadowBlur = 40
  ctx.fillStyle = GRAD
  roundRect(ctx, 50, 250, 120, 120, 26)
  ctx.fill()
  ctx.restore()
  ctx.fillStyle = '#04121a'
  ctx.font = '800 52px Arial, sans-serif'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillText('P', 110, 312)

  const agents = ['Engineer', 'QA', 'Researcher', 'DevOps', 'Analyst', 'Communicator', 'Security', 'Operator']
  const startDelay = 30
  const colX = 220
  const colW = (W - colX - 50) / 2
  agents.forEach((a, i) => {
    const col = i % 2
    const row = Math.floor(i / 2)
    const enter = clamp(spring(Math.max(0, frame - startDelay - i * 8), FPS, { damping: 16 }), 0, 1)
    const x = colX + col * colW + 12
    const y = 250 + row * 85
    ctx.globalAlpha = enter
    ctx.translate(0, (1 - enter) * 36)
    roundRect(ctx, x, y, colW - 24, 70, 14)
    ctx.fillStyle = C.surface
    ctx.fill()
    ctx.strokeStyle = C.accent + '44'
    ctx.lineWidth = 1
    ctx.stroke()
    ctx.fillStyle = C.text
    ctx.font = '700 20px Arial, sans-serif'
    ctx.textAlign = 'left'
    ctx.textBaseline = 'alphabetic'
    ctx.fillText(a, x + 18, y + 32)
    ctx.fillStyle = C.muted
    ctx.font = '14px Arial, sans-serif'
    ctx.fillText('delegates & executes', x + 18, y + 54)
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.globalAlpha = 1
  })
  ctx.textAlign = 'left'
}

function drawFactories(ctx, frame) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)

  ctx.fillStyle = C.accent
  ctx.font = '14px monospace'
  ctx.fillText('03 — EXTENSIBLE', 50, 110)
  ctx.fillStyle = C.text
  ctx.font = '700 38px Arial, sans-serif'
  ctx.fillText('When a capability is missing, ', 50, 160)
  gradientText(ctx, 'Pompei builds it', 50 + ctx.measureText('When a capability is missing, ').width, 160, 38)

  const blocks = [
    { icon: '🛠️', title: 'Tool Factory', desc: 'builds and registers tools' },
    { icon: '👥', title: 'Agent Factory', desc: 'builds new agents' },
    { icon: '🧵', title: 'Skill Layer', desc: 'reusable playbooks' },
    { icon: '🧠', title: 'Memory', desc: 'remembers reviews' }
  ]
  const colW = (W - 100 - 16) / 2
  blocks.forEach((b, i) => {
    const col = i % 2
    const row = Math.floor(i / 2)
    const enter = clamp(spring(Math.max(0, frame - i * 12), FPS, { damping: 15 }), 0, 1)
    const x = 50 + col * (colW + 16)
    const y = 240 + row * 150
    ctx.globalAlpha = enter
    ctx.translate(0, (1 - enter) * 36)
    roundRect(ctx, x, y, colW, 130, 16)
    ctx.fillStyle = C.surface
    ctx.fill()
    ctx.strokeStyle = C.accent + '44'
    ctx.lineWidth = 1
    ctx.stroke()
    roundRect(ctx, x + 24, y + 24, 60, 60, 16)
    ctx.fillStyle = C.accent + '1f'
    ctx.fill()
    ctx.font = '28px Arial, sans-serif'
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'
    ctx.fillText(b.icon, x + 54, y + 55)
    ctx.textAlign = 'left'
    ctx.textBaseline = 'alphabetic'
    ctx.fillStyle = C.text
    ctx.font = '700 22px Arial, sans-serif'
    ctx.fillText(b.title, x + 100, y + 58)
    ctx.fillStyle = C.muted
    ctx.font = '15px Arial, sans-serif'
    ctx.fillText(b.desc, x + 100, y + 88)
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.globalAlpha = 1
  })
  ctx.textAlign = 'left'
}

function drawOutro(ctx, frame, total) {
  ctx.fillStyle = C.bg
  ctx.fillRect(0, 0, W, H)
  const opacity = interpolate(frame, [total - 35, total - 12], [0, 1])
  const fadeOut = interpolate(frame, [total - 20, total], [1, 0])
  ctx.globalAlpha = opacity * fadeOut
  ctx.textAlign = 'center'
  ctx.fillStyle = C.accent
  ctx.font = '22px monospace'
  ctx.fillText('BUILD AN AI WORKFORCE', W / 2, 350)
  gradientText(ctx, 'Around your business', W / 2, 410, 64)
  ctx.fillStyle = C.muted
  ctx.font = '22px Arial, sans-serif'
  ctx.fillText('Pompei — the AI Workforce Operating System', W / 2, 470)
  ctx.fillStyle = C.faint
  ctx.font = '18px monospace'
  ctx.fillText('Founded by Nour Yahyaoui · Tunisia', W / 2, 512)
  ctx.globalAlpha = 1
  ctx.textAlign = 'left'
}

// ---- main ----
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

  console.log(`Rendering ${totalFrames} frames @ ${FPS}fps (${W}x${H}) → pompei.mp4`)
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
  // clean up frames to keep the workspace lean
  fs.rmSync(framesDir, { recursive: true, force: true })
}

main().catch((e) => {
  console.error(e)
  process.exit(1)
})
