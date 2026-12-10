# Changelog — Cais Messenger

## [1.0.0] — 2026-12-10

### Adicionado
- Chat P2P em rede local (LAN), sem contas e sem servidor central, usando porta `47800/TCP`.
- Identificação por nome da máquina na primeira execução.
- Agenda de IPs para conexão rápida pelo nome do computador.
- Envio de arquivos via arrastar e soltar ou botão de anexo.
- Fila de saída automática para mensagens enviadas com a máquina de destino offline.
- Verificação de fingerprint (TOFU) com alerta de segurança em caso de alteração.
- Tema escuro com acento verde (`#0dbd8b`).
- Instalador Windows (`Cais-Messenger-Setup-1.0.0.exe`) via Inno Setup 6 com regra automática no Firewall do Windows.
- Workflow de build automático para Windows no GitHub Actions.

