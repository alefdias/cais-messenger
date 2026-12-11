let ctx = null

export function tocarSom(tipo = 'receber') {
  try {
    const AudioCtx = window.AudioContext || window.webkitAudioContext
    if (!AudioCtx) return
    if (!ctx) ctx = new AudioCtx()
    if (ctx.state === 'suspended') ctx.resume()

    const osc = ctx.createOscillator()
    const gain = ctx.createGain()
    osc.type = 'sine'

    const agora = ctx.currentTime
    if (tipo === 'urgente') {
      [0, 0.18, 0.36].forEach((offset) => {
        const o = ctx.createOscillator()
        const g = ctx.createGain()
        o.type = 'triangle'
        o.frequency.setValueAtTime(920, agora + offset)
        g.gain.setValueAtTime(0.16, agora + offset)
        g.gain.exponentialRampToValueAtTime(0.001, agora + offset + 0.14)
        o.connect(g)
        g.connect(ctx.destination)
        o.start(agora + offset)
        o.stop(agora + offset + 0.14)
      })
      return
    }
    if (tipo === 'enviar') {
      osc.frequency.setValueAtTime(520, agora)
      osc.frequency.exponentialRampToValueAtTime(760, agora + 0.08)
      gain.gain.setValueAtTime(0.08, agora)
      gain.gain.exponentialRampToValueAtTime(0.001, agora + 0.1)
      osc.connect(gain)
      gain.connect(ctx.destination)
      osc.start(agora)
      osc.stop(agora + 0.1)
    } else {
      osc.frequency.setValueAtTime(660, agora)
      osc.frequency.setValueAtTime(880, agora + 0.07)
      gain.gain.setValueAtTime(0.1, agora)
      gain.gain.exponentialRampToValueAtTime(0.001, agora + 0.16)
      osc.connect(gain)
      gain.connect(ctx.destination)
      osc.start(agora)
      osc.stop(agora + 0.16)
    }
  } catch {
    // ignora se áudio não estiver disponível
  }
}
