// Copyright (c) 2026 Luis Liñán
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! The zip of a club: `data/` and a part of `config.toml`, to download and to restore.
//!
//! An export holds `data/` (without `data/backups/`) and a `config.toml` that is either the
//! club's keys alone, the editable settings: no token, no address or port, no alert and no
//! plugin `command` or `scopes`, or, for the export with secrets, the whole file. An import
//! replaces `data/` entirely, once the zip passed [`read`], after saving the folder it
//! replaces to `data/backups/`; the zip's `config.toml` is only read, for [`crate::settings`] to apply.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use chrono::Local;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::config::{EDITABLE_CORE, plugin_key_editable};
use crate::data::{LegacyStats, Player, SIGNUP_CLAIMS, parse_meetup};

/// The most bytes a zip may hold once unpacked, so a small zip cannot fill the disk.
pub const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
/// The most files a zip may hold.
const MAX_FILES: usize = 100_000;
/// The `data/` folder the zip keeps its files under.
const DATA: &str = "data";
/// The folder of `data/` import saves the replaced folder to, and exports leave out.
const BACKUPS: &str = "backups";
/// The folder of `data/` an import unpacks into before replacing anything.
const STAGING: &str = ".import";
/// What `data/` may hold at its top, besides `meetups/` and the folders below.
const TOP_FILES: [&str; 3] = ["players.json", "legacy_stats.json", "events.jsonl"];
/// The folders of `data/` a zip may hold.
const TOP_DIRS: [&str; 3] = ["meetups", "lang", "plugins"];
/// The comment an export without secrets starts with.
const EXPORT_NOTE: &str =
    "# Exported without secrets. Left out on purpose: tokens, base_url, ports,
# data_dir, icons_dir, alerts, and each plugin's command and scopes.
# They stay below as blank commented lines: set them in the config.toml of the
# server you restore this to.";

/// Why a zip was refused, or a folder could not be read or written.
#[derive(Debug, PartialEq)]
pub struct ArchiveError {
    /// A short, stable code the pages translate.
    pub code: &'static str,
    /// The file or reason it concerns.
    pub detail: String,
}

/// A zip unpacked in memory and checked: each path below `data/`, with its bytes.
#[derive(Debug, Default)]
pub struct Unpacked {
    /// The files, by path relative to `data/`.
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    /// The text of the zip's `config.toml`, when it has one.
    pub config: Option<String>,
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl From<io::Error> for ArchiveError {
    fn from(e: io::Error) -> Self {
        Self::new("io", e)
    }
}

impl From<zip::result::ZipError> for ArchiveError {
    fn from(e: zip::result::ZipError) -> Self {
        Self::new("invalid_zip", e)
    }
}

impl ArchiveError {
    /// The error `code`, for `detail`.
    fn new(code: &'static str, detail: impl fmt::Display) -> Self {
        Self {
            code,
            detail: detail.to_string(),
        }
    }
}

/// The zip of `data` and of `config`, the text of `config.toml`; `secrets` keeps all of it.
pub fn export(data: &Path, config: &str, secrets: bool) -> Result<Vec<u8>, ArchiveError> {
    let config = if secrets {
        config.to_owned()
    } else {
        without_secrets(config)?
    };
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    zip.start_file("config.toml", options)?;
    zip.write_all(config.as_bytes())?;
    for (path, name) in list(data, true)? {
        zip.start_file(format!("{DATA}/{name}"), options)?;
        zip.write_all(&std::fs::read(path)?)?;
    }
    Ok(zip.finish()?.into_inner())
}

/// Unpack and check a zip: its paths stay inside `data/`, its layout is the one exports
/// make and its JSON files are the ones the core reads. Nothing is written.
pub fn read(bytes: &[u8]) -> Result<Unpacked, ArchiveError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    if zip.len() > MAX_FILES {
        return Err(ArchiveError::new("too_large", zip.len()));
    }
    let mut unpacked = Unpacked::default();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut file = zip.by_index(i)?;
        let name = file
            .name()
            .map_or_else(|_| String::new(), |n| n.into_owned());
        if file.is_symlink() || name.contains('\\') {
            return Err(ArchiveError::new("unsafe_path", name));
        }
        let Some(path) = file.enclosed_name() else {
            return Err(ArchiveError::new("unsafe_path", name));
        };
        if path == Path::new("config.toml") {
            let mut text = String::new();
            (&mut file).take(MAX_UNPACKED).read_to_string(&mut text)?;
            unpacked.config = Some(text);
            continue;
        }
        if file.is_dir() {
            continue;
        }
        let Ok(inner) = path.strip_prefix(DATA) else {
            return Err(ArchiveError::new("unexpected_file", name));
        };
        check_layout(inner).map_err(|_| ArchiveError::new("unexpected_file", &name))?;
        total += file.size();
        if total > MAX_UNPACKED {
            return Err(ArchiveError::new("too_large", name));
        }
        let mut content = Vec::new();
        file.take(MAX_UNPACKED).read_to_end(&mut content)?;
        check_content(inner, &content).map_err(|e| ArchiveError::new("invalid_data", e))?;
        unpacked.files.insert(inner.to_owned(), content);
    }
    if unpacked.files.is_empty() {
        return Err(ArchiveError::new("empty", "no data/ files"));
    }
    Ok(unpacked)
}

