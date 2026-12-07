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

//! `--bootstrap`: a deployment workspace from `templates/`.

use std::fmt::Write as _;
use std::path::Path;

/// The `config.toml` template.
const CONFIG: &str = include_str!("../../templates/config.toml");
/// The `compose.yaml` template.
const COMPOSE: &str = include_str!("../../templates/compose.yaml");
/// The workspace's `README.md`.
const README: &str = include_str!("../../templates/docker_README.md");

/// Write `config.toml` at `config_path` and the rest of a workspace beside it, and return
/// what it did as the lines to print; `Err` lists the files that already exist.
pub fn init_workspace(config_path: &Path) -> Result<String, String> {
    let workspace = std::path::absolute(config_path).map_err(|e| e.to_string())?;
    let workspace = workspace.parent().unwrap_or(Path::new("/"));
    let config_path = workspace.join(config_path.file_name().unwrap_or("config.toml".as_ref()));
    let (compose, env, readme) = (
        workspace.join("compose.yaml"),
        workspace.join(".env"),
        workspace.join("README.md"),
    );
    let place = workspace.display();
    let taken: Vec<String> = [
        (&config_path, "config.toml"),
        (&compose, "compose.yaml"),
        (&env, ".env"),
    ]
    .into_iter()
    .filter(|(path, _)| path.exists())
    .map(|(_, name)| format!("Error: {name} already exists in {place}"))
    .collect();
    if !taken.is_empty() {
        return Err(taken.join("\n"));
    }
    let io = |e: std::io::Error| e.to_string();
    let mut out = format!("Bootstrapping pyball workspace in {place} ...\n");
    for dir in ["data", "data/meetups", "plugins"] {
        std::fs::create_dir_all(workspace.join(dir)).map_err(io)?;
        writeln!(out, "  Created  {dir}/").unwrap();
    }
    std::fs::write(&config_path, CONFIG).map_err(io)?;
    out.push_str("  Written  config.toml\n");
    std::fs::write(&compose, COMPOSE).map_err(io)?;
    out.push_str("  Written  compose.yaml\n");
    // SAFETY: getuid and getgid cannot fail and touch no memory.
    let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
    let env_text = format!("UID={uid}\nGID={gid}\nPORT=8000\nTAG=latest\n");
    std::fs::write(&env, env_text).map_err(io)?;
    out.push_str("  Written  .env\n");
    if readme.exists() {
        out.push_str("  Skipped  README.md (already exists)\n");
    } else {
        std::fs::write(&readme, README).map_err(io)?;
        out.push_str("  Written  README.md\n");
    }
    out.push_str(
        "\nNext steps:\n  1. Edit config.toml with your settings\n  \
         2. Edit .env -- set PORT to the local port you want to expose\n  \
         3. docker compose up -d\n",
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_templates_and_folders() {
        let dir = tempfile::tempdir().unwrap();
        let report = init_workspace(&dir.path().join("config.toml")).unwrap();
        assert!(report.contains("  Written  .env\n"));
        let read = |name: &str| std::fs::read_to_string(dir.path().join(name)).unwrap();
        assert_eq!(read("config.toml"), CONFIG);
        assert_eq!(read("compose.yaml"), COMPOSE);
        assert_eq!(read("README.md"), README);
        assert!(read(".env").ends_with("PORT=8000\nTAG=latest\n"));
        for folder in ["data/meetups", "plugins"] {
            assert!(dir.path().join(folder).is_dir());
        }
    }

    #[test]
    fn refuses_to_overwrite_and_keeps_a_readme() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".env"), "").unwrap();
        let error = init_workspace(&dir.path().join("config.toml")).unwrap_err();
        assert_eq!(
            error,
            format!("Error: .env already exists in {}", dir.path().display())
        );
        std::fs::remove_file(dir.path().join(".env")).unwrap();
        std::fs::write(dir.path().join("README.md"), "mine").unwrap();
        let report = init_workspace(&dir.path().join("config.toml")).unwrap();
        assert!(report.contains("Skipped  README.md"));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("README.md")).unwrap(),
            "mine"
        );
    }
}
