# Guia de Release — Cais Messenger

## Versionamento (SemVer)
O projeto segue `MAJOR.MINOR.PATCH` (ex.: `0.1.0`):
- `PATCH`: correções sem quebrar compatibilidade.
- `MINOR`: novos recursos compatíveis.
- `MAJOR`: mudanças incompatíveis de protocolo ou dados.

## Checklist Antes de Publicar
- [ ] Build limpo (`npm run tauri build`) sem erros nem avisos críticos.
- [ ] Teste manual em pelo menos **2 máquinas** na rede local (texto + arquivo).
- [ ] `CHANGELOG.md` atualizado com a data e as mudanças da versão.
- [ ] Versão alinhada em `src-tauri/Cargo.toml` e `installer/cais.iss` (`MyAppVersion`).
- [ ] Checksums (`SHA256SUMS.txt`) gerados e conferidos.

## Como Gerar o `.exe` e o Instalador
1. No Windows, compile o aplicativo:
   ```powershell
   npm run tauri build
   ```
2. Gere o instalador com Inno Setup 6:
   ```powershell
   iscc installer\cais.iss
   ```
   Saída: `dist-installer\Cais-Messenger-Setup-<versao>.exe`.

## Onde Guardar os Artifacts
- No GitHub Actions, os arquivos ficam no artifact `cais-messenger-windows` (`Cais-Messenger-Setup-*.exe` e `SHA256SUMS.txt`).
- Para distribuição interna, guarde uma cópia da pasta `dist-installer/` em servidor de arquivos interno ou pendrive de manutenção.

## Como Voltar Atrás (Rollback)
1. Feche o Cais Messenger na máquina afetada.
2. Execute o instalador da versão anterior (`Cais-Messenger-Setup-<versao-anterior>.exe`).
3. O histórico local e a Agenda de IPs são preservados.

