<script>
  import { tick } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { desktopDir } from '@tauri-apps/api/path'
  import { api } from '../api.js'
  import { chaveDia, dia, hora, iniciais, porcento, rotuloStatus, tamanho } from '../format.js'

  let {
    nome = null,
    contato = null,
    avatarRemoto = '',
    mensagens = [],
    digitando = false,
    ofertas = [],
    progressos = {},
    onenviar = async () => false,
    ondigitar = () => {},
    onaceitar = () => {},
    onrecusar = () => {},
    onarquivo = () => {},
    onconectar = () => {},
    onvoz = () => {},
    onvideo = () => {},
    onremoto = () => {},
    onencaminhar = () => {},
    onlimpar = () => {}
  } = $props()

  let texto = $state('')
  let area = $state(null)
  let buscaAberta = $state(false)
  let termoBusca = $state('')
  let buscaEl = $state(null)
  let respondendo = $state(null)
  let editando = $state(null)
  let emojisAberto = $state(false)
  let galeriaAberta = $state(false)
  let menuMaisAberto = $state(false)
  let enqueteAberta = $state(false)
  let enquetePergunta = $state('')
  let enqueteOpcoes = $state(['', ''])
  let eventoAberto = $state(false)
  let eventoTitulo = $state('')
  let eventoDataHora = $state('')
  let eventoLocal = $state('')
  let urgente = $state(false)

  const votosPorEnquete = $derived.by(() => {
    // { [pollId]: { [remetente]: optionIndex } }
    const mapa = {}
    for (const m of mensagens) {
      const mv = (m.texto || '').match(/^\[vote:([^:]+):(\d+)\]$/)
      if (mv) {
        const [, pid, idxStr] = mv
        const quem = m.direcao === 'enviada' ? '__eu__' : (m.contato || 'colega')
        if (!mapa[pid]) mapa[pid] = {}
        mapa[pid][quem] = Number(idxStr)
      }
    }
    return mapa
  })

  const rsvpPorEvento = $derived.by(() => {
    // { [evId]: { [remetente]: 'sim' | 'nao' } }
    const mapa = {}
    for (const m of mensagens) {
      const mr = (m.texto || '').match(/^\[rsvp:([^:]+):(sim|nao)\]$/)
      if (mr) {
        const [, eid, resp] = mr
        const quem = m.direcao === 'enviada' ? '__eu__' : (m.contato || 'colega')
        if (!mapa[eid]) mapa[eid] = {}
        mapa[eid][quem] = resp
      }
    }
    return mapa
  })

  function parseEnquete(texto) {
    const linhas = (texto || '').split('\n')
    const head = linhas[0]?.match(/^📊 \[ENQUETE:([^\]]+)\]\s*(.+)$/)
    if (!head) return null
    const opcoes = linhas.slice(1).map((l) => l.replace(/^\d+\|/, '').trim()).filter(Boolean)
    return { id: head[1], pergunta: head[2], opcoes }
  }

  function parseEvento(texto) {
    const linhas = (texto || '').split('\n')
    const head = linhas[0]?.match(/^📅 \[EVENTO:([^\]]+)\]\s*(.+)$/)
    if (!head) return null
    return { id: head[1], titulo: head[2], detalhes: linhas.slice(1).filter(Boolean) }
  }

  function votarEnquete(pid, idx) {
    onenviar(`[vote:${pid}:${idx}]`)
  }

  function responderEvento(eid, resp) {
    onenviar(`[rsvp:${eid}:${resp}]`)
  }

  async function enviarEnquete(e) {
    e?.preventDefault()
    const perg = enquetePergunta.trim()
    const ops = enqueteOpcoes.map((o) => o.trim()).filter(Boolean)
    if (!perg || ops.length < 2) return
    const pid = `p${Date.now()}`
    const linhas = ops.map((o, i) => `${i}|${o}`).join('\n')
    enqueteAberta = false
    enquetePergunta = ''
    enqueteOpcoes = ['', '']
    await onenviar(`📊 [ENQUETE:${pid}] ${perg}\n${linhas}`)
  }

  async function enviarEvento(e) {
    e?.preventDefault()
    const tit = eventoTitulo.trim()
    if (!tit) return
    const eid = `e${Date.now()}`
    const partes = [`📅 [EVENTO:${eid}] ${tit}`]
    if (eventoDataHora.trim()) partes.push(`🕒 Quando: ${eventoDataHora.trim()}`)
    if (eventoLocal.trim()) partes.push(`📍 Local: ${eventoLocal.trim()}`)
    eventoAberto = false
    eventoTitulo = ''
    eventoDataHora = ''
    eventoLocal = ''
    await onenviar(partes.join('\n'))
  }

  const listaEmojis = ['😀', '😂', '😍', '👍', '👏', '✅', '❌', '⚠️', '🔥', '💡', '🎉', '❤️', '🙏', '👀', '📄', '📞', '🎥', '🖥️', '🚀', '⏰']

  const edicoesPorMsg = $derived.by(() => {
    const mapa = {}
    for (const m of mensagens) {
      const mEdit = (m.texto || '').match(/^\[edit:([^:]+):([\s\S]+)\]$/)
      if (mEdit) mapa[mEdit[1]] = mEdit[2]
    }
    return mapa
  })

  const apagadasSet = $derived.by(() => {
    const s = new Set()
    for (const m of mensagens) {
      const mDel = (m.texto || '').match(/^\[del:([^\]]+)\]$/)
      if (mDel) s.add(mDel[1])
    }
    return s
  })

  const arquivosConversa = $derived(mensagens.filter((m) => m.tipo === 'arquivo' && m.arquivo))

  function apagarMsg(id) {
    onenviar(`[del:${id}]`)
  }

  function iniciarEdicao(m) {
    editando = m
    texto = edicoesPorMsg[m.id] ?? m.texto ?? ''
    area?.focus()
  }

  function inserirEmoji(em) {
    texto = `${texto}${em}`
    emojisAberto = false
    area?.focus()
  }
  let imagemAmpliada = $state(null)
  let pins = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_pins') || '{}')
      } catch {
        return {}
      }
    })()
  )

  const pinAtual = $derived(nome ? pins[nome] || null : null)

  function fixarMensagem(m) {
    if (!nome) return
    const textoPin = (m.texto || m.arquivo?.nome || '').slice(0, 120)
    const novo = { ...pins, [nome]: textoPin }
    pins = novo
    localStorage.setItem('pontolan_pins', JSON.stringify(novo))
  }

  function desfixar() {
    if (!nome) return
    const novo = { ...pins }
    delete novo[nome]
    pins = novo
    localStorage.setItem('pontolan_pins', JSON.stringify(novo))
  }
  let rapidasAberto = $state(false)
  let novaRapida = $state('')
  let respostasRapidas = $state(
    (() => {
      try {
        const salvo = JSON.parse(localStorage.getItem('pontolan_rapidas') || 'null')
        if (Array.isArray(salvo) && salvo.length) return salvo
      } catch {}
      return [
        'Recebido, já estou verificando 👍',
        'Pode enviar!',
        'Pedido pronto ✅',
        'Já estou indo'
      ]
    })()
  )

  function ehImagem(arq) {
    const n = (arq?.nome || arq?.caminho || '').toLowerCase()
    return /\.(png|jpe?g|gif|webp|bmp)$/.test(n) && !!arq?.caminho
  }

  function urlImagem(caminho) {
    try {
      return convertFileSrc(caminho)
    } catch {
      return ''
    }
  }

  const reacoesPorMsg = $derived.by(() => {
    const mapa = {}
    for (const m of mensagens) {
      const match = (m.texto || '').match(/^\[react:([^:]+):(.+)\]$/)
      if (match) {
        const [, alvoId, emoji] = match
        if (!mapa[alvoId]) mapa[alvoId] = {}
        mapa[alvoId][emoji] = (mapa[alvoId][emoji] || 0) + 1
      }
    }
    return mapa
  })

  function reagir(msgId, emoji) {
    onenviar(`[react:${msgId}:${emoji}]`)
  }

  function salvarRapidas(lista) {
    respostasRapidas = lista
    localStorage.setItem('pontolan_rapidas', JSON.stringify(lista))
  }

  function adicionarRapida() {
    const v = novaRapida.trim()
    if (!v) return
    salvarRapidas([...respostasRapidas, v])
    novaRapida = ''
  }

  async function aoColar(e) {
    const items = e.clipboardData?.items
    if (!items) return
    for (const item of items) {
      if (item.type && item.type.startsWith('image/')) {
        e.preventDefault()
        const file = item.getAsFile()
        if (!file) return
        try {
          const buf = await file.arrayBuffer()
          const caminho = await api.salvarPrint(Array.from(new Uint8Array(buf)))
          await onarquivo(caminho)
        } catch {}
        return
      }
    }
  }

  function onTeclaJanela(e) {
    if (!nome) return
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault()
      buscaAberta = true
      setTimeout(() => buscaEl?.focus(), 0)
    } else if (e.key === 'Escape' && buscaAberta) {
      buscaAberta = false
      termoBusca = ''
    }
  }
  let lista = $state(null)
  let enviando = $state(false)

  const online = $derived(!!contato?.online)
  const rotulosPresenca = {
    ocupado: 'ocupado',
    ausente: 'ausente',
    nao_perturbe: 'não perturbe'
  }
  const statusTexto = $derived(
    digitando
      ? 'digitando…'
      : !online
        ? 'offline'
        : rotulosPresenca[contato?.presenca] || 'online'
  )
  const fingerprint = $derived(contato?.fingerprint || '')

  const itens = $derived.by(() => {
    const saida = []
    let ultimo = null
    for (const m of mensagens) {
      const d = chaveDia(m.ts)
      if (d !== ultimo) {
        saida.push({ tipo: 'dia', chave: `dia:${d}`, titulo: dia(m.ts) })
        ultimo = d
      }
      saida.push({ tipo: 'msg', chave: m.id, m })
    }
    return saida
  })

  $effect(() => {
    // rola para o fim quando chegam mensagens, troca de conversa ou muda a digitação
    mensagens.length
    digitando
    nome
    const el = lista
    if (!el) return
    queueMicrotask(() => {
      if (lista) lista.scrollTop = lista.scrollHeight
    })
  })

  function crescer(el) {
    if (!el) return
    el.style.height = 'auto'
    el.style.height = `${Math.min(el.scrollHeight, 160)}px`
  }

  function aoDigitar(e) {
    texto = e.target.value
    crescer(e.target)
    if (texto.trim()) ondigitar()
  }

  async function enviar(e) {
    e?.preventDefault()
    const t = texto.trim()
    if (!t || enviando) return
    enviando = true
    if (editando) {
      const alvoId = editando.id
      editando = null
      texto = ''
      try {
        await onenviar(`[edit:${alvoId}:${t}]`)
      } finally {
        enviando = false
        await tick()
        crescer(area)
        area?.focus()
      }
      return
    }
    const base = urgente ? `🚨 [URGENTE] ${t}` : t
    const corpo = respondendo
      ? `> ${(respondendo.texto || respondendo.arquivo?.nome || '').slice(0, 80).replace(/\n/g, ' ')}\n${base}`
      : base
    texto = ''
    const anterior = respondendo
    const eraUrgente = urgente
    respondendo = null
    urgente = false
    try {
      const ok = await onenviar(corpo)
      if (!ok) {
        texto = t
        respondendo = anterior
        urgente = eraUrgente
      }
    } finally {
      enviando = false
      await tick()
      crescer(area)
      area?.focus()
    }
  }

  function tecla(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      enviar(e)
    }
  }

  async function anexar() {
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        multiple: true,
        title: 'Escolher qualquer arquivo',
        defaultPath,
        filters: [{ name: 'Todos os arquivos (*.*)', extensions: ['*'] }]
      })
      if (!escolha) return
      const caminhos = Array.isArray(escolha) ? escolha : [escolha]
      for (const caminho of caminhos) await onarquivo(caminho)
    } catch {
      // fora do Tauri (dev no navegador) não há seletor nativo
    }
  }

  // A pasta vira um .zip no backend antes de sair (mesmo protocolo de arquivo).
  async function anexarPasta() {
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        directory: true,
        multiple: false,
        title: 'Escolher pasta',
        defaultPath
      })
      if (!escolha) return
      await onarquivo(Array.isArray(escolha) ? escolha[0] : escolha)
    } catch {
      // idem
    }
  }

  function pct(m) {
    const p = progressos[m.id]
    if (!p) return null
    return porcento(p.enviado, p.total)
  }
