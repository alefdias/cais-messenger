<script>
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    contatos = [],
    onfechar = () => {},
    onenviado = () => {},
    toast = () => {}
  } = $props()

  let texto = $state('')
  let selecionados = $state([])
  let enviando = $state(false)

  $effect(() => {
    if (aberto) {
      selecionados = contatos.filter((c) => c.online).map((c) => c.nome)
      if (selecionados.length === 0) {
        selecionados = contatos.map((c) => c.nome)
      }
    }
  })

  function alternar(nome) {
    if (selecionados.includes(nome)) {
      selecionados = selecionados.filter((n) => n !== nome)
    } else {
      selecionados = [...selecionados, nome]
    }
  }

  async function enviar(e) {
    e?.preventDefault()
    const msg = texto.trim()
    if (!msg || selecionados.length === 0 || enviando) return
    enviando = true
    let ok = 0
    const corpo = `📢 [AVISO GERAL]\n${msg}`
    for (const alvo of selecionados) {
      try {
        await api.enviar(alvo, corpo)
        ok += 1
      } catch {}
    }
    enviando = false
    texto = ''
    toast(`Aviso enviado para ${ok} computador(es)`, 'ok')
    onenviado()
    onfechar()
  }
</script>

<Modal {aberto} titulo="Aviso Geral (Broadcast)" {onfechar}>
  <form class="bc-form" onsubmit={enviar}>
    <p class="muted" style="margin:0">
      Envie um comunicado para vários computadores da rede local de uma vez.
    </p>

    <textarea
      bind:value={texto}
      rows="3"
      placeholder="Digite o aviso para a equipe..."
      required
      style="width:100%;padding:10px;border-radius:8px;border:1px solid var(--border);background:var(--bg);color:var(--text);resize:vertical"
    ></textarea>

    <div class="bc-list">
      {#each contatos as c (c.nome)}
        <label class="bc-item">
          <input
            type="checkbox"
            checked={selecionados.includes(c.nome)}
            onchange={() => alternar(c.nome)}
          />
          <span>{c.nome}</span>
          <small style="margin-left:auto;color:{c.online ? '#0dbd8b' : '#94a3b8'}">
            {c.online ? 'online' : 'offline (fila)'}
          </small>
        </label>
      {/each}
    </div>

    <div style="display:flex;justify-content:flex-end;gap:8px">
      <button type="button" class="btn-ghost" onclick={onfechar}>Cancelar</button>
      <button
        type="submit"
        class="btn"
        disabled={enviando || !texto.trim() || selecionados.length === 0}
      >
        {enviando ? 'Enviando...' : `Enviar para ${selecionados.length}`}
      </button>
    </div>
  </form>
</Modal>

<style>
  .bc-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .bc-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 180px;
    overflow-y: auto;
  }
  .bc-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    font-size: 13px;
  }
</style>
