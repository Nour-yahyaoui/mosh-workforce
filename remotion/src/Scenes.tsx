import React from 'react'
import {
  AbsoluteFill,
  Sequence,
  useCurrentFrame,
  useVideoConfig,
  interpolate,
  spring
} from 'remotion'

// Shared palette matching the landing page
export const C = {
  bg: '#070a12',
  bg2: '#0b1020',
  surface: '#11182e',
  text: '#eaf0ff',
  muted: '#9aa6c7',
  faint: '#6b7596',
  accent: '#34e3d0',
  accent2: '#8a7bff',
  accent3: '#ff7ad9'
}

const GradientText: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <span
    style={{
      background: `linear-gradient(120deg, ${C.accent} 0%, ${C.accent2} 55%, ${C.accent3} 100%)`,
      WebkitBackgroundClip: 'text',
      backgroundClip: 'text',
      WebkitTextFillColor: 'transparent'
    }}
  >
    {children}
  </span>
)

// ---------------------------------------------------------------------------
// Scene 1 — Intro: the central brain comes alive
// ---------------------------------------------------------------------------
export const Intro: React.FC = () => {
  const frame = useCurrentFrame()
  const coreScale = spring({
    frame: Math.max(0, frame - 6),
    fps: 30,
    config: { damping: 12 }
  })
  const titleOpacity = interpolate(frame, [18, 42], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp'
  })

  return (
    <AbsoluteFill
      style={{
        background: `radial-gradient(circle at 50% 42%, #0c1426 0%, ${C.bg} 70%)`,
        justifyContent: 'center',
        alignItems: 'center'
      }}
    >
      {/* pulse rings */}
      {[0, 1, 2].map((i) => {
        const start = 20 + i * 14
        const opacity = interpolate(frame, [start, start + 45], [0.45, 0], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp'
        })
        const scale = 1 + Math.max(0, frame - start) * 0.012
        return (
          <div
            key={i}
            style={{
              position: 'absolute',
              width: 280 * scale,
              height: 280 * scale,
              borderRadius: '50%',
              border: `1px solid ${C.accent}`,
              opacity,
              transform: 'none'
            }}
          />
        )
      })}
      {/* core */}
      <div
        style={{
          position: 'relative',
          width: 180 * coreScale,
          height: 180 * coreScale,
          borderRadius: 44,
          background: `linear-gradient(120deg, ${C.accent} 0%, ${C.accent2} 55%, ${C.accent3} 100%)`,
          display: 'flex',
          justifyContent: 'center',
          alignItems: 'center',
          fontSize: 110,
          fontWeight: 800,
          color: '#04121a',
          boxShadow: `0 0 70px -6px ${C.accent}`
        }}
      >
        P
      </div>

      <div style={{ position: 'relative', marginTop: 48, opacity: titleOpacity, textAlign: 'center' }}>
        <div style={{ fontSize: 26, letterSpacing: 7, color: C.accent, fontFamily: 'monospace' }}>
          THE AI WORKFORCE OPERATING SYSTEM
        </div>
        <div style={{ fontSize: 78, fontWeight: 800, marginTop: 14, letterSpacing: -2 }}>
          <GradientText>POMPEI</GradientText>
        </div>
        <div style={{ fontSize: 22, color: C.muted, marginTop: 8 }}>
          One brain · A growing workforce · An extensible ecosystem
        </div>
      </div>
    </AbsoluteFill>
  )
}

