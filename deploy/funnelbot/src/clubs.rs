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

//! The clubs and their routing: the files under `enabled/` that Caddy imports.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

/// The clubs on this server.
pub struct Clubs {
    /// The directory with one directory per club.
    pub apps: PathBuf,
    /// Caddy's compose project, which holds `enabled/`.
    pub caddy: PathBuf,
    /// The `docker` command.
    pub docker: &'static str,
}

impl Clubs {
    /// The `(club, action)` of a button's callback data; `None` if it is not valid.
    ///
    /// `reset` gives an empty club; every other command names a club that exists.
    pub fn parse<'a>(&self, data: &'a str) -> Result<Option<(&'a str, &'a str)>> {
        if data == "reset" {
            return Ok(Some(("", "reset")));
        }
        let Some((club, action)) = data.rsplit_once(' ') else {
            return Ok(None);
        };
        let valid =
            matches!(action, "on" | "off" | "log") && self.list()?.iter().any(|c| c == club);
        Ok(valid.then_some((club, action)))
    }

    /// The club names: the non-hidden directories under `apps`, sorted.
    pub fn list(&self) -> Result<Vec<String>> {
        let mut clubs = names(&self.apps, Path::is_dir)
            .with_context(|| format!("cannot list {}", self.apps.display()))?;
        clubs.retain(|name| !name.starts_with('.'));
        clubs.sort();
        Ok(clubs)
    }

    /// The `PORT` in the club's `.env`; `None` if it is missing or not a number.
    pub fn port(&self, club: &str) -> Option<String> {
        let env = std::fs::read_to_string(self.apps.join(club).join(".env")).ok()?;
        let value = env.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "PORT").then(|| value.trim())
        })?;
        let number = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
        number.then(|| value.to_owned())
    }

    /// The clubs currently routed by Caddy.
    pub fn enabled(&self) -> Result<Vec<String>> {
        let dir = self.enabled_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        names(&dir, Path::is_file).with_context(|| format!("cannot list {}", dir.display()))
    }

    /// Route the club to its port; the message to show if that fails.
    pub fn switch_on(&self, club: &str) -> Result<Option<String>> {
        let Some(port) = self.port(club) else {
            return Ok(Some(format!("{club} no tiene un PORT válido en su .env.")));
        };
        let line = format!("import club {club} {port}\n");
        self.apply(BTreeMap::from([(
            self.enabled_dir().join(club),
            Some(line),
        )]))
    }

    /// Stop routing the club; the message to show if that fails.
    pub fn switch_off(&self, club: &str) -> Result<Option<String>> {
        self.apply(BTreeMap::from([(self.enabled_dir().join(club), None)]))
    }

    /// Stop routing every club, including leftovers of removed clubs.
    pub fn reset(&self) -> Result<Option<String>> {
        let dir = self.enabled_dir();
        let all = self.enabled()?.into_iter().map(|c| (dir.join(c), None));
        self.apply(all.collect())
    }

    /// The club's last 100 log lines, errors included.
    pub fn logs(&self, club: &str) -> Result<Vec<u8>> {
        let (mut reader, writer) = std::io::pipe()?;
        let mut command = Command::new(self.docker);
        command
            .args(["compose", "logs", "--tail", "100"])
            .current_dir(self.apps.join(club))
            .stdout(writer.try_clone()?)
            .stderr(writer);
        let mut child = command.spawn().context("cannot run docker")?;
        drop(command); // closes this process's ends of the pipe, so reading ends
        let mut logs = Vec::new();
        reader.read_to_end(&mut logs)?;
        child.wait()?;
        Ok(logs)
    }

    /// Where Caddy imports the routed clubs from.
    fn enabled_dir(&self) -> PathBuf {
        self.caddy.join("enabled")
    }

    /// Write each file's new content (`None` deletes it) and reload Caddy.
    ///
    /// If the reload fails, every file gets its previous content back, so the files keep
    /// describing what Caddy serves.
    fn apply(&self, changes: BTreeMap<PathBuf, Option<String>>) -> Result<Option<String>> {
        let mut previous = BTreeMap::new();
        for path in changes.keys() {
            previous.insert(path.clone(), read(path)?);
        }
        for (path, content) in &changes {
            write(path, content.as_deref())?;
        }
        if self.reload() {
            return Ok(None);
        }
        for (path, content) in &previous {
            write(path, content.as_deref())?;
        }
        Ok(Some(
            "Caddy no pudo recargar la configuración; no se ha cambiado nada.".into(),
        ))
    }

    /// Reload Caddy's configuration; whether it did.
    fn reload(&self) -> bool {
        Command::new(self.docker)
            .args(["compose", "exec", "-T", "caddy", "caddy", "reload"])
            .args(["--config", "/etc/caddy/Caddyfile"])
            .current_dir(&self.caddy)
            .status()
            .is_ok_and(|status| status.success())
    }
}

