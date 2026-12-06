//! NeonDB (Postgres) persistence for chat history.
//!
//! Uses sqlx with the runtime-tokio + rustls (ring) backend. If `DATABASE_URL`
//! is not set or the connection fails, the server degrades to in-memory storage so
//! chat still works — durability is added automatically once Neon is wired up.

use sqlx::PgPool;
use uuid::Uuid;

pub struct Db {
    pool: Option<PgPool>,
}

impl Db {
    /// Connect to NeonDB if a URL is provided. Never fails the process: on any
    /// error it logs and continues in-memory.
    pub async fn init(url: Option<String>) -> Self {
        match url {
            Some(url) if !url.trim().is_empty() => {
                match sqlx::postgres::PgPoolOptions::new()
                    .max_connections(5)
                    .connect(&url)
                    .await
                {
                    Ok(pool) => {
                        // Ensure the messages table exists.
                        let _ = sqlx::query(
                            "CREATE TABLE IF NOT EXISTS messages (
                                id TEXT PRIMARY KEY,
                                role TEXT NOT NULL,
                                content TEXT NOT NULL,
                                created_at TIMESTAMPTZ NOT NULL DEFAULT now()
                            )",
                        )
                        .execute(&pool)
                        .await;
                        log::info!("Connected to NeonDB (Postgres)");
                        Self { pool: Some(pool) }
                    }
                    Err(e) => {
                        log::warn!("NeonDB connect failed ({}); running in-memory only", e);
                        Self { pool: None }
                    }
                }
            }
            _ => {
                log::warn!("No DATABASE_URL set; running in-memory only");
                Self { pool: None }
            }
        }
    }

    pub fn enabled(&self) -> bool {
        self.pool.is_some()
    }

    /// Persist a single message. Best-effort: errors are logged, never fatal.
    pub async fn save(&self, role: &str, content: &str) {
        if let Some(pool) = &self.pool {
            let id = Uuid::new_v4().to_string();
            if let Err(e) = sqlx::query("INSERT INTO messages (id, role, content) VALUES ($1, $2, $3)")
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
}
