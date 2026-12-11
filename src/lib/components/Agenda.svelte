<script>
  import { open } from '@tauri-apps/plugin-dialog'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    contatos = [],
    onfechar = () => {},
    onatualizar = async () => {},
    toast = () => {}
  } = $props()

  const PORTA_PADRAO = 47800

  let nome = $state('')
  let host = $state('')
  let porta = $state(String(PORTA_PADRAO))
  let mac = $state('')
  let editando = $state(null)
  let salvando = $state(false)
  let testando = $state(null)
  let acordando = $state(null)
  let diagnostico = $state({})

  function limpar() {
    nome = ''
    host = ''
    porta = String(PORTA_PADRAO)
    mac = ''
    editando = null
  }

  function editar(c) {
    editando = c.nome
    nome = c.nome
    host = c.host
    porta = String(c.porta ?? PORTA_PADRAO)
    mac = c.mac || ''
  }

  function valido() {
    return nome.trim() && host.trim() && Number(porta) > 0 && Number(porta) < 65536
  }

  async function salvar(e) {
    e?.preventDefault()
    if (!valido() || salvando) return
    salvando = true
    try {
      const n = nome.trim()
      const h = host.trim()
      const p = Number(porta)
      if (editando) await api.atualizarContato(n, h, p)
      else await api.adicionarContato(n, h, p)
      // O MAC fica em comando separado para não invalidar a agenda antiga.
      await api.definirMac(n, mac.trim())
      toast(editando ? `contato ${n} atualizado` : `contato ${n} adicionado`, 'ok')
      limpar()
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    } finally {
      salvando = false
    }
  }

  async function remover(c) {
    try {
      await api.removerContato(c.nome)
      if (editando === c.nome) limpar()
      toast(`contato ${c.nome} removido`, 'ok')
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    }
  }

  async function testar(c) {
    testando = c.nome
    try {
      const r = await api.diagnostico(c.nome)
      diagnostico = { ...diagnostico, [c.nome]: r }
      toast(r.ok ? `${c.nome} respondeu` : `${c.nome}: ${r.mensagem}`, r.ok ? 'ok' : 'erro')
    } catch (err) {
      toast(err, 'erro')
    } finally {
      testando = null
    }
  }

  async function ligar(c) {
    acordando = c.nome
    try {
      await api.ligarMaquina(c.nome)
      toast(`pacote mágico enviado para ${c.nome} — aguarde alguns segundos`, 'ok')
    } catch (err) {
      toast(err, 'erro')
    } finally {
      acordando = null
    }
  }

  async function exportar() {
    try {
      const r = await api.exportarContatos()
      toast(`agenda salva em ${r.caminho}`, 'ok')
    } catch (err) {
      toast(err, 'erro')
    }
  }

  async function importar() {
    try {
      const caminho = await open({
        multiple: false,
        title: 'Importar agenda',
        filters: [{ name: 'Agenda JSON', extensions: ['json'] }]
      })
      if (!caminho) return
      const r = await api.importarContatos(caminho)
      toast(`${r.importados} contato(s) importado(s)`, 'ok')
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    }
  }
</script>

<Modal titulo="Agenda de computadores" {aberto} {onfechar} largura="640px">
  <div class="agenda-lista">
    {#each contatos as c (c.nome)}
      <div class="agenda-item">
        <span class="dot" class:online={!!c.online}></span>
        <div class="info">
          <strong>{c.nome}</strong>
          <span>{c.host}:{c.porta}{c.mac ? ` · MAC ${c.mac}` : ''}</span>
        </div>
        {#if diagnostico[c.nome]}
          <span class="tag" class:ok={diagnostico[c.nome].ok} class:erro={!diagnostico[c.nome].ok}>
            {diagnostico[c.nome].ok ? `${diagnostico[c.nome].latencia_ms} ms` : 'sem resposta'}
          </span>
        {/if}
        <button class="btn-ghost" onclick={() => testar(c)} disabled={testando === c.nome}>
          {testando === c.nome ? '…' : 'Testar'}
        </button>
        <button
          class="btn-ghost"
          onclick={() => ligar(c)}
          disabled={!c.mac || acordando === c.nome}
          title={c.mac ? 'Enviar Wake-on-LAN' : 'Cadastre o MAC para ligar remotamente'}
        >
          {acordando === c.nome ? '…' : 'Ligar'}
        </button>
        <button class="btn-ghost" onclick={() => editar(c)}>Editar</button>
        <button class="btn-ghost perigo" onclick={() => remover(c)}>Remover</button>
      </div>
    {:else}
      <p class="muted">Nenhum computador cadastrado ainda.</p>
    {/each}
  </div>

  <form onsubmit={salvar}>
    <div class="campo">
      <label for="agenda-nome">Nome do computador</label>
      <input
        id="agenda-nome"
        bind:value={nome}
        placeholder="farmacia"
        autocomplete="off"
        spellcheck="false"
      />
    </div>
    <div class="linha">
      <div class="campo">
        <label for="agenda-host">Endereço IP</label>
        <input
          id="agenda-host"
          bind:value={host}
          placeholder="192.168.1.66"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <div class="campo">
        <label for="agenda-porta">Porta</label>
        <input id="agenda-porta" bind:value={porta} inputmode="numeric" />
      </div>
    </div>
    <div class="campo">
      <label for="agenda-mac">MAC da placa de rede (opcional, para ligar a máquina)</label>
      <input
        id="agenda-mac"
        bind:value={mac}
        placeholder="AA:BB:CC:DD:EE:FF"
        autocomplete="off"
        spellcheck="false"
      />
    </div>
    <button class="btn primario" type="submit" disabled={!valido() || salvando}>
      {editando ? 'Salvar alterações' : 'Adicionar à agenda'}
    </button>
    {#if editando}
      <button class="btn" type="button" onclick={limpar}>Cancelar edição</button>
    {/if}
  </form>

  <p class="muted" style="margin-top:14px">
    Todos os computadores usam a mesma porta (padrão 47800). Só quem recebe precisa dela
    liberada no firewall. O MAC permite ligar a máquina pela rede (Wake-on-LAN), mas ele
    também precisa estar habilitado na BIOS e na placa de rede do outro computador.
  </p>

  {#snippet rodape()}
    <button class="btn" onclick={importar}>Importar JSON</button>
    <button class="btn" onclick={exportar}>Exportar agenda</button>
    <button class="btn primario" onclick={onfechar}>Fechar</button>
  {/snippet}
</Modal>
