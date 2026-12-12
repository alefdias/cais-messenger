<script>
  import Modal from './Modal.svelte'

  let {
    aberto = false,
    descobertos = [],
    onfechar = () => {},
    onadicionar = async () => {},
    onnova = async () => {},
    onatualizar = async () => {}
  } = $props()

  let alvoManual = $state('')
  let adicionando = $state(false)

  async function conectarManual(e) {
    e?.preventDefault()
    const nome = alvoManual.trim()
    if (!nome || adicionando) return
    adicionando = true
    try {
      const ok = await onnova(nome)
      if (ok) {
        alvoManual = ''
        onfechar()
      }
    } finally {
      adicionando = false
    }
  }
</script>

<Modal {aberto} titulo="🌐 Descobrir na Rede (Adicionar Amigos)" {onfechar}>
  <div class="desc-wrap">
    <div class="desc-head">
      <span class="muted">Computadores encontrados automaticamente na sua rede local:</span>
      <button type="button" class="btn-ghost" onclick={onatualizar}>🔄 Procurar</button>
    </div>

    {#if descobertos.length > 0}
      <div class="desc-list">
        {#each descobertos as d (d.nome)}
          <div class="desc-item">
            <div>
              <strong>{d.nome}</strong>
              <small>{d.host}:{d.porta}</small>
            </div>
            <button
              type="button"
              class="btn"
              onclick={async () => {
                await onadicionar(d)
                onfechar()
              }}
            >
              + Adicionar amigo
            </button>
          </div>
        {/each}
      </div>
    {:else}
      <div class="desc-empty">
        Nenhum computador novo encontrado agora. Verifique se o PontoLAN está aberto nas outras máquinas.
      </div>
    {/if}

    <hr style="border:none;border-top:1px solid var(--border);margin:6px 0" />

    <form class="desc-manual" onsubmit={conectarManual}>
      <span class="muted">Ou adicione manualmente pelo nome ou IP:</span>
      <div style="display:flex;gap:8px;margin-top:6px">
        <input
          bind:value={alvoManual}
          placeholder="ex.: cozinha ou 192.168.1.70"
          autocomplete="off"
          spellcheck="false"
        />
        <button type="submit" class="btn" disabled={adicionando || !alvoManual.trim()}>
          {adicionando ? '...' : 'Adicionar'}
        </button>
      </div>
    </form>
  </div>
</Modal>

<style>
  .desc-wrap {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .desc-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
  }
  .desc-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 240px;
    overflow-y: auto;
  }
  .desc-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
  }
  .desc-item strong {
    display: block;
    font-size: 14px;
  }
  .desc-item small {
    color: var(--muted);
    font-size: 12px;
  }
  .desc-empty {
    padding: 16px;
    text-align: center;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 13px;
  }
  .desc-manual input {
    flex: 1;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
  }
</style>
