//! The log of the runner: the only thing that it remembers. Each event is one line, and is on the
//! disk before the runner goes on.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use super::RunError;
use crate::automation::controls::usable_log;

/// The log, open for reading and for adding.
#[derive(Debug)]
pub(super) struct Journal {
    path: PathBuf,
    file: File,
    events: Vec<Value>,
    /// How many bytes were read.
    read: u64,
    notes: Vec<String>,
}

/// The log while no other program can change it. Only so can an event be added.
pub(super) struct Locked<'a>(&'a mut Journal);

/// Opens a file that can hold data about people: only its owner can read it, and it only grows.
pub(super) fn private(path: &Path, is_new: bool) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).append(true).create(is_new);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let file = options.mode(0o600).open(path)?;
        // One that was there before may be open to others
        let mut rights = file.metadata()?.permissions();
        if rights.mode() & 0o077 != 0 {
            rights.set_mode(0o600);
            file.set_permissions(rights)?;
        }
        Ok(file)
    }
    #[cfg(not(unix))]
    options.open(path)
}

impl Journal {
    /// Opens the log. A new one is made only if `is_new` allows it.
    pub fn open(path: &Path, is_new: bool) -> Result<Self, RunError> {
        let was_there = path.exists();
        if !was_there && !is_new {
            let source = std::io::ErrorKind::NotFound.into();
            return Err(RunError::read(path)(source));
        }
        let file = private(path, is_new).map_err(RunError::write(path))?;
        if !was_there {
            let folder = path.parent().filter(|one| !one.as_os_str().is_empty());
            let folder = folder.unwrap_or_else(|| Path::new("."));
            // Not every system can do this for a folder
            let _ = File::open(folder).and_then(|folder| folder.sync_all());
        }
        let mut journal = Self {
            path: path.to_owned(),
            file,
            events: Vec::new(),
            read: 0,
            notes: Vec::new(),
        };
        journal.locked(|_| Ok(()))?;
        Ok(journal)
    }

    /// The events that were read, the oldest first.
    pub fn events(&self) -> &[Value] {
        &self.events
    }

    /// What was put right in the log.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Reads what other programs added, and does `work` while they cannot add anything.
    pub fn locked<T>(
        &mut self,
        work: impl FnOnce(&mut Locked<'_>) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        self.file.lock().map_err(RunError::write(&self.path))?;
        let done = self.refresh().and_then(|()| work(&mut Locked(self)));
        let free = self.file.unlock().map_err(RunError::write(&self.path));
        let done = done?;
        free.map(|()| done)
    }

    fn refresh(&mut self) -> Result<(), RunError> {
        let mut new = Vec::new();
        let read = self.file.seek(SeekFrom::Start(self.read));
        let read = read.and_then(|_| self.file.read_to_end(&mut new));
        read.map_err(RunError::read(&self.path))?;
        let length = self.file.metadata().map_err(RunError::read(&self.path))?;
        if length.len() < self.read {
            return Err(RunError::unusable("the log", "became shorter"));
        }
        if new.is_empty() {
            return Ok(());
        }
        let whole = new.iter().rposition(|byte| *byte == b'\n');
        let whole = whole.map_or(0, |last| last + 1);
        let (lines, rest) = new.split_at(whole);
        self.take(lines)?;
        if rest.is_empty() {
            return Ok(());
        }
        // Whoever writes holds the lock, so this one died before the line was whole
        if serde_json::from_slice::<Value>(rest).is_ok_and(|one| one.is_object()) {
            self.append(b"\n")?;
            self.take(rest)?;
            self.read += 1;
            return Ok(());
        }
        self.move_away(rest)
    }

    /// Takes whole lines over.
    fn take(&mut self, lines: &[u8]) -> Result<(), RunError> {
        let mut events = Vec::new();
        for line in lines.split(|byte| *byte == b'\n') {
            if line.trim_ascii().is_empty() {
                continue;
            }
            let number = self.events.len() + events.len() + 1;
            let event: Value = serde_json::from_slice(line).map_err(|error| {
                RunError::unusable(&format!("event {number} of the log"), &error.to_string())
            })?;
            events.push(event);
        }
        self.events.extend(events);
        usable_log(&self.events)?;
        self.read += u64::try_from(lines.len()).unwrap_or(u64::MAX);
        Ok(())
    }

    fn move_away(&mut self, rest: &[u8]) -> Result<(), RunError> {
        let mut torn = self.path.clone().into_os_string();
        torn.push(".torn");
        let torn = PathBuf::from(torn);
        let file = private(&torn, true);
        let saved = file.and_then(|mut file| {
            file.write_all(rest)?;
            file.write_all(b"\n")?;
            file.sync_all()
        });
        saved.map_err(RunError::write(&torn))?;
        let cut = self.file.set_len(self.read);
        let cut = cut.and_then(|()| self.file.sync_all());
        cut.map_err(RunError::write(&self.path))?;
        self.notes.push(format!(
            "the last line of the log was incomplete, and is in '{}' now",
            torn.display()
        ));
        Ok(())
    }

    fn append(&mut self, bytes: &[u8]) -> Result<(), RunError> {
        let written = self.file.write_all(bytes);
        let written = written.and_then(|()| self.file.sync_data());
        written.map_err(RunError::write(&self.path))
    }
}

impl Locked<'_> {
    pub fn events(&self) -> &[Value] {
        &self.0.events
    }

    /// Tells the person which cases did not begin.
    pub fn note_left_out(&mut self, cases: &[(&str, Map<String, Value>)]) {
        let names: Vec<&str> = cases.iter().map(|one| one.0).collect();
        if !names.is_empty() {
            let names = names.join(", ");
            let note = format!("everything is stopped, so these cases did not begin: {names}");
            self.0.notes.push(note);
        }
    }

    /// The time now, or that of the last event if the clock went back.
    pub fn now(&self) -> Timestamp {
        let now = Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default();
        let times = self.events().iter();
        let times = times.filter_map(|one| one["at"].as_str()?.parse().ok());
        times.max().unwrap_or(now).max(now)
    }

    /// Adds an event. It is on the disk when this returns. `more` can hold the time of it.
    pub fn add(
        &mut self,
        kind: &str,
        case: Option<&str>,
        more: &Map<String, Value>,
    ) -> Result<(), RunError> {
        let now = || json!(self.now().to_string());
        let mut event = Map::new();
        event.insert("at".to_owned(), more.get("at").cloned().unwrap_or_else(now));
        event.extend(case.map(|case| ("case".to_owned(), json!(case))));
        event.insert("event".to_owned(), json!(kind));
        for (name, value) in more {
            event.entry(name).or_insert_with(|| value.clone());
        }
        let event = Value::Object(event);
        let line = format!("{event}\n");
        self.0.append(line.as_bytes())?;
        self.0.read += u64::try_from(line.len()).unwrap_or(u64::MAX);
        self.0.events.push(event);
        Ok(())
    }
}
