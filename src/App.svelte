<script>
  import { onMount } from 'svelte'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import Sidebar from './lib/components/Sidebar.svelte'
  import Chat from './lib/components/Chat.svelte'
  import Agenda from './lib/components/Agenda.svelte'
  import Settings from './lib/components/Settings.svelte'
  import CallModal from './lib/components/CallModal.svelte'
  import RemoteModal from './lib/components/RemoteModal.svelte'
  import NavRail from './lib/components/NavRail.svelte'
  import { tocarSom } from './lib/sound.js'
  import { api } from './lib/api.js'

  let status = $state(null)
  let contatos = $state([])
  let conversas = $state([])
  let descobertos = $state([])
  let atual = $state(null)
  let mensagens = $state([])
  let digitando = $state(false)
  let ofertas = $state([])
  let progressos = $state({})
  let toasts = $state([])
  let agendaAberta = $state(false)
  let configAberta = $state(false)
  let chamadaAtiva = $state(false)
  let chamadaRecebida = $state(null)
  let chamadaComVideo = $state(true)
  let callModal = $state(null)
  let remoteModal = $state(null)
  let somAtivo = $state(localStorage.getItem('cais_som') !== '0')

  function notificar(titulo, corpo) {
    try {
      if (typeof Notification === 'undefined' || !document.hidden) return
      if (Notification.permission === 'granted') {
        new Notification(titulo, { body: corpo })
      } else if (Notification.permission === 'default') {
        Notification.requestPermission().then((p) => {
          if (p === 'granted') new Notification(titulo, { body: corpo })
        })
      }
    } catch {}
  }

  function novoId() {
    return globalThis.crypto?.randomUUID?.() ?? String(Math.random()).slice(2)
  }

  function toast(texto, tipo = 'info') {
    const id = novoId()
    toasts = [...toasts, { id, texto: String(texto), tipo }]
    setTimeout(() => {
      toasts = toasts.filter((t) => t.id !== id)
    }, 4200)
  }

  async function carregarBase() {
    try {
      const [s, c, cv, d] = await Promise.all([
        api.status(),
        api.contatos(),
        api.conversas(),
        api.descobertos()
      ])
      status = s
      contatos = c
      conversas = cv
      descobertos = d
      if (!localStorage.getItem('cais_nome_definido')) {
        configAberta = true
      }
    } catch {
      // o backend pode ainda não estar pronto durante o polling
    }
  }

  async function abrirConversa(nome) {
    atual = nome
    digitando = false
    try {
      mensagens = await api.mensagens(nome)
      await api.marcarLido(nome)
      conversas = conversas.map((c) => (c.nome === nome ? { ...c, nao_lidas: 0 } : c))
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function novaConversa(nome) {
    const alvo = String(nome ?? '').trim()
    if (!alvo) return false
    try {
      const r = await api.conectar(alvo)
      if (!r.ok) {
        toast(r.mensagem || 'não consegui conectar', 'erro')
        return false
      }
      await carregarBase()
      await abrirConversa(r.nome || alvo)
      toast(`conectado a ${r.nome || alvo}`, 'ok')
      return true
    } catch (e) {
      toast(e, 'erro')
      return false
    }
  }

  async function conectarContato(nome) {
    try {
      const r = await api.conectar(nome)
      if (!r.ok) toast(r.mensagem || 'sem conexão', 'erro')
      else toast(`conectado a ${nome}`, 'ok')
      await carregarBase()
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function adicionarDescoberto(item) {
    try {
      await api.adicionarContato(item.nome, item.host, item.porta)
      await carregarBase()
      await novaConversa(item.nome)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function enviar(texto) {
    if (!atual) return false
    try {
      const m = await api.enviar(atual, texto)
      tocarSom('enviar')
      if (!mensagens.some((x) => x.id === m.id)) mensagens = [...mensagens, m]
      await carregarBase()
      return true
    } catch (e) {
      toast(e, 'erro')
      return false
    }
  }

  function avisarDigitando() {
    if (atual) api.digitar(atual).catch(() => {})
  }

  async function enviarArquivo(caminho) {
    if (!atual) {
      toast('abra uma conversa antes de enviar arquivos', 'erro')
      return
    }
    try {
      await api.enviarArquivo(atual, caminho)
      toast('arquivo colocado na fila de envio', 'ok')
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function aceitarArquivo(oferta) {
    try {
      await api.aceitarArquivo(oferta.contato, oferta.id)
      ofertas = ofertas.filter((o) => o.id !== oferta.id)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function recusarArquivo(oferta) {
    try {
      await api.recusarArquivo(oferta.contato, oferta.id)
      ofertas = ofertas.filter((o) => o.id !== oferta.id)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function abrirChamada(video) {
    if (!atual) {
      toast('abra uma conversa antes de ligar', 'erro')
      return
    }
    if (!contatoAtual?.online) {
      toast(`${atual} está offline — chamadas exigem a máquina conectada`, 'erro')
      return
    }

    chamadaRecebida = null
    chamadaComVideo = video
    chamadaAtiva = true

    try {
      await callModal?.iniciar(atual, video)
    } catch (e) {
      chamadaAtiva = false
      toast(e?.message || 'não consegui acessar microfone/câmera', 'erro')
    }
  }

  function fecharChamada() {
    chamadaAtiva = false
    chamadaRecebida = null
  }

  function aceitarChamada(video) {
    chamadaComVideo = video
    chamadaRecebida = null
    chamadaAtiva = true
  }

  onMount(() => {
    const cancelamentos = []
    let vivo = true

    ;(async () => {
      await carregarBase()

      cancelamentos.push(
        await listen('mensagem', async (e) => {
          if (!vivo) return
          if (e.payload?.direcao === 'recebida') {
            if (somAtivo) tocarSom('receber')
            notificar(
              `PontoLAN — ${e.payload?.contato || 'Nova mensagem'}`,
              e.payload?.texto || e.payload?.arquivo?.nome || 'Novo arquivo recebido'
            )
          }
          const { nome, mensagem } = e.payload
          if (nome === atual) {
            if (!mensagens.some((m) => m.id === mensagem.id)) {
              mensagens = [...mensagens, mensagem]
            }
            if (mensagem.direcao === 'recebida') api.marcarLido(nome).catch(() => {})
          }
          await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('status', (e) => {
          if (!vivo) return
          const { nome, id, status: novo } = e.payload
          if (nome === atual) {
            mensagens = mensagens.map((m) => (m.id === id ? { ...m, status: novo } : m))
          }
        })
      )

      cancelamentos.push(
        await listen('presenca', async () => {
          if (vivo) await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('digitando', (e) => {
          if (!vivo) return
          if (e.payload.nome === atual) {
            digitando = !!e.payload.on
            if (digitando) setTimeout(() => (digitando = false), 4000)
          }
        })
      )

      cancelamentos.push(await listen('contatos', () => vivo && carregarBase()))

      cancelamentos.push(
        await listen('descobertos', (e) => {
          if (vivo && Array.isArray(e.payload?.peers)) descobertos = e.payload.peers
        })
      )

      cancelamentos.push(
        await listen('alerta', (e) => {
          if (vivo) toast(e.payload?.mensagem || 'alerta de segurança', 'erro')
        })
      )

      cancelamentos.push(
        await listen('arquivo-oferta', (e) => {
          if (!vivo) return
          const o = e.payload
          if (!ofertas.some((x) => x.id === o.id)) ofertas = [...ofertas, o]
        })
      )

      cancelamentos.push(
        await listen('arquivo-progresso', (e) => {
          if (!vivo) return
          const p = e.payload
          progressos = { ...progressos, [p.id]: p }
        })
      )

      cancelamentos.push(
        await listen('arquivo-concluido', async (e) => {
          if (!vivo) return
          if (e.payload?.contato === atual) {
            try {
              mensagens = await api.mensagens(atual)
            } catch {
              // ignora
            }
          }
          await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('arquivo-erro', (e) => {
          if (vivo) toast(e.payload?.mensagem || 'falha no arquivo', 'erro')
        })
      )

      cancelamentos.push(
        await listen('remoto-sinal', (e) => {
          if (!vivo) return
          const { nome: quem, sinal } = e.payload || {}
          if (quem && sinal) {
            if (sinal.tipo === 'request') {
              if (somAtivo) tocarSom('receber')
              notificar('PontoLAN — Acesso remoto', `${quem} solicitou acesso remoto`)
            }
            remoteModal?.processarSinal(quem, sinal)
          }
        })
      )

      cancelamentos.push(
        await listen('chamada-sinal', (e) => {
          if (!vivo) return
          const { nome: quem, sinal } = e.payload || {}
          if (!quem || !sinal) return

          if (sinal.tipo === 'offer') {
            if (chamadaAtiva) {
              api.enviarSinalChamada(quem, { tipo: 'reject' }).catch(() => {})
              return
            }
            chamadaRecebida = { nome: quem, sdp: sinal.sdp, video: !!sinal.video }
            return
          }

          // ICE, answer, hangup e reject vão para o modal: ele enfileira os
          // candidatos até o peer existir em vez de descartá-los.
          callModal?.processarSinal(sinal, quem)
        })
      )

      const webview = getCurrentWebview()
      cancelamentos.push(
        await webview.onDragDropEvent((event) => {
          if (event.payload?.type !== 'drop') return
          const paths = event.payload?.paths || []
          if (!paths.length) return
          if (!atual) {
            toast('abra uma conversa antes de soltar arquivos', 'erro')
            return
          }
          paths.forEach((p) => enviarArquivo(p))
        })
      )
    })()

    const timer = setInterval(carregarBase, 5000)

    return () => {
      vivo = false
      clearInterval(timer)
      for (const cancelar of cancelamentos) {
        try {
          cancelar()
        } catch {
          // ignora
        }
      }
    }
  })

  const contatoAtual = $derived(
    conversas.find((c) => c.nome === atual) || contatos.find((c) => c.nome === atual) || null
  )

  const contatoChamada = $derived(chamadaRecebida?.nome || atual)
</script>

<div class="app">
  <NavRail
    {somAtivo}
    onAgenda={() => (agendaAberta = true)}
    onSom={() => {
      somAtivo = !somAtivo
      localStorage.setItem('cais_som', somAtivo ? '1' : '0')
      toast(somAtivo ? 'Som ativado' : 'Som silenciado')
    }}
    onAjustes={() => (configAberta = true)}
  />
  <Sidebar
    {status}
    {conversas}
    {descobertos}
    {atual}
    onabrir={abrirConversa}
    onnova={novaConversa}
    onagenda={() => (agendaAberta = true)}
    onconfig={() => (configAberta = true)}
    onadicionar={adicionarDescoberto}
  />

  <Chat
    nome={atual}
    contato={contatoAtual}
    {mensagens}
    {digitando}
    ofertas={ofertas.filter((o) => o.contato === atual)}
    {progressos}
    onenviar={enviar}
    ondigitar={avisarDigitando}
    onaceitar={aceitarArquivo}
    onrecusar={recusarArquivo}
    onarquivo={enviarArquivo}
    onconectar={conectarContato}
    onvoz={() => abrirChamada(false)}
    onvideo={() => abrirChamada(true)}
    onremoto={() => remoteModal?.solicitar(atual)}
  />

  <RemoteModal
    bind:this={remoteModal}
    contato={atual}
    onAviso={(msg) => toast(msg)}
    onErro={(msg) => toast(msg, 'erro')}
  />

  <CallModal
    bind:this={callModal}
    contato={contatoChamada}
    {chamadaAtiva}
    {chamadaRecebida}
    comVideo={chamadaComVideo}
    onEncerrar={fecharChamada}
    onAtendida={aceitarChamada}
    onErro={(m) => toast(m, 'erro')}
    onAviso={(m) => toast(m, 'info')}
  />
</div>

<Agenda
  aberto={agendaAberta}
  {contatos}
  onfechar={() => (agendaAberta = false)}
  onatualizar={carregarBase}
  {toast}
/>

<Settings
  aberto={configAberta}
  {status}
  onfechar={() => {
    localStorage.setItem('cais_nome_definido', '1')
    configAberta = false
  }}
  onatualizar={() => {
    localStorage.setItem('cais_nome_definido', '1')
    configAberta = false
    carregarBase()
  }}
  {toast}
/>

<div class="toasts" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class="toast {t.tipo}">{t.texto}</div>
  {/each}
</div>
