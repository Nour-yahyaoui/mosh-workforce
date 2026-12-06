/**
 * Pompei Explainer — long animation renderer (Blueprint OS)
 *
 * Longer, more detailed, and animated with the effects from the user's
 * video-editor skill (the-video-maker):
 *   - WordStream captions: words reveal one-by-one, current word highlighted,
 *     completed words white, smooth entry.
 *   - Crossfade transitions between scenes — NO black screen (user feedback).
 *   - Slow zoom in/out on diagram content (peak ~1.05x), zoom SFX noted in skill.
 *   - Staggered intro elements.
 *
 * Drawn with @napi-rs/canvas, frames written as PNG, assembled to H.264 MP4.
 */
const { createCanvas } = require('@napi-rs/canvas')
const { spawn, spawnSync } = require('child_process')
const fs = require('fs')
const path = require('path')

const W = 1280
const H = 720
const FPS = 30
const TRANSITION = 10 // frames of crossfade at each scene boundary (~0.33s)

// ---- Blueprint OS palette ----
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
  grid: 'rgba(34, 211, 238, 0.08)',
  border: 'rgba(34, 211, 238, 0.45)'
}
const MONO = '"IBM Plex Mono", monospace'

const clamp = (v, a, b) => Math.max(a, Math.min(b, v))
const lerp = (a, b, t) => a + (b - a) * t
function spring(frame, fps, cfg = { damping: 14 }) {
  const omega = Math.sqrt(cfg.damping)
  const t = frame / fps
  return 1 - Math.exp(-omega * t) * Math.cos(omega * t * 1.2)
}
function easeOut(t) { return 1 - Math.pow(1 - t, 3) }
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
// slow zoom curve: rises to 1.05 then eases back to 1.0
function zoomCurve(frame, total) {
  const t = frame / total
  if (t < 0.5) return lerp(1.0, 1.05, easeOut(t * 2))
  return lerp(1.05, 1.0, easeOut((t - 0.5) * 2))
}

// ---- drawing helpers ----
function drawGrid(ctx) {
  ctx.strokeStyle = C.grid
  ctx.lineWidth = 1
  const step = 40
  for (let x = 0; x <= W; x += step) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, H); ctx.stroke() }
  for (let y = 0; y <= H; y += step) { ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(W, y); ctx.stroke() }
}
function rect(ctx, x, y, w, h) { ctx.beginPath(); ctx.rect(x, y, w, h) }
function fillRectS(ctx, x, y, w, h, fill, stroke, lw = 1) {
  ctx.fillStyle = fill
  rect(ctx, x, y, w, h)
  ctx.fill()
  if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = lw; rect(ctx, x, y, w, h); ctx.stroke() }
}
function wire(ctx, x1, y1, x2, y2, dash = [6, 5], alpha = 0.5) {
  ctx.strokeStyle = C.accent
  ctx.globalAlpha = alpha
  ctx.lineWidth = 1.5
  ctx.setLineDash(dash)
  ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke()
  ctx.setLineDash([])
  ctx.globalAlpha = 1
}
function schematicLabel(ctx, text, x, y, align = 'left') {
  ctx.fillStyle = C.accent
  ctx.font = `700 13px ${MONO}`
  ctx.textAlign = align
  ctx.fillText(text, x, y)
  if (align === 'left') {
    ctx.strokeStyle = C.accent
    ctx.lineWidth = 1
    ctx.beginPath(); ctx.moveTo(x, y + 4); ctx.lineTo(x + ctx.measureText(text).width + 8, y + 4); ctx.stroke()
  }
}
function cornerTicks(ctx, x, y, w, h, t = 12) {
  ctx.strokeStyle = C.accent
  ctx.lineWidth = 1.5
  ctx.beginPath()
  ctx.moveTo(x, y + t); ctx.lineTo(x, y); ctx.lineTo(x + t, y)
  ctx.moveTo(x + w - t, y); ctx.lineTo(x + w, y); ctx.lineTo(x + w, y + t)
  ctx.moveTo(x, y + h - t); ctx.lineTo(x, y + h); ctx.lineTo(x + t, y + h)
  ctx.moveTo(x + w - t, y + h); ctx.lineTo(x + w, y + h); ctx.lineTo(x + w, y + h - t)
  ctx.stroke()
}
function nodeBox(ctx, x, y, w, h, label, sub) {
  fillRectS(ctx, x, y, w, h, C.bg2, C.accent, 1.5)
  ctx.fillStyle = C.text
  ctx.font = `700 20px ${MONO}`
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle'
  ctx.fillText(label, x + w / 2, y + (sub ? h / 2 - 9 : h / 2))
  if (sub) {
    ctx.fillStyle = C.faint
    ctx.font = `10px ${MONO}`
    ctx.fillText(sub, x + w / 2, y + h / 2 + 11)
  }
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
}

