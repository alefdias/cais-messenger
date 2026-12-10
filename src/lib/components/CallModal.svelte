<script>
  import { onDestroy } from 'svelte'
  import { api } from '../api.js'

  let {
    contato = null,
    chamadaAtiva = false,
    chamadaRecebida = null,
    comVideo = true,
    onEncerrar,
    onAtendida
  } = $props()

  let pc = null
  let streamLocal = $state(null)
  let streamRemoto = $state(null)
  let videoLocalEl = $state(null)
  let videoRemotoEl = $state(null)
  let mudo = $state(false)
  let cameraOff = $state(false)
  let status = $state('Conectando...')
  let icePendentes = []

  $effect(() => {
    if (videoLocalEl && streamLocal) {
      videoLocalEl.srcObject = streamLocal
    }
  })

  $effect(() => {
    if (videoRemotoEl && streamRemoto) {
      videoRemotoEl.srcObject = streamRemoto
    }
  })

  export async function iniciar(alvo, video = true) {
    status = 'Chamando...'
    await prepararPeer(alvo, video)
    const offer = await pc.createOffer()
    await pc.setLocalDescription(offer)
    await api.enviarSinalChamada(alvo, {
      tipo: 'offer',
      sdp: offer.sdp,
      video
    })
  }

  export async function aceitar(alvo, offerSdp, video = true) {
    status = 'Conectando...'
    await prepararPeer(alvo, video)
    await pc.setRemoteDescription({ type: 'offer', sdp: offerSdp })
    const answer = await pc.createAnswer()
    await pc.setLocalDescription(answer)
    await api.enviarSinalChamada(alvo, {
      tipo: 'answer',
      sdp: answer.sdp
    })
    status = 'Em chamada (LAN)'
    onAtendida?.(video)
    await drenarIce()
  }

  export async function processarSinal(sinal) {
    if (!pc) return
    if (sinal.tipo === 'answer') {
      await pc.setRemoteDescription({ type: 'answer', sdp: sinal.sdp })
      status = 'Em chamada (LAN)'
      await drenarIce()
    } else if (sinal.tipo === 'ice' && sinal.candidate) {
      if (!pc.remoteDescription) {
        icePendentes.push(sinal.candidate)
        return
      }
      try {
        await pc.addIceCandidate(sinal.candidate)
      } catch {
        // ignora candidato duplicado/tardio
      }
    } else if (sinal.tipo === 'hangup' || sinal.tipo === 'reject') {
      limpar()
      onEncerrar?.()
    }
  }

  async function drenarIce() {
    if (!pc) return
    const fila = icePendentes
    icePendentes = []
    for (const candidato of fila) {
      try {
        await pc.addIceCandidate(candidato)
      } catch {
        // candidato obsoleto
      }
    }
  }

  async function prepararPeer(alvo, video) {
    limpar()
    streamLocal = await navigator.mediaDevices.getUserMedia({
      audio: true,
      video: video ? { width: { ideal: 1280 }, height: { ideal: 720 } } : false
    })

    // Intranet P2P direto: sem STUN/TURN para latência mínima
    pc = new RTCPeerConnection({ iceServers: [] })

    streamLocal.getTracks().forEach((track) => {
      pc.addTrack(track, streamLocal)
    })

    pc.ontrack = (ev) => {
      if (ev.streams && ev.streams[0]) {
        streamRemoto = ev.streams[0]
        status = 'Em chamada (LAN)'
      }
    }

    pc.onicecandidate = (ev) => {
      if (ev.candidate) {
        api.enviarSinalChamada(alvo, {
          tipo: 'ice',
          candidate: ev.candidate.toJSON()
        })
      }
    }

    pc.onconnectionstatechange = () => {
      if (pc?.connectionState === 'disconnected' || pc?.connectionState === 'failed') {
        encerrar()
      }
    }
  }

  function alternarMudo() {
    if (!streamLocal) return
    mudo = !mudo
    streamLocal.getAudioTracks().forEach((t) => (t.enabled = !mudo))
  }

  function alternarCamera() {
    if (!streamLocal) return
    cameraOff = !cameraOff
    streamLocal.getVideoTracks().forEach((t) => (t.enabled = !cameraOff))
  }

  export function encerrar() {
    if (contato) {
      api.enviarSinalChamada(contato, { tipo: 'hangup' }).catch(() => {})
    }
    limpar()
    onEncerrar?.()
  }

  function recusar() {
    if (chamadaRecebida?.nome) {
      api.enviarSinalChamada(chamadaRecebida.nome, { tipo: 'reject' }).catch(() => {})
    }
    limpar()
    onEncerrar?.()
  }

  function limpar() {
    if (streamLocal) {
      streamLocal.getTracks().forEach((t) => t.stop())
      streamLocal = null
    }
    streamRemoto = null
    icePendentes = []
    if (pc) {
      pc.close()
      pc = null
    }
    mudo = false
    cameraOff = false
  }

  function aoTecla(e) {
    if (e.key !== 'Escape') return
    if (chamadaRecebida) recusar()
    else if (chamadaAtiva) encerrar()
  }

  onDestroy(() => limpar())
