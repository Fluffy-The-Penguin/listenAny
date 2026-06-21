use rusqlite::{Connection, Result as SqlResult, params};
use std::path::PathBuf;
use std::sync::Mutex;

use crate::models::{Playlist, Song};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(app_dir: PathBuf) -> SqlResult<Self> {
        std::fs::create_dir_all(&app_dir).ok();
        let db_path = app_dir.join("listen_any.db");
        let conn = Connection::open(db_path)?;
        let db = Database { conn: Mutex::new(conn) };
        db.initialize()?;
        Ok(db)
    }

    fn initialize(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS playlists (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS playlist_songs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                playlist_id INTEGER NOT NULL,
                video_id TEXT NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL DEFAULT '',
                artist_id TEXT NOT NULL DEFAULT '',
                duration INTEGER NOT NULL DEFAULT 0,
                thumbnail TEXT NOT NULL DEFAULT '',
                url TEXT NOT NULL DEFAULT '',
                local_path TEXT,
                position INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS favorites (
                video_id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                artist TEXT NOT NULL DEFAULT '',
                artist_id TEXT NOT NULL DEFAULT '',
                duration INTEGER NOT NULL DEFAULT 0,
                thumbnail TEXT NOT NULL DEFAULT '',
                url TEXT NOT NULL DEFAULT '',
                added_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS queue (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                video_id TEXT NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL DEFAULT '',
                artist_id TEXT NOT NULL DEFAULT '',
                duration INTEGER NOT NULL DEFAULT 0,
                thumbnail TEXT NOT NULL DEFAULT '',
                url TEXT NOT NULL DEFAULT '',
                local_path TEXT,
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )?;
        // Add artist_id column to existing tables (ignore error if already exists)
        let _ = conn.execute("ALTER TABLE playlist_songs ADD COLUMN artist_id TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE favorites ADD COLUMN artist_id TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE queue ADD COLUMN artist_id TEXT NOT NULL DEFAULT ''", []);
        Ok(())
    }

    // Playlists
    pub fn create_playlist(&self, name: &str) -> SqlResult<Playlist> {
        let conn = self.conn.lock().unwrap();
        conn.execute("INSERT INTO playlists (name) VALUES (?1)", params![name])?;
        let id = conn.last_insert_rowid();
        Ok(Playlist { id, name: name.to_string(), songs: vec![], created_at: chrono::Utc::now().to_rfc3339() })
    }

    pub fn get_playlists(&self) -> SqlResult<Vec<Playlist>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT p.id, p.name, p.created_at,
                    ps.id, ps.video_id, ps.title, ps.artist, ps.artist_id, ps.duration, ps.thumbnail, ps.url, ps.local_path
             FROM playlists p LEFT JOIN playlist_songs ps ON ps.playlist_id = p.id
             ORDER BY p.id, ps.position",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?, row.get::<_, Option<String>>(4)?, row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?, row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<i64>>(8)?, row.get::<_, Option<String>>(9)?, row.get::<_, Option<String>>(10)?,
                row.get::<_, Option<String>>(11)?
            ))
        })?;
        let mut playlists: Vec<Playlist> = Vec::new();
        for row in rows {
            let (pid, name, created, sid, vid, title, artist, artist_id, dur, thumb, url, local) = row?;
            if !playlists.iter().any(|p: &Playlist| p.id == pid) {
                playlists.push(Playlist { id: pid, name, songs: vec![], created_at: created });
            }
            if let Some(_song_id) = sid {
                if let Some(p) = playlists.iter_mut().find(|p| p.id == pid) {
                    p.songs.push(Song {
                        id: vid.unwrap_or_default(), title: title.unwrap_or_default(),
                        artist: artist.unwrap_or_default(), artist_id: artist_id.filter(|s| !s.is_empty()),
                        duration: dur.unwrap_or(0), thumbnail: thumb.unwrap_or_default(),
                        url: url.unwrap_or_default(), local_path: local,
                    });
                }
            }
        }
        Ok(playlists)
    }

    pub fn delete_playlist(&self, id: i64) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM playlist_songs WHERE playlist_id = ?1", params![id])?;
        conn.execute("DELETE FROM playlists WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn add_song_to_playlist(&self, playlist_id: i64, song: &Song) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        // Skip if song already exists in this playlist
        let exists: bool = conn.query_row(
            "SELECT COUNT(*) FROM playlist_songs WHERE playlist_id = ?1 AND video_id = ?2",
            params![playlist_id, song.id],
            |row| row.get::<_, i64>(0),
        ).unwrap_or(0) > 0;
        if exists { return Ok(()); }
        let max_pos: i64 = conn.query_row("SELECT COALESCE(MAX(position), -1) FROM playlist_songs WHERE playlist_id = ?1", params![playlist_id], |row| row.get(0)).unwrap_or(-1);
        conn.execute("INSERT INTO playlist_songs (playlist_id, video_id, title, artist, artist_id, duration, thumbnail, url, local_path, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![playlist_id, song.id, song.title, song.artist, song.artist_id.as_deref().unwrap_or(""), song.duration, song.thumbnail, song.url, song.local_path, max_pos + 1])?;
        Ok(())
    }

    pub fn remove_song_from_playlist(&self, playlist_id: i64, video_id: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM playlist_songs WHERE playlist_id = ?1 AND video_id = ?2", params![playlist_id, video_id])?;
        Ok(())
    }

    // Favorites
    pub fn get_favorites(&self) -> SqlResult<Vec<Song>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT video_id, title, artist, artist_id, duration, thumbnail, url FROM favorites ORDER BY added_at DESC")?;
        let rows = stmt.query_map([], |row| {
            let aid: String = row.get(3)?;
            Ok(Song {
                id: row.get(0)?, title: row.get(1)?, artist: row.get(2)?,
                artist_id: if aid.trim().is_empty() { None } else { Some(aid.trim().to_string()) },
                duration: row.get(4)?, thumbnail: row.get(5)?, url: row.get(6)?, local_path: None,
            })
        })?;
        let mut songs = Vec::new();
        for row in rows {
            songs.push(row?);
        }
        Ok(songs)
    }

    pub fn add_favorite(&self, song: &Song) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("INSERT OR IGNORE INTO favorites (video_id, title, artist, artist_id, duration, thumbnail, url) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![song.id, song.title, song.artist, song.artist_id.as_deref().unwrap_or(""), song.duration, song.thumbnail, song.url])?;
        Ok(())
    }

    pub fn remove_favorite(&self, video_id: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM favorites WHERE video_id = ?1", params![video_id])?;
        Ok(())
    }

    pub fn is_favorite(&self, video_id: &str) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let result: Result<i64, _> = conn.query_row("SELECT COUNT(*) FROM favorites WHERE video_id = ?1", params![video_id], |row| row.get(0));
        Ok(result.unwrap_or(0) > 0)
    }

    // Queue
    pub fn save_queue(&self, songs: &[Song]) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM queue", [])?;
        for (i, song) in songs.iter().enumerate() {
            conn.execute("INSERT INTO queue (video_id, title, artist, artist_id, duration, thumbnail, url, local_path, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![song.id, song.title, song.artist, song.artist_id.as_deref().unwrap_or(""), song.duration, song.thumbnail, song.url, song.local_path, i as i64])?;
        }
        Ok(())
    }

    pub fn load_queue(&self) -> SqlResult<Vec<Song>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT video_id, title, artist, artist_id, duration, thumbnail, url, local_path FROM queue ORDER BY position")?;
        let rows = stmt.query_map([], |row| {
            let aid: String = row.get(3)?;
            Ok(Song {
                id: row.get(0)?, title: row.get(1)?, artist: row.get(2)?,
                artist_id: if aid.trim().is_empty() { None } else { Some(aid.trim().to_string()) },
                duration: row.get(4)?, thumbnail: row.get(5)?, url: row.get(6)?, local_path: row.get(7)?,
            })
        })?;
        let mut songs = Vec::new();
        for row in rows { songs.push(row?); }
        Ok(songs)
    }

    pub fn get_search_history(&self) -> SqlResult<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'search_history'")?;
        let result: Result<String, _> = stmt.query_row([], |row| row.get(0));
        match result {
            Ok(val) => {
                let items: Vec<String> = val.split('\n').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
                Ok(items)
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(vec![]),
            Err(e) => Err(e),
        }
    }

    pub fn push_search_history(&self, query: &str) -> SqlResult<()> {
        let mut items = self.get_search_history().unwrap_or_default();
        // Remove if already exists
        items.retain(|i| i != query);
        // Add to front
        items.insert(0, query.to_string());
        // Keep max 20
        items.truncate(20);
        self.set_setting("search_history", &items.join("\n"))
    }

    pub fn clear_search_history(&self) -> SqlResult<()> {
        self.set_setting("search_history", "")
    }

    pub fn get_setting(&self, key: &str) -> SqlResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        match conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |row| row.get(0)) {
            Ok(val) => Ok(Some(val)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)", params![key, value])?;
        Ok(())
    }
}