// ---- WordStream caption (skill effect) ----
// Reveals words one-by-one; current word highlighted + grows in; completed words white.
function drawCaption(ctx, text, frame, sceneDur) {
  const words = text.split(' ')
  const per = sceneDur / words.length
  const current = Math.min(words.length - 1, Math.floor(frame / per))
  // wrap into <=2 lines of ~14 chars
  const lines = []
  let line = ''
  for (const w of words) {
    if ((line + ' ' + w).length > 14 && line) { lines.push(line); line = w }
    else line = (line ? line + ' ' : '') + w
  }
  if (line) lines.push(line)
  const maxLine = Math.min(2, lines.length)
  const lineH = 40
  const startY = H - 50 - (maxLine - 1) * lineH
  // background bar
  ctx.fillStyle = 'rgba(8, 19, 34, 0.82)'
  ctx.strokeStyle = C.border
  ctx.lineWidth = 1
  rect(ctx, 60, startY - 22, W - 120, (maxLine * lineH) + 24)
  ctx.fill(); ctx.stroke()
  cornerTicks(ctx, 60, startY - 22, W - 120, maxLine * lineH + 24, 8)

  // draw words across the wrapped lines, tracking global index
  let gi = 0
  let y = startY + 14
  ctx.textAlign = 'center'
  for (let li = 0; li < maxLine; li++) {
    const toks = lines[li].split(' ')
    let xStart = W / 2 - (toks.reduce((s, t) => s + ctx.measureText(t + ' ').width, 0)) / 2
    for (const t of toks) {
      const w = ctx.measureText(t + ' ').width
      if (gi === current) {
        // current word: accent, grows in
        const grow = clamp(spring(Math.max(0, frame - (current * per)), FPS, { damping: 18 }), 0, 1)
        ctx.fillStyle = C.accent
        ctx.font = `700 ${24 + 4 * grow}px ${MONO}`
        ctx.fillText(t, xStart + w / 2 - ctx.measureText(' ').width / 2, y)
      } else if (gi < current) {
        ctx.fillStyle = 'rgba(226, 246, 255, 0.85)'
        ctx.font = `600 24px ${MONO}`
        ctx.fillText(t, xStart + w / 2 - ctx.measureText(' ').width / 2, y)
      }
      xStart += w
      gi++
    }
    y += lineH
  }
  ctx.textAlign = 'left'
}

