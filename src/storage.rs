use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use rusqlite::{Connection, params};

use crate::{
    model::{Project, Thread, ThreadStatus},
    theme,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Storage {
    db: Connection,
    _lock: File,
}

impl Storage {
    pub fn open() -> Result<Self> {
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| std::env::home_dir().map(|path| path.join(".local/share")))
            .ok_or("Could not locate the user data directory")?;
        Self::open_at(&data_home.join("rex"))
    }

    fn open_at(directory: &Path) -> Result<Self> {
        fs::create_dir_all(directory)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("instance.lock"))?;
        lock.try_lock()
            .map_err(|error| format!("Could not lock Rex data: {error}"))?;
        let db = Connection::open(directory.join("rex.sqlite3"))?;
        db.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS projects (
                 id INTEGER PRIMARY KEY,
                 root BLOB NOT NULL UNIQUE
             );
             CREATE TABLE IF NOT EXISTS threads (
                 id INTEGER PRIMARY KEY,
                 project INTEGER NOT NULL REFERENCES projects(id),
                 state TEXT NOT NULL
             );",
        )?;
        Ok(Self { db, _lock: lock })
    }

    pub fn load(&mut self) -> Result<(Vec<Project>, Vec<Thread>)> {
        let mut projects = Vec::new();
        let mut statement = self
            .db
            .prepare("SELECT id, root FROM projects ORDER BY id")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let id = usize::try_from(row.get::<_, i64>(0)?)?;
            if id != projects.len() {
                return Err("Unexpected project ID".into());
            }
            let root = decode_path(row.get(1)?)?;
            projects.push(project_for_folder(root));
        }
        drop(rows);
        drop(statement);

        let transaction = self.db.transaction()?;
        let mut threads = Vec::new();
        {
            let mut statement =
                transaction.prepare("SELECT state FROM threads ORDER BY id DESC")?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let state: String = row.get(0)?;
                threads.push(serde_json::from_str::<Thread>(&state)?);
            }
        }
        for thread in &mut threads {
            if thread.status == ThreadStatus::Working {
                thread.interrupt();
                save_thread(&transaction, thread)?;
            }
        }
        transaction.commit()?;
        Ok((projects, threads))
    }

    pub fn save_project(&self, id: usize, root: &Path) -> Result<()> {
        self.db.execute(
            "INSERT INTO projects (id, root) VALUES (?1, ?2)",
            params![i64::try_from(id)?, encode_path(root)],
        )?;
        Ok(())
    }

    pub fn save_thread(&self, thread: &Thread) -> Result<()> {
        save_thread(&self.db, thread)
    }
}

fn save_thread(db: &Connection, thread: &Thread) -> Result<()> {
    db.execute(
        "INSERT INTO threads (id, project, state) VALUES (?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET state = excluded.state",
        params![
            i64::try_from(thread.id)?,
            i64::try_from(thread.project)?,
            serde_json::to_string(thread)?
        ],
    )?;
    Ok(())
}

pub fn project_for_folder(root: PathBuf) -> Project {
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    Project {
        initials: name.chars().take(2).collect::<String>().to_uppercase(),
        name,
        root,
        fg: theme::primary(),
        bg: theme::raised(),
    }
}

#[cfg(unix)]
fn encode_path(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(unix)]
fn decode_path(bytes: Vec<u8>) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Ok(std::ffi::OsString::from_vec(bytes).into())
}

#[cfg(windows)]
fn encode_path(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(windows)]
fn decode_path(bytes: Vec<u8>) -> Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    if bytes.len() % 2 != 0 {
        return Err("Invalid saved path".into());
    }
    let wide: Vec<_> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    Ok(std::ffi::OsString::from_wide(&wide).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Message;

    #[test]
    fn restores_existing_and_interrupted_threads_even_when_project_is_missing() {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("project");
        let data = directory.path().join("data");
        fs::create_dir(&project).unwrap();

        let mut db = Storage::open_at(&data).unwrap();
        assert!(db.load().unwrap().0.is_empty());
        assert!(Storage::open_at(&data).is_err());
        db.save_project(0, &project).unwrap();
        {
            let mut thread = Thread {
                id: 1,
                project: 0,
                title: "First task".into(),
                branch: String::new(),
                updated: "now".into(),
                status: ThreadStatus::Done,
                settled: false,
                messages: vec![Message::Assistant("Partial answer".into())],
                opencode_session: Some("ses_original".into()),
                session_missing: false,
            };
            db.save_thread(&thread).unwrap();
            thread.id = 2;
            thread.status = ThreadStatus::Working;
            db.save_thread(&thread).unwrap();
        }
        drop(db);
        fs::remove_dir(&project).unwrap();

        let mut db = Storage::open_at(&data).unwrap();
        let (projects, threads) = db.load().unwrap();
        assert_eq!(projects[0].root, project);
        assert!(threads[0].status == ThreadStatus::Interrupted);
        assert!(threads[1].status == ThreadStatus::Done);
        assert_eq!(threads[0].opencode_session.as_deref(), Some("ses_original"));
        assert!(
            matches!(&threads[0].messages[0], Message::Assistant(text) if text == "Partial answer")
        );
        assert!(matches!(&threads[0].messages[1], Message::Notice(_)));
        assert_eq!(db.load().unwrap().1[0].messages.len(), 2);
    }
}
