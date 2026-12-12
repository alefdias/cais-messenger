<script>
  let {
    aba = 'chats',
    somAtivo = true,
    perdidas = 0,
    onAba = () => {},
    onDescobrir = () => {},
    onAgenda = () => {},
    onGrupo = () => {},
    onSalas = () => {},
    onBroadcast = () => {},
    onNotas = () => {},
    onChamadas = () => {},
    onBusca = () => {},
    onSom = () => {},
    onAjustes = () => {}
  } = $props()
</script>

<nav class="rail" aria-label="Menu principal">
  <div class="rail-top">
    <button
      class="rail-btn"
      class:ativo={aba === 'chats'}
      onclick={() => onAba('chats')}
      title="Todas as conversas"
      aria-label="Todas as conversas"
    >
      🏠
    </button>
    <button
      class="rail-btn"
      onclick={onDescobrir}
      title="Descobrir computadores na rede (Adicionar amigos)"
      aria-label="Descobrir na rede"
    >
      🌐
    </button>
    <button
      class="rail-btn"
      onclick={onBusca}
      title="Buscar no histórico (Ctrl+K)"
      aria-label="Buscar no histórico"
    >
      🔎
    </button>
    <button
      class="rail-btn"
      onclick={onChamadas}
      title="Histórico de chamadas"
      aria-label={perdidas ? `Histórico de chamadas — ${perdidas} não atendida(s)` : 'Histórico de chamadas'}
    >
      📞
      {#if perdidas > 0}
        <span class="badge">{perdidas > 9 ? '9+' : perdidas}</span>
      {/if}
    </button>
    <button
      class="rail-btn"
      onclick={onAgenda}
      title="Agenda de IPs"
      aria-label="Agenda de IPs"
    >
      📒
    </button>
    <button
      class="rail-btn"
      onclick={onSalas}
      title="Grupos de chat (Salas)"
      aria-label="Grupos de chat"
    >
      #️⃣
    </button>
    <button
      class="rail-btn"
      onclick={onGrupo}
      title="Chamada de vídeo em grupo"
      aria-label="Chamada de vídeo em grupo"
    >
      👥
    </button>
    <button
      class="rail-btn"
      onclick={onBroadcast}
      title="Aviso geral (Broadcast)"
      aria-label="Aviso geral"
    >
      📢
    </button>
    <button
      class="rail-btn"
      onclick={onNotas}
      title="Notas salvas e lembretes"
      aria-label="Notas salvas e lembretes"
    >
      📝
    </button>
  </div>

  <div class="rail-bottom">
    <button
      class="rail-btn"
      onclick={onSom}
      title={somAtivo ? 'Silenciar notificações' : 'Ativar som'}
      aria-label="Alternar som"
    >
      {somAtivo ? '🔊' : '🔇'}
    </button>
    <button
      class="rail-btn"
      onclick={onAjustes}
      title="Ajustes do sistema"
      aria-label="Ajustes do sistema"
    >
      ⚙️
    </button>
  </div>
</nav>

<style>
  .rail {
    width: 54px;
    background: #f1f5f9;
    border-right: 1px solid #e2e8f0;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    padding: 12px 0;
    flex-shrink: 0;
  }
  .rail-top,
  .rail-bottom {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .rail-btn {
    width: 38px;
    height: 38px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    cursor: pointer;
    font-size: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s, border-color 0.15s;
  }
  .rail-btn:hover {
    background: #e2e8f0;
  }
  .rail-btn {
    position: relative;
  }
  .badge {
    position: absolute;
    top: -3px;
    right: -3px;
    min-width: 15px;
    height: 15px;
    padding: 0 4px;
    border-radius: 999px;
    background: #dc2626;
    color: #fff;
    font-size: 9px;
    font-weight: 700;
    line-height: 15px;
    text-align: center;
  }
  .rail-btn.ativo {
    background: #ffffff;
    border-color: var(--accent);
    box-shadow: 0 2px 6px rgba(15, 23, 42, 0.06);
  }
</style>

