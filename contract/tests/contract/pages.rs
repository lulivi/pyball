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

//! The `pages` area: the health check, the `/match` and `/manage` pages, their service
//! worker and manifests, and the files of `web/`, the icons overridable by `icons_dir`.

use pyball_contract::Core;
use reqwest::blocking::Response;
use serde_json::{Value, json};

const WEB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../web");

#[test]
fn the_root_is_a_health_check() {
    let core = Core::start();
    let reply: Value = core
        .page_request("GET", "/")
        .send()
        .unwrap()
        .json()
        .unwrap();
    assert_eq!(reply, json!({ "status": "ok" }));
}

#[test]
fn the_pages_are_the_web_html_files() {
    let core = Core::start();
    for (path, file) in [("/match", "match.html"), ("/manage", "manage.html")] {
        let response = with_cookie(&core, path);
        assert_eq!(response.status(), 200, "{path}");
        assert!(content_type(&response).starts_with("text/html"), "{path}");
        assert_eq!(response.bytes().unwrap(), web(file), "{path}");
    }
}

#[test]
fn the_service_worker_names_its_cache_after_the_version() {
    let core = Core::start();
    let response = get(&core, "/sw.js");
    assert_eq!(response.status(), 200);
    assert!(content_type(&response).contains("javascript"));
    let served = response.text().unwrap();
    let template = String::from_utf8(web("sw.js")).unwrap();
    let (before, after) = template.split_once("__VERSION__").unwrap();
    let version = served
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
        .expect("sw.js is web/sw.js with only its version filled in");
    assert!(
        !version.is_empty() && !version.contains(['\'', '\n']),
        "{version}"
    );
}

#[test]
fn the_manifests_are_labelled_in_the_club_language() {
    let core = Core::start_with_env(&[("PYBALL_CORE_LOCALE", "es_ES.UTF-8")]);
    for (page, label) in [("match", "Partido"), ("manage", "Gestión")] {
        let manifest: Value = get(&core, &format!("/manifest-{page}.json"))
            .json()
            .unwrap();
        assert_eq!(manifest["short_name"], format!("{label} Contrato"));
    }
}

#[test]
fn the_manifests_name_the_club_in_its_theme_colour() {
    let core = Core::start_with_env(&[("PYBALL_CORE_THEME_COLOR", "#123456")]);
    for (page, label) in [("match", "Match"), ("manage", "Management")] {
        let manifest: Value = get(&core, &format!("/manifest-{page}.json"))
            .json()
            .unwrap();
        assert_eq!(
            manifest,
            json!({
                "name": format!("PyBall – {label} Contrato"),
                "short_name": format!("{label} Contrato"),
                "id": format!("/{page}"),
                "scope": format!("/{page}"),
                "start_url": format!("/{page}"),
                "display": "standalone",
                "background_color": "#123456",
                "theme_color": "#123456",
                "icons": [
                    { "src": "/icons/icon-192.png", "sizes": "192x192", "type": "image/png" },
                    { "src": "/icons/icon-512.png", "sizes": "512x512", "type": "image/png" },
                ],
            })
        );
    }
}

#[test]
fn the_theme_colour_defaults_to_slate() {
    let core = Core::start();
    let manifest: Value = get(&core, "/manifest-match.json").json().unwrap();
    assert_eq!(manifest["theme_color"], "#0f172a");
}

#[test]
fn the_web_files_are_served_without_a_token() {
    let core = Core::start();
    for (path, kind) in [
        ("/js/api.js", "javascript"),
        ("/icons/icon-192.png", "image/png"),
        ("/favicon.ico", "icon"),
    ] {
        let response = get(&core, path);
        assert_eq!(response.status(), 200, "{path}");
        assert!(content_type(&response).contains(kind), "{path}");
        assert_eq!(response.bytes().unwrap(), web(&path[1..]), "{path}");
    }
    assert_eq!(get(&core, "/js/missing.js").status(), 404);
}

/// The test tooling of `web/` is not served.
#[test]
fn the_web_test_tooling_is_not_served() {
    let core = Core::start();
    for path in ["/package.json", "/vitest.config.js", "/tests/store.test.js"] {
        assert_eq!(with_cookie(&core, path).status(), 404, "{path}");
    }
}

/// `icons_dir` replaces the bundled icons: here `data/`, the only folder the workspace has.
#[test]
fn icons_dir_serves_the_icons_in_place_of_the_bundled_ones() {
    let core = Core::start_with_env(&[("PYBALL_CORE_ICONS_DIR", "data")]);
    let response = get(&core, "/icons/players.json");
    assert_eq!(response.status(), 200);
    let players = std::fs::read(core.data_path("players.json")).unwrap();
    assert_eq!(response.bytes().unwrap(), players);
    assert_eq!(get(&core, "/icons/icon-192.png").status(), 404);
    assert_eq!(get(&core, "/icons/..%2Fconfig.toml").status(), 404);
}

fn get(core: &Core, path: &str) -> Response {
    core.page_request("GET", path).send().unwrap()
}

fn with_cookie(core: &Core, path: &str) -> Response {
    let cookie = format!("pyball_manage_token={}", core.token());
    core.page_request("GET", path)
        .header(reqwest::header::COOKIE, cookie)
        .send()
        .unwrap()
}

fn content_type(response: &Response) -> String {
    response.headers()[reqwest::header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_owned()
}

fn web(file: &str) -> Vec<u8> {
    std::fs::read(format!("{WEB}/{file}")).unwrap()
}
