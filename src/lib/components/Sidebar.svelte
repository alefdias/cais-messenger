<script>
  import { hora, iniciais } from "../format.js";

  let {
    status = null,
    conversas = [],
    descobertos = [],
    atual = null,
    avatares = {},
    onabrir = () => {},
    onnova = () => {},
    onagenda = () => {},
    onconfig = () => {},
    onadicionar = () => {},
    ondescobrir = () => {},
  } = $props();

  let alvo = $state("");
  let buscando = $state(false);
  let meuStatus = $state(
    localStorage.getItem("pontolan_status") || "disponivel",
  );
  let favoritos = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem("pontolan_favoritos") || "[]");
      } catch {
        return [];
      }
    })(),
  );
  let meuAvatar = $state(localStorage.getItem("pontolan_avatar") || "");

  $effect(() => {
    const atualizar = () => {
      meuAvatar = localStorage.getItem("pontolan_avatar") || "";
    };
    window.addEventListener("pontolan-avatar", atualizar);
    return () => window.removeEventListener("pontolan-avatar", atualizar);
  });

  function alternarFavorito(e, nome) {
    e.stopPropagation();
    const novo = favoritos.includes(nome)
      ? favoritos.filter((n) => n !== nome)
      : [...favoritos, nome];
    favoritos = novo;
    localStorage.setItem("pontolan_favoritos", JSON.stringify(novo));
  }

  const coresStatus = {
    disponivel: "#0dbd8b",
    ocupado: "#dc2626",
    ausente: "#d97706",
  };

  function mudarStatus(e) {
    meuStatus = e.target.value;
    localStorage.setItem("pontolan_status", meuStatus);
  }
  let filtro = $state("");

  const visiveis = $derived(
    filtro.trim()
      ? conversas.filter((c) =>
          c.nome.toLowerCase().includes(filtro.trim().toLowerCase()),
        )
      : conversas,
  );

  const nomeSelf = $derived(status?.nome || "esta máquina");
  const fingerprint = $derived(status?.fingerprint || "");
  const fpCurto = $derived(
    fingerprint ? fingerprint.slice(0, 12) : "sem identidade",
  );

  async function abrirNova(e) {
    e?.preventDefault();
    const nome = alvo.trim();
    if (!nome || buscando) return;
    buscando = true;
    try {
      const ok = await onnova(nome);
      if (ok) alvo = "";
    } finally {
      buscando = false;
    }
  }

  function previa(c) {
    if (c.previa) return c.previa;
    return c.online ? "online — pronto para conversar" : "offline";
  }
</script>