// ---- SCENES (each returns nothing; draws to ctx) ----
// Each scene: { draw(ctx, f, total), caption }
const SCENES = [
  // 0 — Intro
  {
    caption: 'Pompei. An AI Workforce Operating System. One brain. A growing workforce. One system.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      const core = clamp(spring(Math.max(0, f - 6), FPS, { damping: 12 }), 0, 1.2)
      const title = interpolate(f, [18, 42], [0, 1])
      for (let i = 0; i < 3; i++) {
        const s = 20 + i * 14
        const o = interpolate(f, [s, s + 45], [0.5, 0])
        const sc = 1 + Math.max(0, f - s) * 0.012
        ctx.strokeStyle = C.accent; ctx.globalAlpha = o; ctx.lineWidth = 1.5
        ctx.strokeRect(W / 2 - 100 * sc, H / 2 - 30 - 100 * sc, 200 * sc, 200 * sc)
      }
      ctx.globalAlpha = 1
      const cs = 130 * core
      fillRectS(ctx, W / 2 - cs / 2, H / 2 - 30 - cs / 2, cs, cs, C.bg2, C.accent, 2)
      ctx.setLineDash([6, 5]); ctx.strokeRect(W / 2 - cs / 2 + 10, H / 2 - 30 - cs / 2 + 10, cs - 20, cs - 20); ctx.setLineDash([])
      ctx.fillStyle = C.accent; ctx.font = `700 ${cs * 0.6}px ${MONO}`
      ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('P', W / 2, H / 2 - 20); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      ctx.globalAlpha = title
      ctx.textAlign = 'center'
      ctx.fillStyle = C.accent; ctx.font = `16px ${MONO}`; ctx.fillText('THE AI WORKFORCE OPERATING SYSTEM', W / 2, H / 2 + 60)
      ctx.fillStyle = C.text; ctx.font = `700 68px ${MONO}`; ctx.fillText('POMPEI', W / 2, H / 2 + 120)
      ctx.fillStyle = C.muted; ctx.font = `16px ${MONO}`; ctx.fillText('ONE BRAIN · A WORKFORCE · ONE SYSTEM', W / 2, H / 2 + 154)
      ctx.globalAlpha = 1; ctx.textAlign = 'left'
    }
  },
  // 1 — Problem
  {
    caption: 'Businesses run on dozens of disconnected tools. People drown in repetitive work.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '01 — THE PROBLEM', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('DISCONNECTED SYSTEMS', 60, 162)
      ctx.fillStyle = C.muted; ctx.font = `16px ${MONO}`
      ctx.fillText('everything runs in its own silo', 60, 192)
      // scattered scattered nodes with messy wires
      const pts = [[140, 300], [360, 260], [580, 320], [820, 280], [250, 470], [680, 490], [960, 460], [480, 560]]
      const enter = clamp(spring(Math.max(0, f - 10), FPS, { damping: 14 }), 0, 1)
      pts.forEach((p, i) => {
        const e = clamp(spring(Math.max(0, f - 10 - i * 6), FPS, { damping: 14 }), 0, 1)
        ctx.globalAlpha = e
        fillRectS(ctx, p[0] - 46, p[1] - 26, 92, 52, C.surface, C.border, 1)
        ctx.fillStyle = C.muted; ctx.font = `12px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'
        ctx.fillText(['MAIL', 'CRM', 'DB', 'WEB', 'TOOL', 'APP', 'SHEET', 'CHAT'][i], p[0], p[1]); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      })
      // messy crisscross wires
      ctx.globalAlpha = enter * 0.4
      ctx.strokeStyle = C.faint; ctx.lineWidth = 1; ctx.setLineDash([3, 5])
      for (let i = 0; i < pts.length; i++) for (let j = i + 1; j < pts.length; j++) {
        if ((i + j) % 3 === 0) { ctx.beginPath(); ctx.moveTo(pts[i][0], pts[i][1]); ctx.lineTo(pts[j][0], pts[j][1]); ctx.stroke() }
      }
      ctx.setLineDash([]); ctx.globalAlpha = 1
      // caption area is clear
    }
  },
  // 2 — The Answer
  {
    caption: 'Pompei brings everything together. A central brain. A workforce of agents.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '02 — THE ANSWER', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('ONE ECOSYSTEM, ONE SYSTEM', 60, 162)
      const hubX = 220, hubY = 360
      const e = clamp(spring(Math.max(0, f - 6), FPS, { damping: 14 }), 0, 1)
      fillRectS(ctx, hubX - 70, hubY - 70, 140, 140, C.bg2, C.accent, 2)
      ctx.fillStyle = C.accent; ctx.font = `700 56px ${MONO}`
      ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('P', hubX, hubY); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      const parts = [
        [640, 200, 'BRAIN'], [980, 200, 'WORKFORCE'], [640, 420, 'TOOLS'], [980, 420, 'SKILLS'], [640, 580, 'MEMORY'], [980, 580, 'CLOUD']
      ]
      parts.forEach((p, i) => {
        const pe = clamp(spring(Math.max(0, f - 20 - i * 8), FPS, { damping: 14 }), 0, 1)
        wire(ctx, hubX + 70, hubY, p[0], p[1], [6, 5], 0.45)
        ctx.globalAlpha = pe
        fillRectS(ctx, p[0] - 70, p[1] - 30, 140, 60, C.surface, C.border, 1)
        ctx.fillStyle = C.text; ctx.font = `700 18px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText(p[2], p[0], p[1]); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
        ctx.globalAlpha = 1
      })
    }
  },
  // 3 — Central Brain
  {
    caption: 'The central brain plans, decides, delegates, verifies, and delivers the outcome.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '03 — THE CENTRAL BRAIN', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('THE ORCHESTRATOR', 60, 162)
      const z = zoomCurve(f, total)
      ctx.save()
      ctx.translate(W / 2, 300); ctx.scale(z, z); ctx.translate(-W / 2, -300)
      const d = 150
      fillRectS(ctx, W / 2 - d / 2, 300 - d / 2, d, d, C.bg2, C.accent, 2)
      ctx.setLineDash([6, 5]); ctx.strokeRect(W / 2 - d / 2 + 12, 300 - d / 2 + 12, d - 24, d - 24); ctx.setLineDash([])
      ctx.fillStyle = C.accent; ctx.font = `700 60px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('🧠', W / 2, 300); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      const caps = ['PLAN', 'DECIDE', 'DELEGATE', 'VERIFY', 'DELIVER']
      const tw = 150, gap = 20, totalW = caps.length * tw + (caps.length - 1) * gap
      let sx = W / 2 - totalW / 2
      caps.forEach((c, i) => {
        const ce = clamp(spring(Math.max(0, f - 20 - i * 10), FPS, { damping: 14 }), 0, 1)
        const cx = sx + tw / 2, cy = 500
        wire(ctx, W / 2, 375, cx, cy - 30, [6, 5], 0.5)
        ctx.globalAlpha = ce
        nodeBox(ctx, cx - tw / 2, cy - 30, tw, 60, c)
        ctx.globalAlpha = 1
        sx += tw + gap
      })
      ctx.restore()
    }
  },
  // 4 — Workforce
  {
    caption: 'Engineers, QA, researchers, DevOps, analysts, operators. New agents when needed.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '04 — THE WORKFORCE', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('SPECIALIZED AGENTS, ORGANIZED', 60, 162)
      fillRectS(ctx, 60, 280, 120, 120, C.bg2, C.accent, 2)
      ctx.fillStyle = C.accent; ctx.font = `700 52px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('P', 120, 342); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      const agents = ['ENG', 'QA', 'RES', 'OPS', 'ANA', 'COM', 'MED', 'DOC']
      const colX = 250, colW = (W - colX - 60) / 2
      agents.forEach((a, i) => {
        const col = i % 2, row = Math.floor(i / 2)
        const e = clamp(spring(Math.max(0, f - 20 - i * 7), FPS, { damping: 16 }), 0, 1)
        const x = colX + col * colW + 12, y = 280 + row * 78
        wire(ctx, 180, 340, x + (colW - 24) / 2, y + 26, [6, 5], 0.45)
        ctx.globalAlpha = e
        ctx.translate(0, (1 - e) * 26)
        nodeBox(ctx, x, y, colW - 24, 52, a, 'AGENT')
        ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.globalAlpha = 1
      })
    }
  },
  // 5 — Tools & Factories
  {
    caption: 'Reusable tools, shared through a registry. Factories build, test, and register.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '05 — TOOLS & FACTORIES', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText("BUILD WHAT'S MISSING", 60, 162)
      const blocks = [
        { id: 'T01', title: 'TOOL REGISTRY', desc: 'reusable, shared' },
        { id: 'F01', title: 'TOOL FACTORY', desc: 'build + test' },
        { id: 'F02', title: 'AGENT FACTORY', desc: 'build agents' },
        { id: 'S01', title: 'SKILL LAYER', desc: 'playbooks' }
      ]
      const colW = (W - 120 - 18) / 2
      blocks.forEach((b, i) => {
        const col = i % 2, row = Math.floor(i / 2)
        const e = clamp(spring(Math.max(0, f - 15 - i * 10), FPS, { damping: 15 }), 0, 1)
        const x = 60 + col * (colW + 18), y = 270 + row * 150
        ctx.globalAlpha = e; ctx.translate(0, (1 - e) * 26)
        fillRectS(ctx, x, y, colW, 130, C.surface, C.border, 1)
        schematicLabel(ctx, b.id, x + 20, y + 30)
        ctx.fillStyle = C.text; ctx.font = `700 22px ${MONO}`; ctx.fillText(b.title, x + 20, y + 66)
        ctx.fillStyle = C.muted; ctx.font = `14px ${MONO}`; ctx.fillText(b.desc, x + 20, y + 96)
        cornerTicks(ctx, x, y, colW, 130)
        ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.globalAlpha = 1
      })
    }
  },
  // 6 — Memory & Skills
  {
    caption: 'A memory agent remembers every review. Skills are reusable playbooks.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '06 — MEMORY & SKILLS', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('REMEMBER · REUSE · REPEAT', 60, 162)
      // memory: nodes that accumulate
      const mem = ['GOOD', 'APPROVED', 'RULE', 'NEXT TIME']
      mem.forEach((m, i) => {
        const e = clamp(spring(Math.max(0, f - 15 - i * 12), FPS, { damping: 14 }), 0, 1)
        const x = 120 + i * 180, y = 320
        wire(ctx, i === 0 ? 120 : 120 + (i - 1) * 180 + 140, 350, x + 70, y + 30, [6, 5], 0.5)
        ctx.globalAlpha = e
        nodeBox(ctx, x, y, 140, 60, m)
        ctx.globalAlpha = 1
      })
      schematicLabel(ctx, 'MEMORY AGENT', 120, 470)
      // skills
      const skills = ['PLAYBOOK', 'COMPOSABLE', 'BY INTENT']
      skills.forEach((s, i) => {
        const e = clamp(spring(Math.max(0, f - 40 - i * 10), FPS, { damping: 14 }), 0, 1)
        const x = 640 + i * 180, y = 320
        ctx.globalAlpha = e
        fillRectS(ctx, x, y, 140, 60, C.surface, C.border, 1)
        ctx.fillStyle = C.text; ctx.font = `700 16px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText(s, x + 70, y + 30); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
        ctx.globalAlpha = 1
      })
      schematicLabel(ctx, 'SKILL LAYER', 640, 470)
    }
  },
  // 7 — Cloud Contribution
  {
    caption: 'The cloud server secures the gateway and contributes code back to your repo.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      schematicLabel(ctx, '07 — CLOUD CONTRIBUTION', 60, 110)
      ctx.fillStyle = C.text; ctx.font = `700 36px ${MONO}`
      ctx.fillText('CONTRIBUTE BACK TO THE REPO', 60, 162)
      const cloudX = 320, cloudY = 380
      const e = clamp(spring(Math.max(0, f - 6), FPS, { damping: 14 }), 0, 1)
      ctx.globalAlpha = e
      fillRectS(ctx, cloudX - 80, cloudY - 50, 160, 100, C.surface, C.border, 1)
      ctx.fillStyle = C.text; ctx.font = `700 18px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('CLOUD', cloudX, cloudY); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      schematicLabel(ctx, 'AI GATEWAY + KEYS', cloudX - 70, cloudY + 80)
      const repoX = 880, repoY = 380
      const re = clamp(spring(Math.max(0, f - 25), FPS, { damping: 14 }), 0, 1)
      ctx.globalAlpha = re
      fillRectS(ctx, repoX - 70, repoY - 50, 140, 100, C.bg2, C.accent, 2)
      ctx.fillStyle = C.accent; ctx.font = `700 18px ${MONO}`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText('GITHUB', repoX, repoY); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'
      schematicLabel(ctx, 'OPENS A PR', repoX - 60, repoY + 80)
      // animated PR arrow
      const t = clamp((f - 30) / 50, 0, 1)
      if (t > 0) {
        ctx.globalAlpha = e
        ctx.strokeStyle = C.accent; ctx.lineWidth = 3
        ctx.setLineDash([8, 6]); ctx.lineDashOffset = -f * 0.5
        ctx.beginPath(); ctx.moveTo(cloudX + 80, cloudY); ctx.lineTo(repoX - 70, repoY); ctx.stroke()
        ctx.setLineDash([])
        // arrowhead
        ctx.fillStyle = C.accent
        ctx.beginPath(); ctx.moveTo(repoX - 70, repoY); ctx.lineTo(repoX - 84, repoY - 8); ctx.lineTo(repoX - 84, repoY + 8); ctx.closePath(); ctx.fill()
        ctx.globalAlpha = 1
      }
      ctx.globalAlpha = 1
    }
  },
  // 8 — Outro
  {
    caption: 'One request in. A coordinated workforce out. Pompei.',
    draw(ctx, f, total) {
      ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H); drawGrid(ctx)
      const o = interpolate(f, [10, 30], [0, 1])
      ctx.globalAlpha = o
      ctx.textAlign = 'center'
      ctx.fillStyle = C.accent; ctx.font = `22px ${MONO}`; ctx.fillText('BUILD AN AI WORKFORCE', W / 2, 340)
      ctx.fillStyle = C.text; ctx.font = `700 56px ${MONO}`; ctx.fillText('AROUND YOUR BUSINESS', W / 2, 408)
      ctx.fillStyle = C.muted; ctx.font = `18px ${MONO}`; ctx.fillText('POMPEI — THE AI WORKFORCE OPERATING SYSTEM', W / 2, 470)
      ctx.fillStyle = C.faint; ctx.font = `15px ${MONO}`
      ctx.fillText('OPEN SOURCE · CONTRIBUTE ON GITHUB', W / 2, 508)
      ctx.globalAlpha = 1; ctx.textAlign = 'left'
    }
  }
]

