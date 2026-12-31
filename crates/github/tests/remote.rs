//! The engine's `Remote` on the client, against wiremock.
mod common;
use agent_sync_engine::traits::Remote;
use agent_sync_github::remote::GithubRemote;
use common::*;
use serde_json::json;
use std::collections::BTreeMap;
use wiremock::matchers::{body_partial_json, header, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

fn tree_mock(s: &Srv, sha: &str) {
    s.mount(
        Mock::given(method("GET"))
            .and(path(format!("/repos/o/r/git/trees/{sha}")))
            .and(query_param("recursive", "1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sha": "t1", "tree": [
                {"path": "CLAUDE.md", "mode": "100644", "type": "blob", "sha": "b1"},
                {"path": "skills", "mode": "040000", "type": "tree", "sha": "t9"},
                {"path": "skills/a.md", "mode": "100644", "type": "blob", "sha": "b2"}]})),
            )
            .expect(1),
    );
}

#[test]
fn head_is_none_when_the_etag_matches() {
    let s = Srv::new();
    s.mount(
        Mock::given(path("/repos/o/r/commits/main"))
            .and(header("if-none-match", "\"e1\""))
            .respond_with(ResponseTemplate::new(304))
            .expect(1),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    assert_eq!(r.head(Some("\"e1\"")).unwrap(), None);
}

#[test]
fn files_downloads_each_blob_once_and_reuses_unchanged_ones() {
    let s = Srv::new();
    tree_mock(&s, "c1");
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b1"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"content": "YQ==", "encoding": "base64"})),
            )
            .expect(1),
    );
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b2"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"content": "Yg==", "encoding": "base64"})),
            )
            .expect(1),
    );
    // The next commit: b1 unchanged, b2 gone, b3 new.
    s.mount(
        Mock::given(path("/repos/o/r/git/trees/c2"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sha": "t2", "tree": [
        {"path": "CLAUDE.md", "mode": "100644", "type": "blob", "sha": "b1"},
        {"path": "new.md", "mode": "100644", "type": "blob", "sha": "b3"}]})),
            )
            .expect(1),
    );
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b3"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"content": "Yw==", "encoding": "base64"})),
            )
            .expect(1),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let f = r.files("c1", &BTreeMap::new()).unwrap();
    assert_eq!(f["CLAUDE.md"], b"a");
    assert_eq!(f["skills/a.md"], b"b");
    assert_eq!(f.len(), 2);
    let f = r.files("c2", &BTreeMap::new()).unwrap();
    assert_eq!(f.keys().collect::<Vec<_>>(), ["CLAUDE.md", "new.md"]);
}

#[test]
fn push_makes_a_tree_with_the_text_on_the_parents_tree_a_commit_and_moves_the_ref() {
    let s = Srv::new();
    s.mount(
        Mock::given(method("GET"))
            .and(path("/repos/o/r/git/trees/c1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sha": "t1", "tree": []})),
            )
            .expect(1),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/blobs"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/trees"))
            .and(body_partial_json(json!({"base_tree": "t1", "tree": [
        {"path": "CLAUDE.md", "content": "hi"}, {"path": "old.md", "sha": null}]})))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "t2"})))
            .expect(1),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/commits"))
            .and(body_partial_json(
                json!({"tree": "t2", "parents": ["c1"], "message": "Share"}),
            ))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "c2"})))
            .expect(1),
    );
    s.mount(
        Mock::given(method("PATCH"))
            .and(path("/repos/o/r/git/refs/heads/main"))
            .and(body_partial_json(json!({"sha": "c2", "force": false})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
            .expect(1),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let pushes = BTreeMap::from([
        ("CLAUDE.md".to_string(), Some(b"hi".to_vec())),
        ("old.md".to_string(), None),
    ]);
    assert_eq!(r.push("c1", &pushes, "Share").unwrap(), "c2");
}

#[test]
fn push_that_lost_the_race_says_so() {
    let s = Srv::new();
    s.mount(
        Mock::given(method("GET")).respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"sha": "t1", "tree": []})),
        ),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/trees"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "t2"}))),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/commits"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "c2"}))),
    );
    s.mount(
        Mock::given(method("PATCH")).respond_with(
            ResponseTemplate::new(422)
                .set_body_json(json!({"message": "Update is not a fast forward"})),
        ),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let e = r.push("c1", &BTreeMap::new(), "m").unwrap_err();
    assert_eq!(e.0, "someone else pushed first");
}

