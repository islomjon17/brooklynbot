use std::time::{SystemTime, UNIX_EPOCH};

use libsql::{params, Builder, Connection};

#[derive(Clone)]
pub struct Storage {
    conn: Connection,
}

#[derive(Debug, Clone)]
pub struct StoredLink {
    pub invite_link: String,
    pub expire_at: Option<i64>,
}

impl Storage {
    pub async fn connect(database_url: &str, auth_token: &str) -> libsql::Result<Self> {
        let db = Builder::new_remote(database_url.to_string(), auth_token.to_string())
            .build()
            .await?;
        let conn = db.connect()?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS links (
                user_id INTEGER PRIMARY KEY,
                invite_link TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                expire_at INTEGER,
                used INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_links_invite_link ON links(invite_link);
            ",
        )
        .await?;
        Ok(Self { conn })
    }

    pub async fn active_link(&self, user_id: u64) -> libsql::Result<Option<StoredLink>> {
        let mut rows = self
            .conn
            .query(
                "
                SELECT invite_link, expire_at, used
                FROM links
                WHERE user_id = ?1
                ",
                [user_id as i64],
            )
            .await?;

        let Some(row) = rows.next().await? else {
            return Ok(None);
        };

        let invite_link: String = row.get(0)?;
        let expire_at: Option<i64> = row.get(1)?;
        let used: i64 = row.get(2)?;
        let now = unix_now();

        if used != 0 {
            return Ok(None);
        }
        if expire_at.is_some_and(|expires| expires <= now) {
            return Ok(None);
        }

        Ok(Some(StoredLink {
            invite_link,
            expire_at,
        }))
    }

    pub async fn save_link(
        &self,
        user_id: u64,
        invite_link: &str,
        expire_at: Option<i64>,
    ) -> libsql::Result<()> {
        self.conn
            .execute(
                "
                INSERT INTO links (user_id, invite_link, created_at, expire_at, used)
                VALUES (?1, ?2, ?3, ?4, 0)
                ON CONFLICT(user_id) DO UPDATE SET
                    invite_link = excluded.invite_link,
                    created_at = excluded.created_at,
                    expire_at = excluded.expire_at,
                    used = 0
                ",
                params![user_id as i64, invite_link, unix_now(), expire_at],
            )
            .await?;
        Ok(())
    }

    pub async fn ping(&self) -> libsql::Result<()> {
        self.conn.query("SELECT 1", ()).await?;
        Ok(())
    }

    pub async fn mark_used_by_invite(&self, invite_link: &str) -> libsql::Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE links SET used = 1 WHERE invite_link = ?1 AND used = 0",
                [invite_link],
            )
            .await?;
        Ok(updated > 0)
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}
