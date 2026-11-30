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

//! Matches over `/api/v1`: the summary of a closed meetup.

use pyball_contract::{CLOSED_MEETUP, Core};

const DATE: &str = "2026-12-02T20:00:00";

#[test]
fn a_closed_meetup_has_a_summary_naming_its_scorers() {
    let core = Core::start();
    let reply = core.call(
        "GET",
        "/meetups/{meetup_id}/summary",
        &[CLOSED_MEETUP],
        None,
    );
    assert_eq!(reply.status, 200);
    let text = reply.json["text"].as_str().unwrap();
    for scorer in ["Dani", "Edu", "Hugo"] {
        assert!(text.contains(scorer), "{scorer} missing from:\n{text}");
    }
}

#[test]
fn only_a_closed_meetup_has_a_summary() {
    let core = Core::start();
    let id = new_meetup(&core);
    assert_eq!(
        core.call("GET", "/meetups/{meetup_id}/summary", &[&id], None)
            .status,
        409
    );
    let unknown = "20000000-0000-4000-8000-000000000099";
    assert_eq!(
        core.call("GET", "/meetups/{meetup_id}/summary", &[unknown], None)
            .status,
        404
    );
}

#[test]
fn a_summary_needs_a_token() {
    let core = Core::start();
    let path = format!("/meetups/{CLOSED_MEETUP}/summary");
    core.assert_unauthorized("GET", &path, None);
}

fn new_meetup(core: &Core) -> String {
    core.create_meetup(DATE)["id"].as_str().unwrap().to_owned()
}
