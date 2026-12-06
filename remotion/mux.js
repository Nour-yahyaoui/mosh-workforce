// Standalone audio mux: voiceover + typing/zoom SFX over the silent video.
const { spawnSync } = require('child_process')
const path = require('path')

const FF = '/usr/local/lib/python3.11/dist-packages/imageio_ffmpeg/binaries/ffmpeg-linux-x86_64-v9.0.2'
const silent = path.join(__dirname, 'out', 'pompei-silent.mp4')
const voiceover = path.join(__dirname, '..', 'web', 'docs', 'audio', 'pompei-voiceover.mp3')
const typing = path.join(__dirname, 'sfx', 'typing.mp3')
const zoom = path.join(__dirname, 'sfx', 'zoom.mp3')
const OUT = path.join(__dirname, 'out', 'pompei.mp4')

const typingAt = [2200, 55600, 61500, 66000, 106200, 111800, 144600, 149300]
const zoomAt = [100, 51200, 108200, 165400, 234400, 315400, 375400, 429400, 477400]

const args = ['-y', '-i', silent, '-i', voiceover]
const filt = [`[1:a]aformat=sample_fmts=fltp:sample_rates=44100:channel_layouts=stereo[vo]`]
let idx = 2
const mixLabels = ['vo']
for (const t of typingAt) {
  args.push('-i', typing)
  filt.push(`[${idx}:a]adelay=${t}|${t},volume=0.32[ty${idx}]`)
  mixLabels.push(`ty${idx}`)
  idx++
}
for (const t of zoomAt) {
  args.push('-i', zoom)
  filt.push(`[${idx}:a]adelay=${t}|${t},volume=0.16[zz${idx}]`)
  mixLabels.push(`zz${idx}`)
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
  OUT
)
const r = spawnSync(FF, args, { stdio: 'inherit' })
if (r.status !== 0) {
  console.error('audio mux failed')
  process.exit(r.status || 1)
}
console.log('done ->', OUT)