// ---------------------------------------------------------------------------
// Scene 2 — The central brain
// ---------------------------------------------------------------------------
export const CentralBrain: React.FC = () => {
  const frame = useCurrentFrame()
  const enter = spring({ frame, fps: 30, config: { damping: 14 } })
  return (
    <AbsoluteFill style={{ background: C.bg, flexDirection: 'column', alignItems: 'center' }}>
      <div
        style={{
          marginTop: 90,
          fontSize: 16,
          letterSpacing: 5,
          color: C.accent,
          fontFamily: 'monospace'
        }}
      >
        01 — THE CENTRAL BRAIN
      </div>
      <div
        style={{
          marginTop: 18,
          fontSize: 44,
          fontWeight: 700,
          maxWidth: 900,
          textAlign: 'center',
          lineHeight: 1.25
        }}
      >
        A <GradientText>single brain</GradientText> understands every request
      </div>

      <div style={{ marginTop: 60, display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
        <div
          style={{
            width: 200 * enter,
            height: 200 * enter,
            borderRadius: '50%',
            border: `2px solid ${C.accent2}`,
            display: 'flex',
            justifyContent: 'center',
            alignItems: 'center',
            fontSize: 90,
            background: `radial-gradient(circle, ${C.accent2}33 0%, ${C.bg} 70%)`,
            boxShadow: `0 0 60px -10px ${C.accent2}`
          }}
        >
          🧠
        </div>
      </div>

      <div style={{ marginTop: 40, display: 'flex', gap: 18, flexWrap: 'wrap', justifyContent: 'center' }}>
        {['Understands', 'Plans', 'Decides', 'Orchestrates', 'Verifies'].map((b) => (
          <div
            key={b}
            style={{
              padding: '12px 22px',
              borderRadius: 999,
              border: `1px solid ${C.accent}55`,
              background: `${C.accent}12`,
              color: C.text,
              fontSize: 20,
              fontWeight: 600
            }}
          >
            {b}
          </div>
        ))}
      </div>
    </AbsoluteFill>
  )
}

// ---------------------------------------------------------------------------
// Scene 3 — Request enters, workforce coordinates
// ---------------------------------------------------------------------------
export const Workforce: React.FC = () => {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()
  const agents = ['Engineer', 'QA', 'Researcher', 'DevOps', 'Analyst', 'Communicator', 'Security', 'Operator']
  const startDelay = 30

  return (
    <AbsoluteFill style={{ background: C.bg, flexDirection: 'column' }}>
      <div style={{ marginTop: 60, padding: '0 60px' }}>
        <div style={{ fontSize: 16, letterSpacing: 5, color: C.accent, fontFamily: 'monospace' }}>
          02 — THE WORKFORCE
        </div>
        <div style={{ fontSize: 44, fontWeight: 700, marginTop: 14, maxWidth: 900 }}>
          Specialized agents, <GradientText>organized together</GradientText>
        </div>
      </div>

      <AbsoluteFill
        style={{
          flexDirection: 'row',
          alignItems: 'center',
          padding: '0 60px',
          marginTop: 30
        }}
      >
        <div
          style={{
            width: 140,
            height: 140,
            borderRadius: 30,
            background: `linear-gradient(120deg, ${C.accent} 0%, ${C.accent2} 55%, ${C.accent3} 100%)`,
            display: 'flex',
            justifyContent: 'center',
            alignItems: 'center',
            fontSize: 60,
            fontWeight: 800,
            color: '#04121a',
            boxShadow: `0 0 50px -6px ${C.accent}`,
            flexShrink: 0
          }}
        >
          P
        </div>

        <div style={{ marginLeft: 70, display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16 }}>
          {agents.map((a, i) => {
            const enter = spring({
              frame: Math.max(0, frame - startDelay - i * 8),
              fps,
              config: { damping: 16 }
            })
            return (
              <div
                key={a}
                style={{
                  transform: `translateY(${(1 - enter) * 40}px)`,
                  opacity: enter,
                  padding: '20px 26px',
                  borderRadius: 16,
                  background: C.surface,
                  border: `1px solid ${C.accent}44`,
                  minWidth: 210
                }}
              >
                <div style={{ fontSize: 22, fontWeight: 700, color: C.text }}>{a}</div>
                <div style={{ fontSize: 15, color: C.muted, marginTop: 4 }}>delegates &amp; executes</div>
              </div>
            )
          })}
        </div>
      </AbsoluteFill>
    </AbsoluteFill>
  )
}

// ---------------------------------------------------------------------------
// Scene 4 — Factories & tools build new capability
// ---------------------------------------------------------------------------
export const Factories: React.FC = () => {
  const frame = useCurrentFrame()
  const { fps } = useVideoConfig()

  const blocks = [
    { icon: '🛠️', title: 'Tool Factory', desc: 'builds and registers tools' },
    { icon: '👥', title: 'Agent Factory', desc: 'builds new agents' },
    { icon: '🧵', title: 'Skill Layer', desc: 'reusable playbooks' },
    { icon: '🧠', title: 'Memory', desc: 'remembers reviews' }
  ]

  return (
    <AbsoluteFill style={{ background: C.bg, flexDirection: 'column' }}>
      <div style={{ marginTop: 60, padding: '0 60px' }}>
        <div style={{ fontSize: 16, letterSpacing: 5, color: C.accent, fontFamily: 'monospace' }}>
          03 — EXTENSIBLE
        </div>
        <div style={{ fontSize: 44, fontWeight: 700, marginTop: 14, maxWidth: 900 }}>
          When a capability is missing, <GradientText>Pompei builds it</GradientText>
        </div>
      </div>

      <div
        style={{
          marginTop: 50,
          padding: '0 60px',
          display: 'grid',
          gridTemplateColumns: '1fr 1fr',
          gap: 18
        }}
      >
        {blocks.map((b, i) => {
          const enter = spring({ frame: Math.max(0, frame - i * 12), fps, config: { damping: 15 } })
          return (
            <div
              key={b.title}
              style={{
                transform: `translateY(${(1 - enter) * 40}px)`,
                opacity: enter,
                padding: '28px',
                borderRadius: 18,
                background: C.surface,
                border: `1px solid ${C.accent}44`,
                display: 'flex',
                alignItems: 'center',
                gap: 20
              }}
            >
              <div
                style={{
                  width: 70,
                  height: 70,
                  borderRadius: 18,
                  background: `${C.accent}1f`,
                  display: 'flex',
                  justifyContent: 'center',
                  alignItems: 'center',
                  fontSize: 34,
                  flexShrink: 0
                }}
              >
                {b.icon}
              </div>
              <div>
                <div style={{ fontSize: 26, fontWeight: 700, color: C.text }}>{b.title}</div>
                <div style={{ fontSize: 17, color: C.muted, marginTop: 4 }}>{b.desc}</div>
              </div>
            </div>
          )
        })}
      </div>
    </AbsoluteFill>
  )
}

// ---------------------------------------------------------------------------
// Scene 5 — Closing: the vision
// ---------------------------------------------------------------------------
export const Outro: React.FC = () => {
  const frame = useCurrentFrame()
  const { durationInFrames } = useVideoConfig()

  const opacity = interpolate(frame, [durationInFrames - 35, durationInFrames - 12], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp'
  })
  const fadeOut = interpolate(frame, [durationInFrames - 20, durationInFrames], [1, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp'
  })

  return (
    <AbsoluteFill
      style={{
        background: C.bg,
        justifyContent: 'center',
        alignItems: 'center',
        opacity: fadeOut
      }}
    >
      <div style={{ textAlign: 'center', opacity }}>
        <div style={{ fontSize: 26, letterSpacing: 7, color: C.accent, fontFamily: 'monospace' }}>
          BUILD AN AI WORKFORCE
        </div>
        <div style={{ fontSize: 80, fontWeight: 800, marginTop: 18, letterSpacing: -2 }}>
          <GradientText>Around your business</GradientText>
        </div>
        <div style={{ fontSize: 26, color: C.muted, marginTop: 20 }}>
          Pompei — the AI Workforce Operating System
        </div>
        <div style={{ fontSize: 20, color: C.faint, marginTop: 10, fontFamily: 'monospace' }}>
          OPEN SOURCE · CONTRIBUTE ON GITHUB
        </div>
      </div>
    </AbsoluteFill>
  )
}