<aside class="sidebar">
  <div class="brand">
    <div class="brand-logo" aria-hidden="true">
      <svg
        viewBox="0 0 64 64"
        width="26"
        height="26"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <path
          d="M14 12h36a8 8 0 0 1 8 8v20a8 8 0 0 1-8 8H26l-10 8v-8a8 8 0 0 1-8-8V20a8 8 0 0 1 8-8Z"
          fill="var(--accent)"
        />
        <line
          x1="23"
          y1="30"
          x2="41"
          y2="30"
          stroke="#ffffff"
          stroke-width="3.5"
          stroke-linecap="round"
        />
        <circle cx="23" cy="30" r="4.8" fill="#ffffff" />
        <circle cx="41" cy="30" r="4.8" fill="#ffffff" />
      </svg>
    </div>
    <div class="brand-text">
      <h1 style="color:var(--accent)">PontoLAN</h1>
      <span>rede local p2p</span>
    </div>
  </div>

  <div class="self">
    <button
      type="button"
      class="avatar"
      onclick={onconfig}
      title="Clique para escolher ou tirar foto de perfil"
      aria-label="Alterar foto de perfil"
      style="overflow:hidden;padding:0;border:none;cursor:pointer;position:relative"
    >
      {#if meuAvatar}
        <img
          src={meuAvatar}
          alt={nomeSelf}
          style="width:100%;height:100%;object-fit:cover;display:block"
        />
      {:else}
        {iniciais(nomeSelf)}
      {/if}
    </button>
    <div class="self-info">
      <span class="self-nome">{nomeSelf}</span>
      <span
        class="self-fp"
        title={fingerprint || "identidade ainda não carregada"}
      >
        {fpCurto}
      </span>
      <select
        value={meuStatus}
        onchange={mudarStatus}
        aria-label="Status do setor"
        style="margin-top:4px;font-size:11px;padding:2px 6px;border-radius:6px;border:1px solid var(--border);background:var(--bg);color:var(--text);width:fit-content"
      >
        <option value="disponivel">Disponível</option>
        <option value="ocupado">Ocupado</option>
        <option value="ausente">Ausente</option>
      </select>
    </div>
    <span
      class="dot"
      style={`background:${coresStatus[meuStatus] || "#0dbd8b"}`}
      title={`Status: ${meuStatus}`}
    ></span>
  </div>

  <div class="novo">
    <input
      bind:value={filtro}
      placeholder="🔍 Buscar conversa ou amigo..."
      aria-label="Buscar conversas"
      autocomplete="off"
      spellcheck="false"
    />
    <button
      type="button"
      onclick={ondescobrir}
      title="Procurar computadores na rede e adicionar amigo"
    >
      + Rede
    </button>
  </div>

  {#if descobertos.length > 0}
    <div class="secao">
      <span>na rede</span>
      <span class="badge">{descobertos.length}</span>
    </div>
    <ul class="descobertos">
      {#each descobertos as d (d.nome + d.host)}
        <li class="desc-item">
          <div class="info">
            <strong>{d.nome}</strong>
            <span>{d.host}:{d.porta}</span>
          </div>
          <button class="desc-add" onclick={() => onadicionar(d)}>usar</button>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="secao">
    <span>conversas</span>
    {#if conversas.length}
      <span class="badge">{conversas.length}</span>
    {/if}
  </div>

  {#if conversas.length > 6}
    <input
      class="filtro"
      bind:value={filtro}
      placeholder="filtrar por nome…"
      aria-label="Filtrar conversas por nome"
      autocomplete="off"
      spellcheck="false"
    />
  {/if}

  <ul class="lista">
    {#each [...visiveis].sort((a, b) => Number(favoritos.includes(b.nome)) - Number(favoritos.includes(a.nome))) as c (c.nome)}
      <li style="position:relative">
        <button
          class="conv"
          class:active={c.nome === atual}
          onclick={() => onabrir(c.nome)}
          ondragover={(e) => {
            e.preventDefault()
            if (c.nome !== atual) onabrir(c.nome)
          }}
        >
          <div class="conv-avatar">
            <div class="avatar" style="overflow:hidden;padding:0">
              {#if avatares[c.nome]}
                <img
                  src={avatares[c.nome]}
                  alt={c.nome}
                  style="width:100%;height:100%;object-fit:cover;display:block"
                />
              {:else}
                {iniciais(c.nome)}
              {/if}
            </div>
            <span class="dot" class:online={!!c.online}></span>
          </div>
          <div class="conv-body">
            <div class="conv-top">
              <span class="conv-nome">{c.nome}</span>
              <span class="conv-hora">{c.ts ? hora(c.ts) : ""}</span>
            </div>
            <span class="conv-prev">{previa(c)}</span>
          </div>
          {#if c.nao_lidas > 0}
            <span class="unread">{c.nao_lidas > 99 ? "99+" : c.nao_lidas}</span>
          {/if}
        </button>
        <button
          type="button"
          onclick={(e) => alternarFavorito(e, c.nome)}
          title={favoritos.includes(c.nome) ? 'Remover dos favoritos' : 'Favoritar no topo'}
          style="position:absolute;right:8px;top:50%;transform:translateY(-50%);border:none;background:transparent;cursor:pointer;font-size:13px;opacity:{favoritos.includes(c.nome) ? 1 : 0.35}"
        >
          {favoritos.includes(c.nome) ? '⭐' : '☆'}
        </button>
      </li>
    {:else}
      <li class="desc-item">
        <div class="info">
          <strong>
            {filtro.trim() ? "nada encontrado" : "nenhuma conversa"}
          </strong>
          <span>
            {filtro.trim()
              ? `nenhum nome com “${filtro.trim()}”`
              : "digite o nome de uma máquina acima"}
          </span>
        </div>
      </li>
    {/each}
  </ul>

  <div class="sidebar-foot">
    <button class="btn-ghost" onclick={onagenda}>Agenda</button>
    <button class="btn-ghost" onclick={onconfig}>Ajustes</button>
  </div>
</aside>
