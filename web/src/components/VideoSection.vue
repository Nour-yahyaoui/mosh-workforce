<script setup>
// The Remotion-rendered animation is served from /pompei.mp4 (web/public/).
// If the file is absent, the poster + caption still communicate the concept.
const videoSrc = '/pompei.mp4'
</script>

<template>
  <section id="video" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">See it in motion</span>
        <h2>Watch Pompei in <span class="gradient-text">action</span></h2>
        <p>
          A request enters the central brain, which understands it, plans the work,
          and coordinates a workforce of specialized agents — building, testing, and
          delivering as one organized system.
        </p>
      </div>

      <div class="video-wrap reveal">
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
        <div class="video-badge">Remotion animation · Pompei overview</div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.video-wrap {
  position: relative;
  border-radius: var(--radius);
  overflow: hidden;
  border: 1px solid var(--border-strong);
  box-shadow: var(--shadow);
  background: var(--bg-2);
}
video {
  display: block;
  width: 100%;
  aspect-ratio: 16 / 9;
  object-fit: cover;
  background: #04070e;
}
.video-badge {
  position: absolute;
  left: 16px; bottom: 16px;
  font-family: var(--mono);
  font-size: 0.74rem;
  color: var(--text);
  background: rgba(7, 10, 18, 0.7);
  border: 1px solid var(--border);
  padding: 6px 11px;
  border-radius: 999px;
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}
</style>