#[test]
fn push_to_an_empty_repo_uses_the_contents_api() {
    use std::collections::BTreeMap;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};
    let s = Srv::new();
    s.mount(
        Mock::given(method("PUT"))
            .and(path("/repos/o/r/contents/agent-sync.json"))
            .respond_with(
                ResponseTemplate::new(201)
                    .set_body_json(serde_json::json!({"commit": {"sha": "c1"}})),
            )
            .expect(1),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let mut p = BTreeMap::new();
    p.insert("agent-sync.json".to_string(), Some(b"{}".to_vec()));
    assert_eq!(r.push("", &p, "create group").unwrap(), "c1");
}

#[test]
fn a_fresh_remote_downloads_no_blob_whose_bytes_are_already_known() {
    let s = Srv::new();
    tree_mock(&s, "c1");
    s.mount(
        Mock::given(method("GET"))
            .and(wiremock::matchers::path_regex("^/repos/o/r/git/blobs/"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0),
    );
    let known = BTreeMap::from([
        ("b1".to_string(), b"a".to_vec()),
        ("b2".into(), b"b".to_vec()),
    ]);
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let f = r.files("c1", &known).unwrap();
    assert_eq!(f["CLAUDE.md"], b"a");
    assert_eq!(f["skills/a.md"], b"b");
}

#[test]
fn two_remotes_on_one_client_download_each_blob_once() {
    let s = Srv::new();
    s.mount(
        Mock::given(method("GET"))
            .and(path("/repos/o/r/git/trees/c1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sha": "t1", "tree": [
                {"path": "CLAUDE.md", "mode": "100644", "type": "blob", "sha": "b1"},
                {"path": "README.md", "mode": "100644", "type": "blob", "sha": "b2"}]})),
            )
            .expect(2),
    );
    for (b, c) in [("b1", "YQ=="), ("b2", "Yg==")] {
        s.mount(
            Mock::given(path(format!("/repos/o/r/git/blobs/{b}")))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"content": c, "encoding": "base64"})),
                )
                .expect(1),
        );
    }
    let client = s.client();
    let first = GithubRemote::new(client.clone(), "o", "r", "main");
    first.files("c1", &BTreeMap::new()).unwrap();
    let second = GithubRemote::new(client, "o", "r", "main");
    let f = second.files("c1", &BTreeMap::new()).unwrap();
    assert_eq!(f["README.md"], b"b");
}

#[test]
fn a_failed_blob_read_keeps_the_cache_for_the_next_read() {
    let s = Srv::new();
    s.mount(
        Mock::given(method("GET"))
            .and(path("/repos/o/r/git/trees/c1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sha": "t1", "tree": [
                {"path": "a.md", "mode": "100644", "type": "blob", "sha": "b1"},
                {"path": "b.md", "mode": "100644", "type": "blob", "sha": "b2"}]})),
            )
            .expect(3),
    );
    // b1 downloads once, b2 fails once (a 404 is not retried) and then downloads
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b1"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"content": "YQ==", "encoding": "base64"})),
            )
            .expect(1),
    );
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b2"))
            .respond_with(ResponseTemplate::new(404))
            .up_to_n_times(1)
            .expect(1),
    );
    s.mount(
        Mock::given(path("/repos/o/r/git/blobs/b2"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"content": "Yg==", "encoding": "base64"})),
            )
            .expect(1),
    );
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    assert!(r.files("c1", &BTreeMap::new()).is_err());
    let f = r.files("c1", &BTreeMap::new()).unwrap();
    assert_eq!(f["b.md"], b"b");
    // a third read is all cached
    r.files("c1", &BTreeMap::new()).unwrap();
}

/// The answers of a push that works, except `POST git/blobs`.
fn push_works(s: &Srv) {
    let ok = |c, v| ResponseTemplate::new(c).set_body_json(v);
    for (m, p, a) in [
        ("GET", "trees/c1", ok(200, json!({"sha": "t1", "tree": []}))),
        ("POST", "trees", ok(201, json!({"sha": "t2"}))),
        ("POST", "commits", ok(201, json!({"sha": "c2"}))),
        ("PATCH", "refs/heads/main", ok(200, json!({}))),
    ] {
        s.mount(
            Mock::given(method(m))
                .and(path(format!("/repos/o/r/git/{p}")))
                .respond_with(a),
        );
    }
}

