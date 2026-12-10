# Cais Messenger

Chat **ponto a ponto** para a rede local. Sem conta, sem senha, sem servidor e sem nuvem:
os computadores conversam **direto entre si**, pela porta **47800/TCP**.

Feito para redes cabeadas com IP fixo — farmácia, oficina, cozinha, escritório — onde
todo mundo só precisa falar com as máquinas do lado.

- Mensagens de texto com histórico local
- Envio de arquivos com verificação **SHA-256** e barra de progresso
- Chamadas de **voz e vídeo** P2P na LAN (WebRTC direto, sem STUN/TURN)
- Agenda local de computadores por nome (`farmacia`, `manutencao`, `cozinha`)
- Descoberta automática por mDNS (conveniência; a agenda é o caminho principal)
- Interface em português, tema escuro, acento verde `#0dbd8b`

## Como funciona

| Item | Valor |
| --- | --- |
| Protocolo | WebSocket sobre TCP |
| Porta | `47800/TCP` (fixa) |
| Descoberta | agenda de IPs + mDNS `_cais._tcp.local.` |
| Identidade | Ed25519 (fingerprint por máquina, confiança TOFU) |
| Sessão | X25519 efêmero + HKDF-SHA256 |
| Cifra | ChaCha20-Poly1305, nonce novo a cada frame |
| Banco | SQLite local (`rusqlite`, WAL) |
| Chamadas | WebRTC direto, candidatos de host apenas |

Nada sai da rede local. Não existe relay, servidor de sinalização nem telemetria.

## Requisitos

- Windows 10/11 64 bits (alvo principal) ou Linux com WebKitGTK (desenvolvimento)
- Rede local cabeada, com as máquinas na mesma sub-rede
- Porta `47800/TCP` liberada em **cada** máquina
- Relógios das máquinas com diferença menor que **10 minutos**

## Instalação no Windows

1. Rode `Cais-Messenger-Setup-0.2.0.exe`.
2. O instalador copia o app para `Arquivos de Programas\Cais Messenger`, cria atalhos e
   libera a porta `47800/TCP` e o executável no firewall — **apenas** para redes
   privadas e de domínio.
3. Abra o app em cada máquina, uma vez, para gerar a identidade local.

Repita em todas as máquinas. Não há servidor para configurar.

## Liberar a porta manualmente no Windows

Se o instalador não puder mexer no firewall (política de domínio, por exemplo), rode em
um PowerShell **como administrador**:

```powershell
netsh advfirewall firewall add rule name="Cais Messenger" dir=in action=allow protocol=TCP localport=47800 profile=domain,private
netsh advfirewall firewall add rule name="Cais Messenger (app)" dir=in action=allow program="C:\Program Files\Cais Messenger\cais-messenger.exe" enable=yes profile=domain,private
```

Para remover:

```powershell
netsh advfirewall firewall delete rule name="Cais Messenger"
netsh advfirewall firewall delete rule name="Cais Messenger (app)"
```

## Liberar a porta no Linux

```bash
npm run firewall        # ou: bash scripts/firewall.sh
```

O script detecta `ufw` ou `firewalld`, pede `sudo` e abre apenas a porta `47800/TCP`
na zona/regra padrão. Veja o conteúdo em [`scripts/firewall.sh`](scripts/firewall.sh).

## Uso

1. Abra **Agenda** e cadastre as máquinas: nome + IP.
   Exemplo: `farmacia` → `192.168.1.66`.
2. Clique no computador na lista lateral para conectar.
3. Escreva e envie. Se o outro lado estiver offline, a mensagem fica **pendente** e é
   entregue quando ele voltar.
4. Arraste um arquivo para dentro da conversa para enviar.
5. Clique no telefone (voz) ou na câmera (vídeo) no topo da conversa para ligar.

Detalhes em [`docs/MANUAL.md`](docs/MANUAL.md) e [`docs/GUIA-RAPIDO.md`](docs/GUIA-RAPIDO.md).
Problemas? [`docs/SOLUCAO-PROBLEMAS.md`](docs/SOLUCAO-PROBLEMAS.md).

## Onde ficam os dados

| O quê | Onde (Windows) | Onde (Linux) |
| --- | --- | --- |
| Identidade e banco | `%APPDATA%\cais-messenger\` | `~/.config/cais-messenger/` |
| Arquivos recebidos | `Downloads\Cais Messenger\<contato>\` | `~/Downloads/Cais Messenger/<contato>/` |
| Exportações | `...\exportacoes\` | `.../exportacoes/` |

Apagar a pasta de dados **destrói a identidade**: a outra máquina vai avisar que o
fingerprint mudou. Confirme por outro canal antes de continuar.

## Desenvolvimento

```bash
npm install
npm run dev            # só o frontend (Vite em :1420)
npm run tauri dev      # app completo (Rust + frontend)
npm run build          # build do frontend
npm test               # não há suíte JS; use cargo test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build    # instalador (nsis + msi) no Windows
```

Estrutura:

```
src/                     frontend Svelte 5
src-tauri/src/           núcleo Rust
  crypto.rs              identidade, handshake, cifra
  protocol.rs            frames do protocolo
  net.rs                 conexões, sessões, arquivos, sinalização de chamada
  store.rs               SQLite
  discovery.rs           mDNS
  commands.rs            comandos expostos ao frontend
installer/               Inno Setup
scripts/firewall.sh      libera a porta no Linux
docs/                    manual, guia, chamadas, segurança, QA
design/                  paleta, estilo e telas de referência
```

## Rede grande (50+ máquinas)

A agenda foi pensada para redes com dezenas de estações:

- Cada computador precisa de um **nome único** e de um **IP fixo único**. A Agenda recusa
  nome repetido e IP já usado por outra entrada — assim não nascem duas conversas para a
  mesma máquina.
- A conexão é **sob demanda**: clique no computador e o app conecta. Não há 50 conexões
  abertas ao mesmo tempo.
- Acima de 6 conversas aparece um **campo de filtro** na lista lateral, para achar o nome
  digitando parte dele.
- A lista de "na rede" (mDNS) é limitada em altura e rola; a agenda também.

## Publicar uma versão

O workflow **Build Windows** roda a cada push em `main` e publica os arquivos como
artifact. Para gerar um **Release** com download público:

```bash
# 1. atualize a versão em package.json, src-tauri/tauri.conf.json,
#    src-tauri/Cargo.toml e installer/cais.iss
# 2. atualize CHANGELOG.md
git add -A && git commit -m "chore: Cais Messenger X.Y.Z"
git tag vX.Y.Z
git push origin main --tags
```

Ao receber a tag `v*`, o workflow compila, roda os testes, gera o instalador Inno
Setup, o MSI e o `SHA256SUMS.txt`, e publica tudo em **Releases** com notas geradas
automaticamente. Se o release já existir, os anexos são substituídos.

## Limites conhecidos

- Não funciona pela internet, entre redes diferentes ou atrás de NAT.
- Redes com isolamento de cliente (Wi-Fi de visitantes, hotel) bloqueiam a conexão.
- Uma conexão por máquina: se duas forem abertas ao mesmo tempo, uma vence a disputa.
- Chamadas não são em grupo.
- Sem criptografia de histórico em repouso — o banco é local, protegido pelas permissões
  do sistema operacional.

## Licença

Uso interno. Consulte `SECURITY.md` para o canal de relato de falhas de segurança.