// ---- main ----
function getFfmpeg() {
  try { return require('imageio-ffmpeg').getFFmpegExe() }
  catch (e) {
    const r = spawnSync('python3', ['-c', 'import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())'])
    return r.stdout.toString().trim()
  }
}

async function main() {
  const ffmpegPath = getFfmpeg()
  // scene durations in seconds (longer, more detailed)
  const durs = [12, 14, 14, 16, 20, 16, 12, 10, 6]
  const sceneFrames = durs.map((d) => d * FPS)
  const totalFrames = sceneFrames.reduce((s, x) => s + x, 0)

  const framesDir = path.join(__dirname, 'frames')
  fs.rmSync(framesDir, { recursive: true, force: true })
  fs.mkdirSync(framesDir, { recursive: true })

  const canvas = createCanvas(W, H)
  const ctx = canvas.getContext('2d')
  const prevCanvas = createCanvas(W, H) // holds previous scene's last frame for crossfade

  console.log(`Rendering ${totalFrames} frames @ ${FPS}fps (${W}x${H}) → pompei.mp4 [long · Blueprint OS]`)

  let globalFrame = 0
  let sceneStart = 0
  let sceneIdx = 0
  let havePrev = false

  for (let f = 0; f < totalFrames; f++) {
    // advance scene
    while (sceneStart + sceneFrames[sceneIdx] <= f && sceneIdx < SCENES.length - 1) {
      sceneStart += sceneFrames[sceneIdx]
      sceneIdx++
    }
    const local = f - sceneStart
    const scene = SCENES[sceneIdx]

    // draw current scene
    ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H)
    scene.draw(ctx, local, sceneFrames[sceneIdx])
    drawCaption(ctx, scene.caption, local, sceneFrames[sceneIdx])

    // crossfade transition (no black)
    if (havePrev && local < TRANSITION) {
      const t = local / TRANSITION
      // result canvas = blend(prev at 1-t, current at t)
      const blend = createCanvas(W, H)
      const bc = blend.getContext('2d')
      bc.globalAlpha = 1 - t
      bc.drawImage(prevCanvas, 0, 0)
      bc.globalAlpha = t
      bc.drawImage(canvas, 0, 0)
      const buf = blend.toBuffer('image/png')
      fs.writeFileSync(path.join(framesDir, `frame-${String(f).padStart(5, '0')}.png`), buf)
    } else {
      const buf = canvas.toBuffer('image/png')
      fs.writeFileSync(path.join(framesDir, `frame-${String(f).padStart(5, '0')}.png`), buf)
      // remember last frame of this scene for the next transition
      if (local === sceneFrames[sceneIdx] - 1 && sceneIdx < SCENES.length - 1) {
        prevCanvas.getContext('2d').clearRect(0, 0, W, H)
        prevCanvas.getContext('2d').drawImage(canvas, 0, 0)
        havePrev = true
      }
    }

    if ((f + 1) % 300 === 0) console.log(`  frame ${f + 1}/${totalFrames}`)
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
  console.log(`✓ Done: ${outPath} (${(stat.size / 1024 / 1024).toFixed(2)} MB) — ${durs.reduce((a, b) => a + b, 0)}s`)
  fs.rmSync(framesDir, { recursive: true, force: true })
}

main().catch((e) => { console.error(e); process.exit(1) })
