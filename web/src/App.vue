<script setup>
import { onMounted } from 'vue'
import NavBar from './components/NavBar.vue'
import Hero from './components/Hero.vue'
import IdeaSection from './components/IdeaSection.vue'
import ArchitectureSection from './components/ArchitectureSection.vue'
import HowItWorks from './components/HowItWorks.vue'
import WorkforceSection from './components/WorkforceSection.vue'
import SuperpowersSection from './components/SuperpowersSection.vue'
import TrySection from './components/TrySection.vue'
import TabBar from './components/TabBar.vue'
import FounderSection from './components/FounderSection.vue'
import SiteFooter from './components/SiteFooter.vue'

onMounted(() => {
  const els = document.querySelectorAll('.reveal')
  const io = new IntersectionObserver(
    (entries) => {
      entries.forEach((e) => {
        if (e.isIntersecting) {
          e.target.classList.add('in')
          io.unobserve(e.target)
        }
      })
    },
    { threshold: 0.12 }
  )
  els.forEach((el) => io.observe(el))
})
</script>

<template>
  <NavBar />
  <main>
    <Hero />
    <IdeaSection />
    <ArchitectureSection />
    <HowItWorks />
    <WorkforceSection />
    <SuperpowersSection />
    <TrySection />
    <FounderSection />
  </main>
  <SiteFooter />
  <TabBar />
</template>
