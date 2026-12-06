<script setup>
// The Remotion-rendered animation is served from /pompei.mp4 (web/public/).
const videoSrc = '/pompei.mp4'
</script>

<template>
  <section id="video" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 02 — BRIEF</span>
        <h2>WATCH THE SYSTEM<br />IN MOTION</h2>
        <p>
          A request enters the central brain, which understands it, plans the work,
          and coordinates a workforce of specialized agents — building, testing,
          and delivering as one organized system.
        </p>
      </div>

      <div class="video-wrap reveal">
        <div class="video-corners" aria-hidden="true">
          <span class="c c-tl"></span><span class="c c-tr"></span>
          <span class="c c-bl"></span><span class="c c-br"></span>
        </div>
        <video
          :src="videoSrc"
          poster="/poster.svg"
          controls
          loop
          muted
          playsinline
          preload="metadata"
        >
          Your browser does not support the video tag.
        </video>
        <div class="video-tag">SEQ.01 / POMPEI OVERVIEW · REMOTION</div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.video-wrap {
  position: relative;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  box-shadow: var(--shadow);
  padding: 10px;
}
.video-corners { position: absolute; inset: 0; pointer-events: none; }
.c {
  position: absolute;
  width: 16px; height: 16px;
  border: 1.5px solid var(--accent);
}
.c-tl { top: 4px; left: 4px; border-right: 0; border-bottom: 0; }
.c-tr { top: 4px; right: 4px; border-left: 0; border-bottom: 0; }
.c-bl { bottom: 4px; left: 4px; border-right: 0; border-top: 0; }
.c-br { bottom: 4px; right: 4px; border-left: 0; border-top: 0; }
video {
  display: block;
  width: 100%;
  aspect-ratio: 16 / 9;
  object-fit: cover;
  background: #050c18;
  border: 1px solid var(--border);
}
.video-tag {
  position: absolute;
  left: 18px; bottom: 18px;
  font-family: var(--font-mono);
  font-size: 0.7rem;
  letter-spacing: 0.08em;
  color: var(--accent);
  background: rgba(10, 22, 40, 0.85);
  border: 1px solid var(--border);
  padding: 5px 10px;
}
</style>
