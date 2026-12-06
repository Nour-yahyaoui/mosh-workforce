import React from 'react'
import { Composition, Sequence } from 'remotion'
import { Intro, CentralBrain, Workforce, Factories, Outro } from './Scenes'

// 30 FPS, 1920x1080. Scenes:
//   Intro       0-3s   (90 frames)
//   CentralBrain 3-6s  (90 frames)
//   Workforce   6-9s   (90 frames)
//   Factories   9-12s  (90 frames)
//   Outro       12-15s (90 frames)
export const PompeiExplainer: React.FC = () => {
  return (
    <Composition
      id="pompei-explainer"
      component={PompeiExplainerInner}
      durationInFrames={450}
      fps={30}
      width={1920}
      height={1080}
    />
  )
}

const PompeiExplainerInner: React.FC = () => {
  return (
    <>
      <Sequence durationInFrames={90}>{Intro}</Sequence>
      <Sequence from={90} durationInFrames={90}>
        {CentralBrain}
      </Sequence>
      <Sequence from={180} durationInFrames={90}>
        {Workforce}
      </Sequence>
      <Sequence from={270} durationInFrames={90}>
        {Factories}
      </Sequence>
      <Sequence from={360} durationInFrames={90}>
        {Outro}
      </Sequence>
    </>
  )
}

export default PompeiExplainer