/// Replace every file of `data` with `unpacked`, after saving the current ones to
/// `data/backups/<date>.zip`; the folders `backups` and `.import` themselves and the claims
/// of the signup page stay. The new
/// files are written beside the old ones first, so a failure before the swap changes nothing.
pub fn replace(data: &Path, unpacked: &Unpacked) -> Result<PathBuf, ArchiveError> {
    let backup = save_backup(data)?;
    let staging = data.join(STAGING);
    let _ = std::fs::remove_dir_all(&staging);
    for (path, content) in &unpacked.files {
        let target = staging.join(path);
        std::fs::create_dir_all(target.parent().unwrap_or(&staging))?;
        std::fs::write(target, content)?;
    }
    for entry in std::fs::read_dir(data)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == BACKUPS || name == STAGING || holds_claims(&name.to_string_lossy()) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(entry.path())?;
        } else {
            std::fs::remove_file(entry.path())?;
        }
    }
    for entry in std::fs::read_dir(&staging)? {
        let entry = entry?;
        std::fs::rename(entry.path(), data.join(entry.file_name()))?;
    }
    std::fs::remove_dir_all(&staging)?;
    Ok(backup)
}

/// Save the files of `data` to a new zip in `data/backups/`, named after the time.
fn save_backup(data: &Path) -> Result<PathBuf, ArchiveError> {
    let dir = data.join(BACKUPS);
    std::fs::create_dir_all(&dir)?;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, name) in list(data, true)? {
        zip.start_file(format!("{DATA}/{name}"), SimpleFileOptions::default())?;
        zip.write_all(&std::fs::read(path)?)?;
    }
    let bytes = zip.finish()?.into_inner();
    let mut path = dir.join(format!("{}.zip", Local::now().format("%Y-%m-%dT%H-%M-%S")));
    let mut n = 1;
    while path.exists() {
        path.set_file_name(format!(
            "{}-{n}.zip",
            Local::now().format("%Y-%m-%dT%H-%M-%S")
        ));
        n += 1;
    }
    std::fs::write(&path, bytes)?;
    Ok(path)
}

/// Every file under `data`, with its `/`-separated path relative to it, leaving out the
/// backups and the staging folder when `skip` is set, and the claims of the signup page
/// always.
fn list(data: &Path, skip: bool) -> Result<Vec<(PathBuf, String)>, ArchiveError> {
    let mut files = vec![];
    let mut pending = vec![data.to_owned()];
    while let Some(dir) = pending.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let path = entry?.path();
            let relative = path.strip_prefix(data).unwrap_or(&path);
            if skip && dir == data && relative.starts_with(BACKUPS) || relative.starts_with(STAGING)
            {
                continue;
            }
            if dir == data && holds_claims(&relative.to_string_lossy()) {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() {
                let name = relative
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                files.push((path, name));
            }
        }
    }
    files.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(files)
}

/// Whether the file `name` of `data/` holds claims of the signup page: their file, or what a
/// crash left of writing it.
fn holds_claims(name: &str) -> bool {
    name.starts_with(SIGNUP_CLAIMS)
}