</script>

<svelte:window onkeydown={onTeclaJanela} />

<section class="chat">
  {#if !nome}
    <div class="vazio">
      <div class="brand-logo" aria-hidden="true" style="width:64px;height:64px;border-radius:18px">
        <svg viewBox="0 0 64 64" width="42" height="42" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M14 12h36a8 8 0 0 1 8 8v20a8 8 0 0 1-8 8H26l-10 8v-8a8 8 0 0 1-8-8V20a8 8 0 0 1 8-8Z" fill="var(--accent)"/>
          <line x1="23" y1="30" x2="41" y2="30" stroke="#ffffff" stroke-width="3.5" stroke-linecap="round"/>
          <circle cx="23" cy="30" r="4.8" fill="#ffffff"/>
          <circle cx="41" cy="30" r="4.8" fill="#ffffff"/>
        </svg>
      </div>
      <h2 style="color:var(--accent)">PontoLAN</h2>
      <p>
        Conversa direta entre computadores da mesma rede. Sem conta, sem servidor, sem
        internet.
      </p>
      <p class="dica">
        Digite o nome de uma máquina na barra da esquerda para abrir uma conversa.
      </p>
    </div>
  {:else}
    <header class="chat-head">
      <div class="avatar" style="overflow:hidden;padding:0">
        {#if avatarRemoto}
          <img
            src={avatarRemoto}
            alt={nome}
            style="width:100%;height:100%;object-fit:cover;display:block"
          />
        {:else}
          {iniciais(nome)}
        {/if}
      </div>
      <div class="chat-head-info">
        <h2 class="chat-nome">{nome}</h2>
        <div class="chat-status">
          <span class="dot" class:online></span>
          <span>{statusTexto}</span>
          {#if fingerprint}
            <span class="fp" title="fingerprint da identidade do contato"
              >{fingerprint.slice(0, 12)}</span
            >
          {/if}
        </div>
      </div>
      <div class="chat-actions">
        <button
          class="btn-icone"
          onclick={() => onvoz()}
          disabled={!online}
          title="Chamada de voz"
          aria-label="Chamada de voz"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => onvideo()}
          disabled={!online}
          title="Chamada de vídeo"
          aria-label="Chamada de vídeo"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="23 7 16 12 23 17 23 7"/><rect x="1" y="5" width="15" height="14" rx="2" ry="2"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => onremoto()}
          disabled={!online}
          title="Acesso remoto"
          aria-label="Acesso remoto"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => (galeriaAberta = !galeriaAberta)}
          title="Galeria de arquivos e fotos"
          aria-label="Galeria de arquivos"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => {
            buscaAberta = !buscaAberta
            if (!buscaAberta) termoBusca = ''
            else setTimeout(() => buscaEl?.focus(), 0)
          }}
          title="Buscar na conversa (Ctrl+F)"
          aria-label="Buscar na conversa"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => {
            if (confirm(`Limpar todo o histórico local da conversa com ${nome}?`)) {
              onlimpar(nome)
            }
          }}
          title="Limpar histórico da conversa"
          aria-label="Limpar conversa"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>
        </button>
        {#if !online}
          <button class="btn" onclick={() => onconectar(nome)}>Reconectar</button>
        {/if}
      </div>
    </header>

    {#if pinAtual}
      <div class="pin-banner">
        <span>📌 <strong>Fixado:</strong> {pinAtual}</span>
        <button type="button" class="btn-ghost" onclick={desfixar} title="Desfixar">✕</button>
      </div>
    {/if}

    {#if galeriaAberta}
      <div class="galeria-box">
        <div class="galeria-head">
          <strong>Arquivos e fotos desta conversa ({arquivosConversa.length})</strong>
          <button type="button" class="btn-ghost" onclick={() => (galeriaAberta = false)}>Fechar</button>
        </div>
        {#if arquivosConversa.length === 0}
          <p class="muted" style="margin:6px 0">Nenhum arquivo trocado ainda.</p>
        {:else}
          <div class="galeria-grid">
            {#each arquivosConversa as m (m.id)}
              <div class="galeria-item">
                {#if ehImagem(m.arquivo)}
                  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
                  <img
                    src={urlImagem(m.arquivo.caminho)}
                    alt={m.arquivo.nome}
                    onclick={() => (imagemAmpliada = urlImagem(m.arquivo.caminho))}
                  />
                {:else}
                  <div class="galeria-doc">📄</div>
                {/if}
                <span title={m.arquivo.nome}>{m.arquivo.nome}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    {#if buscaAberta}
      <div style="display:flex;gap:8px;padding:8px 16px;border-bottom:1px solid var(--border);background:var(--bg-soft)">
        <input
          bind:this={buscaEl}
          bind:value={termoBusca}
          placeholder="Buscar mensagem ou arquivo nesta conversa..."
          aria-label="Buscar na conversa"
          style="flex:1;padding:6px 10px;border:1px solid var(--border);border-radius:8px;background:var(--panel);color:var(--text)"
        />
        <button
          class="btn-ghost"
          onclick={() => {
            buscaAberta = false
            termoBusca = ''
          }}>Fechar</button
        >
      </div>
    {/if}

    <div class="mensagens" bind:this={lista}>
      {#each itens.filter((it) => {
        if (
          it.tipo !== 'dia' &&
          /^\[(react|edit|del|vote|rsvp):/.test(it.m.texto || '')
        )
          return false
        const q = termoBusca.trim().toLowerCase()
        if (!q) return true
        if (it.tipo === 'dia') return false
        const m = it.m
        return (
          (m.texto || '').toLowerCase().includes(q) ||
          (m.arquivo?.nome || '').toLowerCase().includes(q)
        )
      }) as it (it.chave)}
        {#if it.tipo === 'dia'}
          <div class="dia">{it.titulo}</div>
        {:else}
          {@const m = it.m}
          {@const reacoes = reacoesPorMsg[m.id] || {}}
          <div class="msg-row" class:out={m.direcao === 'enviada'}>
            <div class="bubble" class:out={m.direcao === 'enviada'} class:in={m.direcao === 'recebida'}>
              <div class="msg-hover-bar">
                <button type="button" onclick={() => reagir(m.id, '👍')} title="Curtir">👍</button>
                <button type="button" onclick={() => reagir(m.id, '✅')} title="Confirmado">✅</button>
                <button type="button" onclick={() => reagir(m.id, '👀')} title="Visto">👀</button>
                <button type="button" onclick={() => { respondendo = m; area?.focus() }} title="Responder">↩</button>
                <button type="button" onclick={() => onencaminhar(m)} title="Encaminhar">↪</button>
                <button type="button" onclick={() => fixarMensagem(m)} title="Fixar no topo">📌</button>
                {#if m.direcao === 'enviada' && m.tipo !== 'arquivo' && !apagadasSet.has(m.id)}
                  <button type="button" onclick={() => iniciarEdicao(m)} title="Editar">✏️</button>
                  <button type="button" onclick={() => apagarMsg(m.id)} title="Apagar">🗑️</button>
                {/if}
              </div>
              {#if m.tipo === 'arquivo' && m.arquivo}
                {#if ehImagem(m.arquivo)}
                  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
                  <img
                    src={urlImagem(m.arquivo.caminho)}
                    alt={m.arquivo.nome}
                    class="msg-img-preview"
                    onclick={() => (imagemAmpliada = urlImagem(m.arquivo.caminho))}
                  />
                {/if}
                <div class="arquivo-card">
                  <div class="arquivo-icone">📄</div>
                  <div class="arquivo-info">
                    <span class="arquivo-nome" title={m.arquivo.nome}>{m.arquivo.nome}</span>
                    <span class="arquivo-tamanho">
                      {tamanho(m.arquivo.tamanho)}
                      {#if m.arquivo.status === 'recebido'}· recebido{/if}
                      {#if m.arquivo.sha256}· {m.arquivo.sha256.slice(0, 8)}{/if}
                    </span>
                    {#if pct(m) !== null && pct(m) < 100}
                      <div class="arquivo-barra">
                        <div class="arquivo-preenchida" style={`width:${pct(m)}%`}></div>
                      </div>
                    {/if}
                    {#if m.arquivo.caminho}
                      <div style="display:flex;gap:6px;margin-top:6px">
                        <button
                          type="button"
                          class="btn-ghost"
                          style="font-size:11px;padding:3px 8px"
                          onclick={() => api.abrirArquivo(m.arquivo.caminho)}
                        >
                          📂 Abrir
                        </button>
                        <button
                          type="button"
                          class="btn-ghost"
                          style="font-size:11px;padding:3px 8px"
                          onclick={() => api.abrirPasta(m.arquivo.caminho)}
                        >
                          📁 Pasta
                        </button>
                      </div>
                    {/if}
                  </div>
                </div>
              {:else if apagadasSet.has(m.id)}
                <div class="msg-texto" style="font-style:italic;opacity:0.65">🚫 Mensagem apagada</div>
              {:else if parseEnquete(m.texto)}
                {@const enq = parseEnquete(m.texto)}
                {@const votosMap = votosPorEnquete[enq.id] || {}}
                {@const listaVotos = Object.values(votosMap)}
                {@const totalVotos = listaVotos.length}
                {@const meuVoto = votosMap.__eu__}
                <div class="poll-card">
                  <div class="poll-title">📊 {enq.pergunta}</div>
                  {#each enq.opcoes as op, idx (idx)}
                    {@const qtd = listaVotos.filter((v) => v === idx).length}
                    {@const p = totalVotos ? Math.round((qtd / totalVotos) * 100) : 0}
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={meuVoto === idx}
                      onclick={() => votarEnquete(enq.id, idx)}
                    >
                      <div class="poll-bar" style={`width:${p}%`}></div>
                      <span class="poll-lbl">{op}</span>
                      <span class="poll-stat">{qtd} ({p}%)</span>
                    </button>
                  {/each}
                  <div class="poll-foot">{totalVotos} voto(s) · clique para votar</div>
                </div>
              {:else if parseEvento(m.texto)}
                {@const ev = parseEvento(m.texto)}
                {@const rsvpMap = rsvpPorEvento[ev.id] || {}}
                {@const sims = Object.values(rsvpMap).filter((v) => v === 'sim').length}
                {@const naos = Object.values(rsvpMap).filter((v) => v === 'nao').length}
                {@const minhaResp = rsvpMap.__eu__}
                <div class="poll-card">
                  <div class="poll-title">📅 {ev.titulo}</div>
                  {#each ev.detalhes as d}
                    <div style="font-size:12px;color:#475569">{d}</div>
                  {/each}
                  <div style="display:flex;gap:6px;margin-top:6px">
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={minhaResp === 'sim'}
                      onclick={() => responderEvento(ev.id, 'sim')}
                    >
                      ✅ Vou ({sims})
                    </button>
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={minhaResp === 'nao'}
                      onclick={() => responderEvento(ev.id, 'nao')}
                    >
                      ❌ Não ({naos})
                    </button>
                  </div>
                </div>
              {:else if ((edicoesPorMsg[m.id] ?? m.texto) || '').startsWith('> ')}
                {@const linhas = ((edicoesPorMsg[m.id] ?? m.texto) || '').split('\n')}
                <div class="msg-quote">{linhas[0].slice(2)}</div>
                <div class="msg-texto">
                  {linhas.slice(1).join('\n')}
                  {#if edicoesPorMsg[m.id]}<small style="opacity:0.65"> (editado)</small>{/if}
                </div>
              {:else}
                <div class="msg-texto">
                  {edicoesPorMsg[m.id] ?? m.texto}
                  {#if edicoesPorMsg[m.id]}<small style="opacity:0.65"> (editado)</small>{/if}
                </div>
              {/if}
              {#if Object.keys(reacoes).length > 0}
                <div class="msg-reacoes">
                  {#each Object.entries(reacoes) as [em, qtd] (em)}
                    <button type="button" class="reacao-pill" onclick={() => reagir(m.id, em)}>
                      {em} {qtd}
                    </button>
                  {/each}
                </div>
              {/if}
              <div class="msg-meta">
                <span>{hora(m.ts)}</span>
                {#if m.direcao === 'enviada' && m.status}
                  <span class="msg-status {m.status}">{rotuloStatus(m.status)}</span>
                {/if}
              </div>
            </div>
          </div>
        {/if}
      {:else}
        <div class="dia">sem mensagens ainda</div>
      {/each}
    </div>

    {#if ofertas.length > 0}
      {#each ofertas as o (o.id)}
        <div class="oferta">
          <div class="arquivo-icone">📎</div>
          <div class="oferta-info">
            <strong>{o.nome}</strong>
            <span>{tamanho(o.tamanho)} · aguardando sua decisão</span>
          </div>
          <div class="oferta-acoes">
            <button class="btn primario" onclick={() => onaceitar(o)}>Aceitar</button>
            <button class="btn perigo" onclick={() => onrecusar(o)}>Recusar</button>
          </div>
        </div>
      {/each}
    {/if}

    <div class="digitando">{digitando ? `${nome} está digitando…` : ''}</div>

    {#if editando}
      <div class="reply-banner">
        <span>✏️ Editando mensagem</span>
        <button type="button" class="btn-ghost" onclick={() => { editando = null; texto = '' }}>Cancelar</button>
      </div>
    {/if}

    {#if emojisAberto}
      <div class="emoji-box">
        {#each listaEmojis as em}
          <button type="button" class="emoji-btn" onclick={() => inserirEmoji(em)}>{em}</button>
        {/each}
      </div>
    {/if}

    {#if respondendo}
      <div class="reply-banner">
        <span>↩ Respondendo: <strong>{(respondendo.texto || respondendo.arquivo?.nome || '').slice(0, 60)}</strong></span>
        <button type="button" class="btn-ghost" onclick={() => (respondendo = null)}>✕</button>
      </div>
    {/if}

    {#if rapidasAberto}
      <div class="rapidas-box">
        <div class="rapidas-list">
          {#each respostasRapidas as frase, idx (idx)}
            <div class="rapida-item">
              <button
                type="button"
                class="rapida-send"
                onclick={() => {
                  rapidasAberto = false
                  onenviar(frase)
                }}>{frase}</button
              >
              <button
                type="button"
                class="rapida-del"
                onclick={() => salvarRapidas(respostasRapidas.filter((_, i) => i !== idx))}
                title="Remover">✕</button
              >
            </div>
          {/each}
        </div>
        <div class="rapidas-add">
          <input bind:value={novaRapida} placeholder="Nova frase rápida..." onkeydown={(e) => e.key === 'Enter' && (e.preventDefault(), adicionarRapida())} />
          <button type="button" class="btn" onclick={adicionarRapida}>Adicionar</button>
        </div>
      </div>
    {/if}

    {#if menuMaisAberto}
      <div class="mais-menu">
        <button type="button" onclick={() => { menuMaisAberto = false; anexar() }}>
          📄 Enviar arquivo
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; anexarPasta() }}>
          📁 Enviar pasta (.zip)
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; enqueteAberta = true; eventoAberto = false }}>
          📊 Criar enquete
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; eventoAberto = true; enqueteAberta = false }}>
          📅 Criar evento
        </button>
      </div>
    {/if}

    {#if enqueteAberta}
      <form class="rapidas-box" onsubmit={enviarEnquete}>
        <strong style="font-size:13px">📊 Nova enquete</strong>
        <input bind:value={enquetePergunta} placeholder="Pergunta da enquete..." required />
        {#each enqueteOpcoes as _, idx}
          <input bind:value={enqueteOpcoes[idx]} placeholder={`Opção ${idx + 1}`} required={idx < 2} />
        {/each}
        <div style="display:flex;gap:6px;justify-content:space-between">
          <button
            type="button"
            class="btn-ghost"
            onclick={() => (enqueteOpcoes = [...enqueteOpcoes, ''])}
          >
            + Opção
          </button>
          <div style="display:flex;gap:6px">
            <button type="button" class="btn-ghost" onclick={() => (enqueteAberta = false)}>Cancelar</button>
            <button type="submit" class="btn">Enviar enquete</button>
          </div>
        </div>
      </form>
    {/if}

    {#if eventoAberto}
      <form class="rapidas-box" onsubmit={enviarEvento}>
        <strong style="font-size:13px">📅 Novo evento</strong>
        <input bind:value={eventoTitulo} placeholder="Título (ex.: Reunião da equipe)" required />
        <input bind:value={eventoDataHora} placeholder="Data e horário (ex.: Hoje às 15:00)" />
        <input bind:value={eventoLocal} placeholder="Local ou setor (ex.: Sala 2 / Farmácia)" />
        <div style="display:flex;gap:6px;justify-content:flex-end">
          <button type="button" class="btn-ghost" onclick={() => (eventoAberto = false)}>Cancelar</button>
          <button type="submit" class="btn">Enviar evento</button>
        </div>
      </form>
    {/if}

    <form class="composer" onsubmit={enviar}>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => (menuMaisAberto = !menuMaisAberto)}
        title="Anexar arquivo, pasta, enquete ou evento"
        aria-label="Mais opções"
      >
        +
      </button>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => (emojisAberto = !emojisAberto)}
        title="Emojis"
        aria-label="Inserir emoji"
      >
        😊
      </button>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => (rapidasAberto = !rapidasAberto)}
        title="Respostas rápidas"
        aria-label="Respostas rápidas"
      >
        ⚡
      </button>
      <button
        type="button"
        class="btn-anexo"
        style={urgente ? 'background:#dc2626;color:#ffffff' : ''}
        onclick={() => (urgente = !urgente)}
        title={urgente ? 'Modo URGENTE ativo (clique para desativar)' : 'Enviar como ALERTA URGENTE'}
        aria-label="Alerta urgente"
      >
        🚨
      </button>
      <textarea
        bind:this={area}
        value={texto}
        oninput={aoDigitar}
        onkeydown={tecla}
        onpaste={aoColar}
        placeholder={`Mensagem para ${nome} (Ctrl+V para colar print)`}
        rows="1"
        aria-label="Mensagem"
      ></textarea>
      <button
        type="submit"
        class="btn-enviar"
        disabled={!texto.trim() || enviando}
        title="Enviar"
        aria-label="Enviar mensagem"
      >
        ➤
      </button>
    </form>
  {/if}
</section>

{#if imagemAmpliada}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="img-lightbox" onclick={() => (imagemAmpliada = null)}>
    <img src={imagemAmpliada} alt="Visualização ampliada" />
  </div>
{/if}

<style>
  .bubble {
    position: relative;
  }
  .msg-hover-bar {
    position: absolute;
    top: -18px;
    right: 0;
    left: auto;
    display: none;
    align-items: center;
    white-space: nowrap;
    gap: 2px;
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 999px;
    padding: 2px 6px;
    box-shadow: 0 4px 12px rgba(15, 23, 42, 0.14);
    z-index: 30;
  }
  .bubble.in .msg-hover-bar {
    left: 0;
    right: auto;
  }
  .bubble.out .msg-hover-bar {
    right: 0;
    left: auto;
  }
  .bubble:hover .msg-hover-bar {
    display: flex;
  }
  .msg-hover-bar button {
    border: none;
    background: transparent;
    cursor: pointer;
    font-size: 13px;
    padding: 2px 4px;
    border-radius: 6px;
  }
  .msg-hover-bar button:hover {
    background: #f1f5f9;
  }
  .msg-quote {
    border-left: 3px solid var(--accent);
    background: rgba(15, 23, 42, 0.05);
    padding: 4px 8px;
    border-radius: 4px;
    font-size: 12px;
    color: #475569;
    margin-bottom: 6px;
  }
  .msg-reacoes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
  }
  .reacao-pill {
    border: 1px solid #e2e8f0;
    background: #ffffff;
    color: #0f172a;
    border-radius: 999px;
    padding: 1px 7px;
    font-size: 11px;
    cursor: pointer;
  }
  .msg-img-preview {
    max-width: 260px;
    max-height: 200px;
    border-radius: 8px;
    margin-bottom: 6px;
    cursor: zoom-in;
    display: block;
    object-fit: cover;
  }
  .img-lightbox {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.85);
    display: grid;
    place-items: center;
    z-index: 1200;
    cursor: zoom-out;
  }
  .img-lightbox img {
    max-width: 90vw;
    max-height: 90vh;
    border-radius: 10px;
  }
  .reply-banner,
  .pin-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 14px;
    background: #f8fafc;
    border-bottom: 1px solid #e2e8f0;
    font-size: 12px;
    color: #0f172a;
  }
  .rapidas-box {
    padding: 10px 14px;
    background: #f8fafc;
    border-top: 1px solid #e2e8f0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .rapidas-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .rapida-item {
    display: inline-flex;
    align-items: center;
    background: #ffffff;
    border: 1px solid #cbd5e1;
    border-radius: 999px;
    overflow: hidden;
  }
  .rapida-send {
    border: none;
    background: transparent;
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
    color: #0f172a;
  }
  .rapida-send:hover {
    background: #eef2f6;
  }
  .rapida-del {
    border: none;
    background: transparent;
    padding: 5px 7px;
    font-size: 11px;
    cursor: pointer;
    color: #94a3b8;
  }
  .rapidas-add {
    display: flex;
    gap: 6px;
  }
  .rapidas-add input,
  .rapidas-box input {
    flex: 1;
    padding: 6px 10px;
    border: 1px solid #cbd5e1;
    border-radius: 8px;
    font-size: 12px;
  }
  .mais-menu {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px 14px;
    background: #f8fafc;
    border-top: 1px solid #e2e8f0;
  }
  .mais-menu button {
    border: 1px solid #cbd5e1;
    background: #ffffff;
    color: #0f172a;
    border-radius: 999px;
    padding: 6px 12px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }
  .mais-menu button:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .poll-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 230px;
  }
  .poll-title {
    font-weight: 700;
    font-size: 14px;
    color: #0f172a;
  }
  .poll-opt {
    position: relative;
    overflow: hidden;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    border: 1px solid #cbd5e1;
    background: #ffffff;
    color: #0f172a;
    font-size: 13px;
    cursor: pointer;
    text-align: left;
  }
  .poll-opt.escolhida {
    border-color: var(--accent);
    font-weight: 700;
  }
  .poll-bar {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: var(--accent-soft);
    pointer-events: none;
    transition: width 0.25s ease;
  }
  .poll-lbl,
  .poll-stat {
    position: relative;
    z-index: 1;
  }
  .poll-stat {
    font-size: 11px;
    color: #64748b;
  }
  .poll-foot {
    font-size: 11px;
    color: #64748b;
  }
  .emoji-box {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 8px 14px;
    background: #f8fafc;
    border-top: 1px solid #e2e8f0;
  }
  .emoji-btn {
    border: none;
    background: transparent;
    font-size: 18px;
    padding: 4px 6px;
    border-radius: 6px;
    cursor: pointer;
  }
  .emoji-btn:hover {
    background: #e2e8f0;
  }
  .galeria-box {
    padding: 10px 16px;
    background: #f8fafc;
    border-bottom: 1px solid #e2e8f0;
    max-height: 220px;
    overflow-y: auto;
  }
  .galeria-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
    font-size: 13px;
  }
  .galeria-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(92px, 1fr));
    gap: 8px;
  }
  .galeria-item {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 8px;
    padding: 6px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    font-size: 11px;
  }
  .galeria-item img {
    width: 100%;
    height: 60px;
    object-fit: cover;
    border-radius: 6px;
    cursor: zoom-in;
  }
  .galeria-doc {
    height: 60px;
    display: grid;
    place-items: center;
    font-size: 24px;
  }
  .galeria-item span {
    width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: center;
  }
</style>
