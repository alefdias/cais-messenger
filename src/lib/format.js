function paraData(ts) {
  if (ts === null || ts === undefined) return new Date()
  if (typeof ts === 'number') {
    return new Date(ts < 1e11 ? ts * 1000 : ts)
  }
  const s = String(ts)
  if (/^\d+$/.test(s)) {
    const n = Number(s)
    return new Date(s.length > 11 ? n : n * 1000)
  }
  const d = new Date(s)
  return Number.isNaN(d.getTime()) ? new Date() : d
}

export function hora(ts) {
  return paraData(ts).toLocaleTimeString('pt-BR', {
    hour: '2-digit',
    minute: '2-digit'
  })
}

export function chaveDia(ts) {
  const d = paraData(ts)
  return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`
}

export function dia(ts) {
  const d = paraData(ts)
  const hoje = new Date()
  const ontem = new Date()
  ontem.setDate(hoje.getDate() - 1)

  if (chaveDia(d.getTime()) === chaveDia(hoje.getTime())) return 'Hoje'
  if (chaveDia(d.getTime()) === chaveDia(ontem.getTime())) return 'Ontem'

  return d.toLocaleDateString('pt-BR', {
    day: '2-digit',
    month: 'long',
    year: d.getFullYear() === hoje.getFullYear() ? undefined : 'numeric'
  })
}

export function iniciais(nome) {
  const limpo = String(nome ?? '').trim()
  if (!limpo) return '?'
  const partes = limpo.split(/[\s._-]+/).filter(Boolean)
  if (partes.length === 1) return partes[0].slice(0, 2).toUpperCase()
  return (partes[0][0] + partes[partes.length - 1][0]).toUpperCase()
}

export function tamanho(bytes) {
  const n = Number(bytes ?? 0)
  if (!Number.isFinite(n) || n <= 0) return '0 B'
  const unidades = ['B', 'KB', 'MB', 'GB', 'TB']
  let valor = n
  let i = 0
  while (valor >= 1024 && i < unidades.length - 1) {
    valor /= 1024
    i += 1
  }
  const casas = valor >= 100 || i === 0 ? 0 : valor >= 10 ? 1 : 2
  return `${valor.toFixed(casas)} ${unidades[i]}`
}

export function porcento(enviado, total) {
  const t = Number(total ?? 0)
  if (!t) return 0
  return Math.max(0, Math.min(100, Math.round((Number(enviado ?? 0) / t) * 100)))
}

export function rotuloStatus(status) {
  switch (status) {
    case 'pendente':
    case 'fila':
      return '🕒'
    case 'enviado':
    case 'enviada':
      return '✓'
    case 'entregue':
    case 'lida':
      return '✓✓'
    default:
      return ''
  }
}
