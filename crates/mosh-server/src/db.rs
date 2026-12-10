//! NeonDB (Postgres) persistence for chat **sessions** and per-session
//! message history.
//!
//! Uses sqlx with the runtime-tokio + rustls (ring) backend. If `DATABASE_URL`
//! is not set or the connection fails, the server degrades to in-memory storage
//! so chat still works — durability is added automatically once Neon is wired
//! up.
//!
//! Each chat is a *session* with its own message history. This is what makes
//! chats truly separate: a new session starts with a clean context, and Mosh
//! never sees another chat's turns.

use sqlx::PgPool;
use std::{collections::HashMap,sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

use serde::Serialize;

/// A summary of a chat session (for the list endpoint).
#[derive(Clone, Serialize)]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    pub message_count: i64,
}

/// A single stored message within a session.
#[derive(Clone, Serialize)]
pub struct SessionMessage {
    pub role: String,
    pub content: String,
}

/// In-memory fallback session state.
struct MemSession {
    title: String,
    messages: Vec<SessionMessage>,
}

#[derive(Clone)]
pub struct Db {
    pool: Option<PgPool>,
    memory: Arc<Mutex<HashMap<String, MemSession>>>,
    owner: Option<String>,
}

impl Db {
    /// Connect to NeonDB if a URL is provided. Never fails the process: on any
    /// error it logs and continues in-memory.
    pub async fn init(url: Option<String>) -> Self {
        let memory = Arc::new(Mutex::new(HashMap::new()));
        match url {
            Some(url) if !url.trim().is_empty() => {
                match sqlx::postgres::PgPoolOptions::new()
                    .max_connections(5)
                    .connect(&url)
                    .await
                {
                    Ok(pool) => {
                        // Ensure the sessions + messages tables exist. The
                        // messages table is backward compatible: session_id is
                        // added for session-scoped chat, and stays NULL for the
                        // legacy flat saves from the agents.
                        let _ = sqlx::query(
                            "CREATE TABLE IF NOT EXISTS sessions (
                                id TEXT PRIMARY KEY,
                                title TEXT NOT NULL,
                                created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
                                updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
                            )",
                        )
                        .execute(&pool)
                        .await;
                        let _ = sqlx::query(
                            "CREATE TABLE IF NOT EXISTS messages (
                                id TEXT PRIMARY KEY,
                                session_id TEXT,
                                role TEXT NOT NULL,
                                content TEXT NOT NULL,
                                created_at TIMESTAMPTZ NOT NULL DEFAULT now()
                            )",
                        )
                        .execute(&pool)
                        .await;
                        // One row per owner per local day. `used` is incremented with a
                        // conditional UPDATE so concurrent requests cannot overspend it.
                        let _ = sqlx::query(
                            "CREATE TABLE IF NOT EXISTS usage_days (
                                owner TEXT NOT NULL,
                                day TEXT NOT NULL,
                                used INTEGER NOT NULL DEFAULT 0,
                                plan TEXT NOT NULL DEFAULT 'free',
                                PRIMARY KEY (owner, day)
                            )",
                        )
                        .execute(&pool)
                        .await;
                        // Add the column to any pre-existing messages table.
                        let _ = sqlx::query(
                            "ALTER TABLE messages ADD COLUMN IF NOT EXISTS session_id TEXT",
                        )
                        .execute(&pool)
                        .await;
                        log::info!("Connected to NeonDB (Postgres)");
                        Self {
                            pool: Some(pool),
                            memory, owner:None,
                        }
                    }
                    Err(e) => {
                        log::warn!("NeonDB connect failed ({}); running in-memory only", e);
                        Self {
                            pool: None,
                            memory, owner:None,
                        }
                    }
                }
            }
            _ => {
                log::warn!("No DATABASE_URL set; running in-memory only");
                Self {
                    pool: None,
                    memory, owner:None,
                }
            }
        }
    }

    pub fn pool(&self)->Option<PgPool>{self.pool.clone()}
    pub fn scoped(&self,owner:&str)->Self {Self{pool:self.pool.clone(),memory:self.memory.clone(),owner:Some(owner.to_owned())}}
    pub fn allowed(&self,id:&str)->bool {self.owner.as_ref().map_or(true,|owner|id.starts_with(&format!("{owner}:")))}
    pub fn enabled(&self) -> bool {
        self.pool.is_some()
    }

    /// Persist a single message without a session (legacy; used by the agents).
    /// Best-effort: errors are logged, never fatal.
    pub async fn save(&self, role: &str, content: &str) {
        if self.owner.is_some(){let id=self.create_session("Agent output").await;self.save_message(&id,role,content).await;return;}
        if let Some(pool) = &self.pool {
            let id = Uuid::new_v4().to_string();
            if let Err(e) =
                sqlx::query("INSERT INTO messages (id, role, content) VALUES ($1, $2, $3)")
                    .bind(id)
                    .bind(role)
                    .bind(content)
                    .execute(pool)
                    .await
            {
                log::warn!("NeonDB save failed: {}", e);
            }
        }
    }

    // ---- Session lifecycle ----------------------------------------------

    /// Create a new chat session and return its id.
    pub async fn create_session(&self, title: &str) -> String {
        let id = match &self.owner {Some(owner)=>format!("{owner}:{}",Uuid::new_v4()),None=>Uuid::new_v4().to_string()};
        if let Some(pool) = &self.pool {
            let _ = sqlx::query("INSERT INTO sessions (id, title) VALUES ($1, $2)")
                .bind(&id)
                .bind(title)
                .execute(pool)
                .await;
        }
        self.memory
            .lock()
            .await
            .insert(id.clone(), MemSession { title: title.to_string(), messages: Vec::new() });
        id
    }

    /// List sessions, most recently updated first.
    pub async fn list_sessions(&self) -> Vec<SessionSummary> {
        if let Some(pool) = &self.pool {
            let rows = sqlx::query_as::<_, (String, String, i64)>(
                "SELECT s.id, s.title, (SELECT count(*)::int8 FROM messages m WHERE m.session_id = s.id) \
                 FROM sessions s WHERE ($1::text IS NULL OR starts_with(s.id,$1)) ORDER BY s.updated_at DESC",
            )
            .bind(self.owner.as_ref().map(|owner|format!("{owner}:")))
            .fetch_all(pool)
            .await;
            return rows
                .unwrap_or_default()
                .into_iter()
                .map(|(id, title, count)| SessionSummary { id, title, message_count: count })
                .collect();
        }
        let mem = self.memory.lock().await;
        let mut out: Vec<SessionSummary> = mem
            .iter()
            .filter(|(id,_)|self.allowed(id))
            .map(|(id, s)| SessionSummary {
                id: id.clone(),
                title: s.title.clone(),
                message_count: s.messages.len() as i64,
            })
            .collect();
        out.sort_by_key(|b| std::cmp::Reverse(b.message_count));
        out
    }

    /// All messages of a session, in order.
    pub async fn get_messages(&self, session_id: &str) -> Vec<SessionMessage> {
        if !self.allowed(session_id){return Vec::new();}
        if let Some(pool) = &self.pool {
            // Fitting the transcript is the application's job, but the query should not ship a
            // megabyte to discover it: a session that holds generated pages is replayed on every
            // turn, and the oldest turns are the ones the budget drops first. `id DESC` breaks
            // ties inside one transaction, where `created_at` can be identical.
            let rows = sqlx::query_as::<_, (String, String)>(
                "SELECT role, content FROM messages WHERE session_id = $1 \
                 ORDER BY created_at DESC, id DESC LIMIT 200",
            )
            .bind(session_id)
            .fetch_all(pool)
            .await;
            let rows = rows.map(|rows| rows.into_iter().rev().collect::<Vec<_>>());
            return rows
                .unwrap_or_default()
                .into_iter()
                .map(|(role, content)| SessionMessage { role, content })
                .collect();
        }
        let mem = self.memory.lock().await;
        mem.get(session_id)
            .map(|s| s.messages.clone())
            .unwrap_or_default()
    }

    /// Append a message to a session and bump its updated_at.
    ///
    /// What is stored is trimmed rather than refused: a generated page is a legitimate message,
    /// but replaying ten of them on every later turn is how a conversation reached `HTTP 413` and
    /// could never recover. The desk still shows the message it received; the transcript keeps a
    /// bounded version of it.
    pub async fn save_message(&self, session_id: &str, role: &str, content: &str) {
        if !self.allowed(session_id){return;}
        let content = crate::prompts::trim_message(content);
        if let Some(pool) = &self.pool {
            let id = Uuid::new_v4().to_string();
            let _ = sqlx::query(
                "INSERT INTO messages (id, session_id, role, content) VALUES ($1, $2, $3, $4)",
            )
            .bind(id)
            .bind(session_id)
            .bind(role)
            .bind(&content)
            .execute(pool)
            .await;
            let _ = sqlx::query("UPDATE sessions SET updated_at = now() WHERE id = $1")
                .bind(session_id)
                .execute(pool)
                .await;
        }
        let mut mem = self.memory.lock().await;
        if let Some(s) = mem.get_mut(session_id) {
            s.messages.push(SessionMessage {
                role: role.to_string(),
                content: content.clone(),
            });
        }
    }

    /// Rename a session.
    pub async fn rename_session(&self, session_id: &str, title: &str) {
        if !self.allowed(session_id){return;}
        if let Some(pool) = &self.pool {
            let _ = sqlx::query("UPDATE sessions SET title = $1 WHERE id = $2")
                .bind(title)
                .bind(session_id)
                .execute(pool)
                .await;
        }
        let mut mem = self.memory.lock().await;
        if let Some(s) = mem.get_mut(session_id) {
            s.title = title.to_string();
        }
    }

    /// Delete a session and all its messages.
    pub async fn delete_session(&self, session_id: &str) {
        if !self.allowed(session_id){return;}
        if let Some(pool) = &self.pool {
            let _ = sqlx::query("DELETE FROM messages WHERE session_id = $1")
                .bind(session_id)
                .execute(pool)
                .await;
            let _ = sqlx::query("DELETE FROM sessions WHERE id = $1")
                .bind(session_id)
                .execute(pool)
                .await;
        }
        self.memory.lock().await.remove(session_id);
    }
}

#[cfg(test)]
mod account_tests{
    use super::*;
    #[tokio::test]
    async fn account_namespace_isolates_all_session_operations(){
        let base=Db::init(None).await;let a=base.scoped("account-a");let b=base.scoped("account-b");
        let legacy=base.create_session("legacy").await;
        let id=a.create_session("private").await;a.save_message(&id,"user","private content").await;
        assert!(a.allowed(&id));assert!(!b.allowed(&id));assert!(!a.allowed(&legacy));
        assert!(b.list_sessions().await.is_empty());assert!(b.get_messages(&id).await.is_empty());
        b.save_message(&id,"user","attack").await;b.rename_session(&id,"attack").await;b.delete_session(&id).await;
        let listed=a.list_sessions().await;assert_eq!(listed.len(),1);assert_eq!(listed[0].title,"private");assert_eq!(a.get_messages(&id).await.len(),1);
        a.delete_session(&id).await;assert!(a.list_sessions().await.is_empty());
    }
}
