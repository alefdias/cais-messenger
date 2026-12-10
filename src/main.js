import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'

window.addEventListener('error', (e) => {
  const el = document.getElementById('app')
  if (el && !el.innerHTML) {
    el.innerHTML = `<pre style="padding:20px;color:#dc2626;font-family:monospace;white-space:pre-wrap">Erro: ${e.message}\n${e.error?.stack || ''}</pre>`
  }
})

try {
  mount(App, { target: document.getElementById('app') })
} catch (e) {
  document.getElementById('app').innerHTML = `<pre style="padding:20px;color:#dc2626;font-family:monospace;white-space:pre-wrap">Erro ao iniciar: ${e.message}\n${e.stack || ''}</pre>`
}
