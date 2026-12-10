# Changelog

Todas as mudanças notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/),
e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.2.0] - 2026-12-10

### Adicionado
- Chamadas de voz e vídeo P2P na LAN via WebRTC direto (`iceServers: []`).
- Sinalização de chamada pelo canal cifrado existente (`47800/TCP`).
- Botões de chamada de voz e vídeo no cabeçalho da conversa.
- Tela de chamada recebida com **Atender** e **Recusar**.
- Controles durante a chamada: **Silenciar** e **Desligar câmera**.

## [0.1.0] - 2026-12-10

### Adicionado
- Mensagens de texto P2P em rede local (porta `47800/TCP`), sem contas e sem servidor.
- Envio e recebimento de arquivos na rede local.
- Agenda de IPs para conectar pelo nome da máquina.
- Bandeja do sistema (system tray) no Windows.
- Fila de saída local quando a máquina de destino está offline.
- Verificação de fingerprint (TOFU) com alerta de segurança.
- Instalador Windows (`Cais-Messenger-Setup-0.1.0.exe`) via Inno Setup 6.