/// The bodies of the POST requests to `git/<what>`.
fn posted(s: &Srv, what: &str) -> Vec<serde_json::Value> {
    s.requests()
        .iter()
        .filter(|r| r.method.as_str() == "POST" && r.url.path() == format!("/repos/o/r/git/{what}"))
        .map(|r| serde_json::from_slice(&r.body).unwrap())
        .collect()
}

#[test]
fn twenty_text_files_are_one_tree_request_and_no_upload() {
    let s = Srv::new();
    push_works(&s);
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let pushes: BTreeMap<_, _> = (0..20)
        .map(|i| {
            (
                format!("f{i:02}.md"),
                Some(format!("é {i}\r\n").into_bytes()),
            )
        })
        .collect();
    assert_eq!(r.push("c1", &pushes, "m").unwrap(), "c2");
    assert!(posted(&s, "blobs").is_empty());
    let trees = posted(&s, "trees");
    assert_eq!(trees.len(), 1);
    for (i, e) in trees[0]["tree"].as_array().unwrap().iter().enumerate() {
        assert_eq!(e["path"], format!("f{i:02}.md"));
        assert_eq!(e["content"], format!("é {i}\r\n"));
        assert!(e.get("sha").is_none());
    }
}

#[test]
fn files_that_are_not_plain_text_are_uploaded_byte_for_byte_and_only_once() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let s = Srv::new();
    push_works(&s);
    // the first upload works, the second is refused once: the try after it starts there
    let up = |c| {
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/blobs"))
            .respond_with(ResponseTemplate::new(c).set_body_json(json!({"sha": "x"})))
    };
    s.mount(up(201).up_to_n_times(1));
    s.mount(up(500).up_to_n_times(1));
    s.mount(up(201));
    let r = GithubRemote::new(s.client(), "o", "r", "main");
    let (bad, nul) = (vec![0xff, 0xfe, 1, 13, 10], b"a\0b".to_vec());
    let pushes = BTreeMap::from([
        ("a.bin".to_string(), Some(bad.clone())),
        ("b.bin".to_string(), Some(nul.clone())),
        ("c.md".to_string(), Some(b"c".to_vec())),
    ]);
    r.push("c1", &pushes, "m").unwrap_err();
    assert!(posted(&s, "trees").is_empty());
    r.push("c1", &pushes, "m").unwrap();
    let got: Vec<_> = posted(&s, "blobs")
        .iter()
        .map(|b| STANDARD.decode(b["content"].as_str().unwrap()).unwrap())
        .collect();
    assert_eq!(got, [bad, nul.clone(), nul]);
    let trees = posted(&s, "trees");
    // git hash-object of the two files
    assert_eq!(
        trees[0]["tree"][0]["sha"],
        "8edbce6ebf90b92332abc478163fbf717c411fcb"
    );
    assert_eq!(
        trees[0]["tree"][1]["sha"],
        "20b5be91886d0b6f26dc98a225c0dac05fe2c86e"
    );
    assert_eq!(trees[0]["tree"][2]["content"], "c");
}

#[test]
fn a_large_change_is_split_and_each_part_builds_on_the_one_before() {
    let s = Srv::new();
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/trees"))
            .and(body_partial_json(json!({"base_tree": "t1"})))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "part1"})))
            .expect(1),
    );
    s.mount(
        Mock::given(method("POST"))
            .and(path("/repos/o/r/git/trees"))
            .and(body_partial_json(json!({"base_tree": "part1"})))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({"sha": "part2"})))
            .expect(1),
    );
    let files: BTreeMap<_, _> = (0..3)
        .map(|i| (format!("{i}.md"), vec![b'a' + i as u8; 900 * 1024]))
        .collect();
    let c = s.client();
    let sha = c
        .save_tree("o", "r", "t1", files.iter().map(|(p, b)| (p, Some(b))))
        .unwrap();
    assert_eq!(sha, "part2");
    let sizes: Vec<_> = posted(&s, "trees")
        .iter()
        .map(|t| t["tree"].as_array().unwrap().len())
        .collect();
    assert_eq!(sizes, [2, 1]);
}