/// Whether `path`, below `data/`, is somewhere the core keeps files.
fn check_layout(path: &Path) -> Result<(), ()> {
    let parts: Vec<_> = path.components().collect();
    if parts.iter().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(());
    }
    let top = parts[0].as_os_str().to_string_lossy();
    match parts.len() {
        1 if TOP_FILES.contains(&top.as_ref()) => Ok(()),
        n if n > 1 && TOP_DIRS.contains(&top.as_ref()) => Ok(()),
        _ => Err(()),
    }
}

/// Parse the files of `data/` the core reads, so a broken one is refused before the swap.
fn check_content(path: &Path, content: &[u8]) -> Result<(), String> {
    let name = path.to_string_lossy();
    let show = |e: serde_json::Error| format!("{name}: {e}");
    if path == Path::new("players.json") {
        #[derive(serde::Deserialize)]
        struct Players {
            #[serde(default)]
            #[allow(dead_code)]
            players: Vec<Player>,
        }
        serde_json::from_slice::<Players>(content).map_err(show)?;
    } else if path == Path::new("legacy_stats.json") {
        serde_json::from_slice::<LegacyStats>(content).map_err(show)?;
    } else if path == Path::new("events.jsonl") {
        for line in content.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            serde_json::from_slice::<serde_json::Value>(line).map_err(show)?;
        }
    } else if path.starts_with("meetups") && path.extension().is_some_and(|e| e == "json") {
        let value = serde_json::from_slice(content).map_err(show)?;
        if parse_meetup(value, 0).map_err(show)?.is_none() {
            return Err(format!("{name}: holds no meetup"));
        }
    }
    Ok(())
}

/// `text` with what an export without secrets leaves out, rewritten as TOML. A comment on
/// top says so, and each key left out stays as a blank commented line in its table, so
/// whoever restores it sees where to set it and nothing starts with it.
fn without_secrets(text: &str) -> Result<String, ArchiveError> {
    let mut config: toml::Table = text.parse().map_err(|e| ArchiveError::new("config", e))?;
    let mut omitted: Vec<(String, Vec<String>)> = vec![];
    if let Some(pyball) = config.get_mut("pyball").and_then(|v| v.as_table_mut()) {
        if let Some(alerts) = pyball
            .remove("alerts")
            .and_then(|v| v.try_into::<toml::Table>().ok())
        {
            for (name, table) in alerts {
                let keys = table.as_table().map(|t| t.iter().map(blank).collect());
                omitted.push((format!("pyball.alerts.{name}"), keys.unwrap_or_default()));
            }
        }
        if let Some(core) = pyball.get_mut("core").and_then(|v| v.as_table_mut()) {
            let secret = |k: &str| !EDITABLE_CORE.contains(&k);
            omitted.push(("pyball.core".to_owned(), take(core, secret)));
        }
        if let Some(plugins) = pyball.get_mut("plugins").and_then(|v| v.as_table_mut()) {
            for (name, plugin) in plugins.iter_mut() {
                let Some(table) = plugin.as_table_mut() else {
                    continue;
                };
                let secret = |k: &str| !plugin_key_editable(k);
                omitted.push((format!("pyball.plugins.{name}"), take(table, secret)));
                *plugin = crate::config::without_tokens(plugin);
            }
        }
    }
    let mut body = toml::to_string(&config).map_err(|e| ArchiveError::new("config", e))?;
    for (path, keys) in omitted.iter().filter(|(_, keys)| !keys.is_empty()) {
        let comments: String = keys.iter().map(|k| format!("# {k}\n")).collect();
        let header = format!("[{path}]\n");
        match body
            .find(&format!("\n{header}"))
            .or(body.starts_with(&header).then_some(0))
        {
            Some(at) => {
                let end = body[at..].find(&header).unwrap() + at + header.len();
                body.insert_str(end, &comments);
            }
            None => body.push_str(&format!("\n# {header}{comments}")),
        }
    }
    Ok(format!("{EXPORT_NOTE}\n{body}"))
}

/// Remove from `table` the keys `secret` picks, and return each as a blank commented line.
fn take(table: &mut toml::Table, secret: impl Fn(&str) -> bool) -> Vec<String> {
    let lines = table.iter().filter(|(k, _)| secret(k)).map(blank).collect();
    table.retain(|k, _| !secret(k));
    lines
}