</script>

<svelte:window onkeydown={aoTecla} />

{#if chamadaRecebida}
  <div class="call-overlay">
    <div
      class="call-card"
      role="dialog"
      aria-modal="true"
      aria-label={`Chamada recebida de ${chamadaRecebida.nome}`}
    >
      <div class="call-title">Chamada recebida</div>
      <div class="call-peer">{chamadaRecebida.nome}</div>
      <div class="call-sub">
        {chamadaRecebida.video ? 'Chamada de vídeo (LAN)' : 'Chamada de voz (LAN)'}
      </div>
      <div class="call-actions">
        <button
          class="btn-accept"
          onclick={() => aceitar(chamadaRecebida.nome, chamadaRecebida.sdp, chamadaRecebida.video)}
        >
          Atender
        </button>
        <button class="btn-hangup" onclick={recusar}>Recusar</button>
      </div>
    </div>
  </div>
{:else if chamadaAtiva}
  <div class="call-overlay">
    <div
      class="call-stage"
      role="dialog"
      aria-modal="true"
      aria-label={`Chamada com ${contato}`}
    >
      <div class="call-header">
        <span>{contato}</span>
        <span class="call-status">{status}</span>
      </div>

      <div class="video-grid">
        <video bind:this={videoRemotoEl} autoplay playsinline class="video-remote"></video>
        {#if comVideo}
          <video bind:this={videoLocalEl} autoplay playsinline muted class="video-local"></video>
        {/if}
      </div>

      <div class="call-actions">
        <button class="btn-ctrl" onclick={alternarMudo}>
          {mudo ? 'Ativar mic' : 'Silenciar'}
        </button>
        {#if comVideo}
          <button class="btn-ctrl" onclick={alternarCamera}>
            {cameraOff ? 'Ligar câmera' : 'Desligar câmera'}
          </button>
        {/if}
        <button class="btn-hangup" onclick={encerrar}>Encerrar</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .call-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 999;
  }
  .call-card,
  .call-stage {
    background: #ffffff;
    border: 1px solid #d9e1eb;
    border-radius: 12px;
    padding: 20px;
    color: #111827;
  }
  .call-card {
    width: 340px;
    text-align: center;
  }
  .call-stage {
    width: min(860px, 92vw);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .call-header {
    display: flex;
    justify-content: space-between;
    font-weight: 600;
  }
  .call-status {
    color: #0dbd8b;
    font-size: 0.9rem;
  }
  .call-title {
    color: #9aa8b8;
    font-size: 0.9rem;
  }
  .call-peer {
    font-size: 1.4rem;
    font-weight: 700;
    margin: 8px 0 4px;
  }
  .call-sub {
    color: #9aa8b8;
    margin-bottom: 16px;
  }
  .video-grid {
    position: relative;
    background: #0b0f14;
    border-radius: 8px;
    overflow: hidden;
    aspect-ratio: 16 / 9;
  }
  .video-remote {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .video-local {
    position: absolute;
    right: 12px;
    bottom: 12px;
    width: 180px;
    border-radius: 8px;
    border: 2px solid #0dbd8b;
    background: #171e28;
  }
  .call-actions {
    display: flex;
    justify-content: center;
    gap: 10px;
  }
  button {
    border: none;
    border-radius: 8px;
    padding: 10px 16px;
    min-height: 32px;
    font-weight: 600;
    cursor: pointer;
    color: #f3f6fa;
  }
  .btn-accept {
    background: #0dbd8b;
    color: #0b0f14;
  }
  .btn-ctrl {
    background: #1e2733;
  }
  .btn-hangup {
    background: #e5534b;
  }
</style>