/// The names of the entries of `dir` that are `wanted`.
fn names(dir: &Path, wanted: fn(&Path) -> bool) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if wanted(&entry.path()) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(names)
}

/// The file's content; `None` if there is no file.
fn read(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

/// Give the file this content, or delete it.
fn write(path: &Path, content: Option<&str>) -> Result<()> {
    let written = match content {
        Some(content) => path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(path, content)),
        None => match std::fs::remove_file(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            result => result,
        },
    };
    written.with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
pub mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// A temporary server with three clubs, removed when dropped.
    pub struct Workspace(PathBuf);

    impl Workspace {
        /// Write the clubs: two with a port and one without.
        pub fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let root = std::env::temp_dir().join(format!("funnelbot-{}-{n}", std::process::id()));
            let apps = root.join("apps");
            for (club, env) in [
                ("tensores", "PORT=8000\n"),
                ("cucarachas", "IMAGE=x\nPORT=8001\n"),
            ] {
                fs::create_dir_all(apps.join(club)).unwrap();
                fs::write(apps.join(club).join(".env"), env).unwrap();
            }
            fs::create_dir(apps.join("noport")).unwrap();
            fs::create_dir(apps.join(".hidden")).unwrap();
            fs::write(apps.join("file.txt"), "").unwrap();
            fs::create_dir(root.join("caddy")).unwrap();
            Self(root)
        }

        /// The clubs, with `echo` for `docker`: every reload succeeds.
        pub fn clubs(&self) -> Clubs {
            Clubs {
                apps: self.0.join("apps"),
                caddy: self.0.join("caddy"),
                docker: "echo",
            }
        }
    }

    impl Drop for Workspace {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The `enabled/<club>` file's content.
    fn routed(clubs: &Clubs, club: &str) -> String {
        fs::read_to_string(clubs.enabled_dir().join(club)).unwrap()
    }

    #[test]
    fn lists_the_clubs_and_reads_their_ports() {
        let workspace = Workspace::new();
        let clubs = workspace.clubs();
        assert_eq!(clubs.list().unwrap(), ["cucarachas", "noport", "tensores"]);
        assert_eq!(clubs.port("cucarachas").as_deref(), Some("8001"));
        assert_eq!(clubs.port("noport"), None);
    }

    #[test]
    fn parses_only_known_commands_on_existing_clubs() {
        let workspace = Workspace::new();
        let parse = |data| workspace.clubs().parse(data).unwrap();
        assert_eq!(parse("tensores on"), Some(("tensores", "on")));
        assert_eq!(parse("cucarachas log"), Some(("cucarachas", "log")));
        assert_eq!(parse("reset"), Some(("", "reset")));
        for data in ["unknown on", "tensores restart", "../tensores on", "on"] {
            assert_eq!(parse(data), None, "{data}");
        }
    }

    #[test]
    fn switches_clubs_on_and_off() {
        let workspace = Workspace::new();
        let clubs = workspace.clubs();
        assert_eq!(clubs.switch_on("tensores").unwrap(), None);
        assert_eq!(routed(&clubs, "tensores"), "import club tensores 8000\n");
        assert!(clubs.switch_on("noport").unwrap().is_some());
        clubs.switch_on("cucarachas").unwrap();
        assert_eq!(clubs.switch_off("tensores").unwrap(), None);
        assert_eq!(clubs.enabled().unwrap(), ["cucarachas"]);
    }

    #[test]
    fn reset_deletes_every_file_including_removed_clubs() {
        let workspace = Workspace::new();
        let clubs = workspace.clubs();
        clubs.switch_on("tensores").unwrap();
        fs::write(clubs.enabled_dir().join("gone"), "import club gone 9000\n").unwrap();
        assert_eq!(clubs.reset().unwrap(), None);
        assert!(clubs.enabled().unwrap().is_empty());
    }

    #[test]
    fn a_failed_reload_restores_the_previous_files() {
        let workspace = Workspace::new();
        let mut clubs = workspace.clubs();
        clubs.switch_on("tensores").unwrap();
        clubs.docker = "false";
        assert!(clubs.switch_off("tensores").unwrap().is_some());
        assert!(clubs.switch_on("cucarachas").unwrap().is_some());
        assert_eq!(clubs.enabled().unwrap(), ["tensores"]);
        assert_eq!(routed(&clubs, "tensores"), "import club tensores 8000\n");
    }
}