/// `key = <blank>` for an entry of a table: an empty value of the same kind.
fn blank((key, value): (&String, &toml::Value)) -> String {
    let empty = match value {
        toml::Value::Array(_) => "[]",
        toml::Value::Table(_) => "{}",
        _ => "\"\"",
    };
    format!("{key} = {empty}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A club's `config.toml` with a token, a plugin and an alert.
    const CONFIG: &str = r#"[pyball.core]
name = "Club"
base_url = "https://club"
api_port = 8000
listen_address = "127.0.0.1"
manage_token = "m"
match_token = "x"

[pyball.plugins.tg]
command = ["./tg"]
scopes = ["a"]
chat_id = 5
bot_token = "t"

[pyball.alerts.telegram]
bot_token = "t"
"#;

    /// The smallest meetup the core reads.
    const MEETUP: &str = r#"{"id": "11111111-1111-4111-8111-111111111111",
        "date": "2026-01-01T20:00:00", "capacity": 10}"#;

    /// A data folder with a player, a meetup, a plugin file and an old backup.
    fn data() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (path, text) in [
            ("players.json", r#"{"players": []}"#),
            ("meetups/20260101T2000.json", MEETUP),
            ("plugins/tg/state.json", "{}"),
            ("backups/old.zip", "x"),
        ] {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            std::fs::write(root.join(path), text).unwrap();
        }
        dir
    }

    /// A zip holding `files`, as `(name, content)`.
    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    /// The names inside a zip.
    fn names(bytes: &[u8]) -> Vec<String> {
        let zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
        zip.file_names().map(|n| n.unwrap().into_owned()).collect()
    }

    #[test]
    fn a_backup_in_the_same_second_as_another_keeps_both() {
        let dir = data();
        let backups = dir.path().join(BACKUPS);
        // The backups of this second and the next, should the clock tick meanwhile.
        let now = Local::now();
        let taken: Vec<PathBuf> = [now, now + chrono::Duration::seconds(1)]
            .iter()
            .map(|t| backups.join(format!("{}.zip", t.format("%Y-%m-%dT%H-%M-%S"))))
            .collect();
        for path in &taken {
            std::fs::write(path, "taken").unwrap();
        }
        let saved = save_backup(dir.path()).unwrap();
        assert!(!taken.contains(&saved), "{saved:?} overwrote a backup");
        for path in &taken {
            assert_eq!(std::fs::read_to_string(path).unwrap(), "taken");
        }
        assert!(
            saved
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("-1.zip")
        );
    }

    #[test]
    fn an_export_without_secrets_keeps_the_data_and_only_the_club_keys() {
        let dir = data();
        let bytes = export(dir.path(), CONFIG, false).unwrap();
        let mut names = names(&bytes);
        names.sort();
        assert_eq!(
            names,
            [
                "config.toml",
                "data/meetups/20260101T2000.json",
                "data/players.json",
                "data/plugins/tg/state.json",
            ]
        );
        let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut config = String::new();
        zip.by_name("config.toml")
            .unwrap()
            .read_to_string(&mut config)
            .unwrap();
        assert!(config.contains("name = \"Club\"") && config.contains("chat_id = 5"));
        let active: Vec<_> = config.lines().filter(|l| !l.starts_with('#')).collect();
        for secret in [
            "token",
            "base_url",
            "api_port",
            "listen_address",
            "command",
            "scopes",
            "alerts",
        ] {
            assert!(
                !active.iter().any(|l| l.contains(secret)),
                "{secret} active: {config}"
            );
        }
        for value in [
            "https://club",
            "8000",
            "127.0.0.1",
            "\"m\"",
            "\"x\"",
            "./tg",
            "\"t\"",
        ] {
            assert!(!config.contains(value), "{value} leaked: {config}");
        }
        for blank in [
            "# manage_token = \"\"",
            "# base_url = \"\"",
            "# command = []",
            "# scopes = []",
            "# bot_token = \"\"",
            "# [pyball.alerts.telegram]",
        ] {
            assert!(config.contains(blank), "{blank} missing: {config}");
        }
        assert!(config.starts_with("# Exported without secrets."));
        assert!(config.parse::<toml::Table>().is_ok());
    }

    #[test]
    fn an_export_without_secrets_drops_a_token_in_a_plugins_subtable() {
        let config = "[pyball.plugins.tg]\ncommand = [\"x\"]\nchat_id = 5\n\n\
                      [pyball.plugins.tg.telegram]\nbot_token = \"secret\"\nchat = 1\n";
        let text = without_secrets(config).unwrap();
        assert!(
            !text.contains("bot_token") && text.contains("chat = 1"),
            "{text}"
        );
    }

    #[test]
    fn an_export_with_secrets_keeps_the_whole_config() {
        let dir = data();
        let bytes = export(dir.path(), CONFIG, true).unwrap();
        let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut config = String::new();
        zip.by_name("config.toml")
            .unwrap()
            .read_to_string(&mut config)
            .unwrap();
        assert_eq!(config, CONFIG);
    }

    #[test]
    fn an_export_reads_back_as_the_same_files() {
        let dir = data();
        let unpacked = read(&export(dir.path(), CONFIG, false).unwrap()).unwrap();
        let paths: Vec<_> = unpacked.files.keys().map(PathBuf::as_path).collect();
        assert_eq!(
            paths,
            [
                "meetups/20260101T2000.json",
                "players.json",
                "plugins/tg/state.json"
            ]
            .map(Path::new)
        );
    }

    #[test]
    fn a_meetup_without_capacity_is_read_as_the_core_reads_it() {
        let old = r#"{"id": "11111111-1111-4111-8111-111111111111",
            "date": "2026-01-01T20:00", "players": []}"#;
        let zip = zip_of(&[("data/meetups/20260101T2000.json", old)]);
        assert!(read(&zip).is_ok());
    }

    #[test]
    fn a_malicious_or_malformed_zip_is_refused() {
        for (files, code) in [
            (vec![("data/../../etc/passwd", "x")], "unsafe_path"),
            (vec![("/etc/passwd", "x")], "unexpected_file"),
            (vec![("data\\players.json", "{}")], "unsafe_path"),
            (vec![("other/players.json", "{}")], "unexpected_file"),
            (vec![("data/evil.sh", "x")], "unexpected_file"),
            (vec![("data/backups/a.zip", "x")], "unexpected_file"),
            (vec![("data/players.json", "not json")], "invalid_data"),
            (vec![("data/meetups/a.json", "{}")], "invalid_data"),
            (vec![("config.toml", "")], "empty"),
        ] {
            assert_eq!(read(&zip_of(&files)).unwrap_err().code, code, "{files:?}");
        }
        assert_eq!(read(b"not a zip").unwrap_err().code, "invalid_zip");
    }

    #[test]
    fn replacing_swaps_the_files_and_backs_up_the_old_ones() {
        let dir = data();
        let unpacked = read(&zip_of(&[("data/players.json", r#"{"players": []}"#)])).unwrap();
        let backup = replace(dir.path(), &unpacked).unwrap();
        assert!(dir.path().join("players.json").exists());
        assert!(!dir.path().join("meetups").exists());
        assert!(!dir.path().join("plugins").exists());
        assert!(!dir.path().join(STAGING).exists());
        assert!(dir.path().join("backups/old.zip").exists());
        let old = names(&std::fs::read(backup).unwrap());
        assert!(old.contains(&"data/meetups/20260101T2000.json".to_owned()));
        assert!(!old.iter().any(|n| n.contains("backups")));
    }

    #[test]
    fn the_claims_of_the_signup_page_stay_on_their_server() {
        let dir = data();
        let claims = dir.path().join(SIGNUP_CLAIMS);
        std::fs::write(&claims, "[]").unwrap();
        let zip = export(dir.path(), "", true).unwrap();
        assert!(!names(&zip).iter().any(|n| n.contains(SIGNUP_CLAIMS)));
        replace(dir.path(), &read(&zip).unwrap()).unwrap();
        assert_eq!(std::fs::read_to_string(claims).unwrap(), "[]");
        let foreign = zip_of(&[("data/signup_claims.json", "[]")]);
        assert_eq!(read(&foreign).unwrap_err().code, "unexpected_file");
    }
}
