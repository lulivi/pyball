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

//! Loading and saving every `data/` file gives what the Python core writes:
//! `tests/fixtures/expected/` is its re-save of `tests/fixtures/data/`, made with
//! `tests/fixtures/regenerate.py`.

use std::fs;
use std::path::Path;

use pyball::data::{DataDir, PyDateTime};
use pyball::events::EventLog;

#[test]
fn every_fixture_round_trips_to_the_python_core_bytes() {
    round_trip(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"));
}

/// Round-trip a club's backup: `PYBALL_ROUNDTRIP_DIR` holds its `data/`, and `expected/`
/// from `regenerate.py <dir>`.
#[test]
#[ignore = "needs PYBALL_ROUNDTRIP_DIR"]
fn a_backup_round_trips_to_the_python_core_bytes() {
    let dir = std::env::var("PYBALL_ROUNDTRIP_DIR").expect("set PYBALL_ROUNDTRIP_DIR");
    round_trip(Path::new(&dir));
}

#[test]
fn legacy_stats_load_and_count_assists() {
    let data = DataDir::new(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/data"),
        10,
    );
    let stats = data.legacy_stats().unwrap();
    let jose = "00000000-0000-4000-8000-000000000002";
    assert_eq!(stats.assists(jose, None), 3);
    let since = PyDateTime::parse("2025-05-01T00:00").unwrap().0;
    assert_eq!(stats.assists(jose, Some(since)), 1);
    assert_eq!(stats.assists("nobody", None), 0);
}

#[test]
fn a_missing_data_dir_reads_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    let data = DataDir::new(dir.path().join("data"), 10);
    assert_eq!(data.players().unwrap(), []);
    assert_eq!(data.meetups().unwrap(), []);
    assert_eq!(data.legacy_stats().unwrap().players.len(), 0);
}

fn round_trip(dir: &Path) {
    let work = tempfile::tempdir().unwrap();
    copy_dir(&dir.join("data"), work.path());
    let data = DataDir::new(work.path(), 10);
    data.save_players(&data.players().unwrap()).unwrap();
    let meetups = data.meetups().unwrap();
    assert!(meetups.windows(2).all(|w| w[0].date <= w[1].date));
    for meetup in &meetups {
        assert_eq!(
            data.meetup_at(meetup.date.0).unwrap().as_ref(),
            Some(meetup)
        );
        data.save_meetup(meetup).unwrap();
    }
    data.legacy_stats().unwrap();
    let events = work.path().join("events.jsonl");
    if events.exists() {
        let lines = fs::read_to_string(&events).unwrap().lines().count();
        assert_eq!(EventLog::open(&events).unwrap().last_id(), lines as u64);
    }
    let expected = dir.join("expected");
    let (mut written, mut wanted) = (files(work.path()), files(&expected));
    written.sort();
    wanted.sort();
    assert_eq!(written, wanted);
    for relative in &written {
        let (got, want) = (
            fs::read_to_string(work.path().join(relative)).unwrap(),
            fs::read_to_string(expected.join(relative)).unwrap(),
        );
        assert!(
            got == want,
            "{relative} differs:\n--- rust\n{got}\n--- python\n{want}"
        );
    }
}

/// Every file under `root`, relative to it.
fn files(root: &Path) -> Vec<String> {
    let mut found = vec![];
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            found.extend(files(&path).into_iter().map(|f| format!("{name}/{f}")));
        } else {
            found.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    found
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}
