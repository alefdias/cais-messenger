use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arquivo {
    pub nome: String,
    pub tamanho: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caminho: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Mensagem {
    pub id: String,
    pub contato: String,
    /// `enviada` ou `recebida`
    pub direcao: String,
    /// `texto` ou `arquivo`
    pub tipo: String,
    pub texto: String,
    pub ts: i64,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arquivo: Option<Arquivo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Contato {
    pub nome: String,
    pub host: String,
    pub porta: u16,
    pub online: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Conversa {
    pub nome: String,
    pub online: bool,
    pub nao_lidas: i64,
    pub previa: String,
    pub ts: i64,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn abrir(caminho: &Path) -> Result<Self> {
        let conn = Connection::open(caminho)
            .with_context(|| format!("abrindo banco {}", caminho.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;

        let store = Self { conn };
        store.criar_esquema()?;
        Ok(store)
    }

    fn criar_esquema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                chave TEXT PRIMARY KEY,
                valor TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS contacts (
                nome        TEXT PRIMARY KEY,
                host        TEXT NOT NULL,
                porta       INTEGER NOT NULL,
                fingerprint TEXT,
                criado_em   INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS messages (
                id       TEXT PRIMARY KEY,
                contato  TEXT NOT NULL,
                direcao  TEXT NOT NULL,
                tipo     TEXT NOT NULL DEFAULT 'texto',
                texto    TEXT NOT NULL DEFAULT '',
                ts       INTEGER NOT NULL,
                status   TEXT NOT NULL DEFAULT 'pendente',
                arquivo  TEXT,
                lida     INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_messages_contato_ts
                ON messages (contato, ts);

            CREATE INDEX IF NOT EXISTS idx_messages_pendentes
                ON messages (contato, status);
            "#,
        )?;
        Ok(())
    }

    pub fn obter_config(&self, chave: &str) -> Result<Option<String>> {
        let valor = self
            .conn
            .query_row("SELECT valor FROM settings WHERE chave = ?1", [chave], |r| {
                r.get::<_, String>(0)
            })
            .optional()?;
        Ok(valor)
    }

    pub fn definir_config(&self, chave: &str, valor: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (chave, valor) VALUES (?1, ?2)
             ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            params![chave, valor],
        )?;
        Ok(())
    }

    pub fn contatos(&self) -> Result<Vec<Contato>> {
        let mut stmt = self
            .conn
            .prepare("SELECT nome, host, porta, fingerprint FROM contacts ORDER BY nome")?;
        let linhas = stmt
            .query_map([], |r| {
                Ok(Contato {
                    nome: r.get(0)?,
                    host: r.get(1)?,
                    porta: r.get::<_, i64>(2)? as u16,
                    fingerprint: r.get(3)?,
                    online: false,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    pub fn contato(&self, nome: &str) -> Result<Option<Contato>> {
        let contato = self
            .conn
            .query_row(
                "SELECT nome, host, porta, fingerprint FROM contacts WHERE nome = ?1",
                [nome],
                |r| {
                    Ok(Contato {
                        nome: r.get(0)?,
                        host: r.get(1)?,
                        porta: r.get::<_, i64>(2)? as u16,
                        fingerprint: r.get(3)?,
                        online: false,
                    })
                },
            )
            .optional()?;
        Ok(contato)
    }

    pub fn salvar_contato(&self, nome: &str, host: &str, porta: u16) -> Result<()> {
        if nome.trim().is_empty() {
            return Err(anyhow::anyhow!("nome do contato vazio"));
        }
        if host.trim().is_empty() {
            return Err(anyhow::anyhow!("endereço do contato vazio"));
        }
        self.conn.execute(
            "INSERT INTO contacts (nome, host, porta, criado_em) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(nome) DO UPDATE SET host = excluded.host, porta = excluded.porta",
            params![nome.trim(), host.trim(), porta, crate::protocol::agora_ms()],
        )?;
        Ok(())
    }

    pub fn remover_contato(&self, nome: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM contacts WHERE nome = ?1", [nome])?;
        Ok(())
    }

    /// Retorna o fingerprint anterior (se havia) para detectar troca de identidade.
    pub fn definir_fingerprint(&self, nome: &str, fingerprint: &str) -> Result<Option<String>> {
        let anterior: Option<String> = self
            .conn
            .query_row(
                "SELECT fingerprint FROM contacts WHERE nome = ?1",
                [nome],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();

        self.conn.execute(
            "UPDATE contacts SET fingerprint = ?2 WHERE nome = ?1",
            params![nome, fingerprint],
        )?;

        Ok(anterior.filter(|f| !f.is_empty()))
    }

    pub fn conversas(&self) -> Result<Vec<Conversa>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT c.nome,
                   m.tipo,
                   m.texto,
                   m.arquivo,
                   COALESCE(m.ts, 0) AS ts,
                   (SELECT COUNT(*) FROM messages x
                     WHERE x.contato = c.nome AND x.direcao = 'recebida' AND x.lida = 0) AS nao_lidas
              FROM contacts c
              LEFT JOIN messages m ON m.id = (
                   SELECT y.id FROM messages y
                    WHERE y.contato = c.nome
                    ORDER BY y.ts DESC, y.rowid DESC
                    LIMIT 1
              )
             ORDER BY COALESCE(m.ts, 0) DESC, c.nome ASC
            "#,
        )?;

        let linhas = stmt
            .query_map([], |r| {
                let tipo: Option<String> = r.get(1)?;
                let texto: Option<String> = r.get(2)?;
                let arquivo: Option<String> = r.get(3)?;
                Ok(Conversa {
                    nome: r.get(0)?,
                    online: false,
                    nao_lidas: r.get(5)?,
                    previa: montar_previa(tipo, texto, arquivo),
                    ts: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(linhas)
    }

    pub fn mensagens(&self, contato: &str, limite: u32) -> Result<Vec<Mensagem>> {
        let limite = limite.clamp(1, 2000) as i64;
        let mut stmt = self.conn.prepare(
            r#"
            SELECT * FROM (
                SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
                  FROM messages
                 WHERE contato = ?1
                 ORDER BY ts DESC, rowid DESC
                 LIMIT ?2
            ) ORDER BY ts ASC
            "#,
        )?;

        let linhas = stmt
            .query_map(params![contato, limite], linha_para_mensagem)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    pub fn mensagem(&self, id: &str) -> Result<Option<Mensagem>> {
        let msg = self
            .conn
            .query_row(
                "SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
                   FROM messages WHERE id = ?1",
                [id],
                linha_para_mensagem,
            )
            .optional()?;
        Ok(msg)
    }

    pub fn inserir_mensagem(&self, m: &Mensagem) -> Result<()> {
        let arquivo = m
            .arquivo
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        self.conn.execute(
            "INSERT INTO messages (id, contato, direcao, tipo, texto, ts, status, arquivo, lida)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0)
             ON CONFLICT(id) DO UPDATE SET
                 status = excluded.status,
                 arquivo = COALESCE(excluded.arquivo, messages.arquivo),
                 lida = messages.lida",
            params![
                m.id,
                m.contato,
                m.direcao,
                m.tipo,
                m.texto,
                m.ts,
                m.status,
                arquivo
            ],
        )?;
        Ok(())
    }

    pub fn atualizar_status(&self, id: &str, status: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET status = ?2 WHERE id = ?1",
            params![id, status],
        )?;
        Ok(())
    }

    pub fn atualizar_arquivo(&self, id: &str, arquivo: &Arquivo, status: &str) -> Result<()> {
        let json = serde_json::to_string(arquivo)?;
        self.conn.execute(
            "UPDATE messages SET arquivo = ?2, status = ?3 WHERE id = ?1",
            params![id, json, status],
        )?;
        Ok(())
    }

    pub fn marcar_lido(&self, contato: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET lida = 1 WHERE contato = ?1 AND direcao = 'recebida' AND lida = 0",
            [contato],
        )?;
        Ok(())
    }

    /// Só texto entra na fila offline. Arquivo exige o destinatário online.
    pub fn pendentes(&self, contato: &str) -> Result<Vec<Mensagem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
               FROM messages
              WHERE contato = ?1 AND direcao = 'enviada' AND status = 'pendente' AND tipo = 'texto'
              ORDER BY ts ASC",
        )?;
        let linhas = stmt
            .query_map([contato], linha_para_mensagem)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }
}

fn linha_para_mensagem(r: &Row<'_>) -> rusqlite::Result<Mensagem> {
    let arquivo_json: Option<String> = r.get(7)?;
    let arquivo = arquivo_json
        .as_deref()
        .and_then(|json| serde_json::from_str::<Arquivo>(json).ok());

    Ok(Mensagem {
        id: r.get(0)?,
        contato: r.get(1)?,
        direcao: r.get(2)?,
        tipo: r.get(3)?,
        texto: r.get(4)?,
        ts: r.get(5)?,
        status: r.get(6)?,
        arquivo,
    })
}

fn montar_previa(tipo: Option<String>, texto: Option<String>, arquivo: Option<String>) -> String {
    match tipo.as_deref() {
        Some("arquivo") => {
            let nome = arquivo
                .as_deref()
                .and_then(|json| serde_json::from_str::<Arquivo>(json).ok())
                .map(|a| a.nome)
                .unwrap_or_else(|| "arquivo".to_string());
            format!("📎 {nome}")
        }
        Some(_) => {
            let limpo = texto.unwrap_or_default().replace('\n', " ");
            let limpo = limpo.trim();
            if limpo.chars().count() > 90 {
                let corte: String = limpo.chars().take(90).collect();
                format!("{corte}…")
            } else {
                limpo.to_string()
            }
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn store_temporario() -> (Store, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("cais-teste-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let caminho = dir.join("cais.db");
        (Store::abrir(&caminho).unwrap(), caminho)
    }

    fn texto(id: &str, direcao: &str, ts: i64) -> Mensagem {
        Mensagem {
            id: id.into(),
            contato: "farmacia".into(),
            direcao: direcao.into(),
            tipo: "texto".into(),
            texto: "oi".into(),
            ts,
            status: "entregue".into(),
            arquivo: None,
        }
    }

    #[test]
    fn grava_e_le_mensagens_em_ordem() {
        let (store, _) = store_temporario();
        store.salvar_contato("farmacia", "192.168.1.66", 47800).unwrap();
        store.inserir_mensagem(&texto("2", "recebida", 200)).unwrap();
        store.inserir_mensagem(&texto("1", "enviada", 100)).unwrap();

        let lista = store.mensagens("farmacia", 50).unwrap();
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].id, "1");
        assert_eq!(lista[1].id, "2");
    }

    #[test]
    fn conta_nao_lidas_e_zera_ao_marcar() {
        let (store, _) = store_temporario();
        store.salvar_contato("farmacia", "192.168.1.66", 47800).unwrap();
        store.inserir_mensagem(&texto("a", "recebida", 10)).unwrap();
        store.inserir_mensagem(&texto("b", "recebida", 20)).unwrap();

        let conversas = store.conversas().unwrap();
        assert_eq!(conversas[0].nao_lidas, 2);

        store.marcar_lido("farmacia").unwrap();
        let conversas = store.conversas().unwrap();
        assert_eq!(conversas[0].nao_lidas, 0);
    }

    #[test]
    fn fila_offline_traz_apenas_texto_pendente() {
        let (store, _) = store_temporario();
        store.salvar_contato("farmacia", "192.168.1.66", 47800).unwrap();

        let mut pendente = texto("p", "enviada", 1);
        pendente.status = "pendente".into();
        store.inserir_mensagem(&pendente).unwrap();

        let mut enviada = texto("e", "enviada", 2);
        enviada.status = "enviado".into();
        store.inserir_mensagem(&enviada).unwrap();

        let fila = store.pendentes("farmacia").unwrap();
        assert_eq!(fila.len(), 1);
        assert_eq!(fila[0].id, "p");
    }

    #[test]
    fn fingerprint_anterior_e_devolvido() {
        let (store, _) = store_temporario();
        store.salvar_contato("cozinha", "192.168.1.70", 47800).unwrap();
        assert!(store.definir_fingerprint("cozinha", "AAAA").unwrap().is_none());
        assert_eq!(
            store.definir_fingerprint("cozinha", "BBBB").unwrap().as_deref(),
            Some("AAAA")
        );
    }

    #[test]
    fn previa_de_arquivo_mostra_nome() {
        let (store, _) = temp_store();
        store.salvar_contato("farmacia", "192.168.1.66", 47800).unwrap();
        let mut m = texto("f", "recebida", 5);
        m.tipo = "arquivo".into();
        m.texto = String::new();
        m.arquivo = Some(Arquivo {
            nome: "nota.pdf".into(),
            tamanho: 10,
            caminho: None,
            sha256: None,
            status: "recebido".into(),
        });
        store.inserir_mensagem(&m).unwrap();

        assert_eq!(store.conversas().unwrap()[0].previa, "📎 nota.pdf");
    }

    fn temp_store() -> (Store, std::path::PathBuf) {
        store_temporario()
    }
}
