import { invoke } from '@tauri-apps/api/core'

export const api = {
  status: () => invoke('status'),
  contatos: () => invoke('list_contacts'),
  conversas: () => invoke('list_conversations'),
  mensagens: (nome, limite = 300) => invoke('list_messages', { nome, limite }),
  adicionarContato: (nome, host, porta) => invoke('add_contact', { nome, host, porta }),
  atualizarContato: (nome, host, porta) => invoke('update_contact', { nome, host, porta }),
  removerContato: (nome) => invoke('remove_contact', { nome }),
  conectar: (nome) => invoke('connect', { nome }),
  enviar: (nome, texto) => invoke('send_message', { nome, texto }),
  digitar: (nome) => invoke('typing', { nome }),
  enviarSinalChamada: (nome, sinal) => invoke('call_signal', { nome, sinal }),
  enviarSinalRemoto: (nome, sinal) => invoke('remote_signal', { nome, sinal }),
  enviarEntradaRemota: (nome, evento) => invoke('remote_input', { nome, evento }),
  marcarLido: (nome) => invoke('mark_read', { nome }),
  diagnostico: (nome) => invoke('diagnose', { nome }),
  descobertos: () => invoke('discovered'),
  exportarConversa: (nome) => invoke('export_conversation', { nome }),
  exportarContatos: () => invoke('export_contacts'),
  importarContatos: (caminho) => invoke('import_contacts', { caminho }),
  configurar: (nome) => invoke('update_settings', { nome }),
  enviarArquivo: (nome, caminho) => invoke('send_file', { nome, caminho }),
  aceitarArquivo: (nome, id) => invoke('accept_file', { nome, id }),
  recusarArquivo: (nome, id) => invoke('reject_file', { nome, id }),
  cancelarArquivo: (nome, id) => invoke('cancel_file', { nome, id })
}
