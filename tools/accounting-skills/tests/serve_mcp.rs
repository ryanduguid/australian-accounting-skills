// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `serve-mcp` driven as an MCP client drives it: JSON-RPC lines over the
//! child process's stdin and stdout.
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Send `lines` to a server for `root`, close its input and return each
/// reply line, parsed.
fn session(root: &Path, lines: &[String]) -> Vec<Value> {
    session_with_log(root, lines).0
}

/// As `session`, with what the server wrote to stderr.
fn session_with_log(root: &Path, lines: &[String]) -> (Vec<Value>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["serve-mcp", "--root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for line in lines {
        input.write_all(line.as_bytes()).unwrap();
        input.write_all(b"\n").unwrap();
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let replies = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    (replies, String::from_utf8(output.stderr).unwrap())
}

fn request(id: u64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn call(id: u64, tool: &str, arguments: Value) -> String {
    request(
        id,
        "tools/call",
        json!({"name": tool, "arguments": arguments}),
    )
}

fn stateless(mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    params
}

fn initialize(version: &str) -> String {
    request(
        1,
        "initialize",
        json!({"protocolVersion": version, "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}),
    )
}

fn reply(replies: &[Value], id: u64) -> &Value {
    let found: Vec<&Value> = replies
        .iter()
        .filter(|reply| reply["id"] == json!(id))
        .collect();
    assert_eq!(found.len(), 1, "one reply for id {id}: {replies:?}");
    found[0]
}

/// The skill folders a person sees: each folder under `.claude/skills`
/// holding a `SKILL.md`.
fn skill_folders(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(".claude/skills"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("SKILL.md").is_file())
        .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_client_lists_every_skill_and_gets_each_one_byte_for_byte() {
    let root = repository();
    let expected = skill_folders(&root);
    assert!(expected.iter().any(|name| name == "bas-preparation"));
    let mut lines = vec![
        initialize("2025-11-25"),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        request(2, "tools/list", json!({})),
        call(3, "list_skills", json!({})),
    ];
    for (index, name) in expected.iter().enumerate() {
        lines.push(call(100 + index as u64, "get_skill", json!({"name": name})));
    }
    let replies = session(&root, &lines);
    assert_eq!(
        replies.len(),
        3 + expected.len(),
        "the notification gets no reply"
    );

    let init = &reply(&replies, 1)["result"];
    assert_eq!(init["protocolVersion"], "2025-11-25");
    assert_eq!(init["capabilities"], json!({"tools": {}}));
    assert_eq!(init["serverInfo"]["name"], "accounting-skills");

    let tools: Vec<&str> = reply(&replies, 2)["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        tools,
        [
            "list_skills",
            "search_skills",
            "get_skill",
            "search_sources"
        ]
    );

    let listed = &reply(&replies, 3)["result"];
    assert_eq!(listed["isError"], false);
    let names: Vec<&str> = listed["structuredContent"]["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|skill| skill["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, expected);
    let text: Value = serde_json::from_str(listed["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, listed["structuredContent"]);

    for (index, name) in expected.iter().enumerate() {
        let result = &reply(&replies, 100 + index as u64)["result"];
        let folder = root.join(".claude/skills").join(name);
        assert_eq!(result["isError"], false, "{name}: {result}");
        let skill_md = fs::read(folder.join("SKILL.md")).unwrap();
        assert_eq!(
            result["content"][0]["text"].as_str().unwrap().as_bytes(),
            skill_md,
            "{name}"
        );
        assert_eq!(
            result["structuredContent"]["skill_md"]
                .as_str()
                .unwrap()
                .as_bytes(),
            skill_md,
            "{name}"
        );
        let file = ["sources.json", "sources.exempt.json"]
            .into_iter()
            .find(|file| folder.join(file).is_file())
            .unwrap_or_else(|| panic!("{name} has no sources file"));
        let sources = fs::read(folder.join(file)).unwrap();
        assert_eq!(result["structuredContent"]["sources_file"], file, "{name}");
        assert_eq!(
            result["structuredContent"]["sources"]
                .as_str()
                .unwrap()
                .as_bytes(),
            sources,
            "{name}"
        );
        assert_eq!(
            result["content"][1]["text"].as_str().unwrap().as_bytes(),
            sources,
            "{name}"
        );
        let mut references: Vec<PathBuf> = fs::read_dir(folder.join("references"))
            .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
            .unwrap_or_default();
        references.sort();
        let served = result["structuredContent"]["references"]
            .as_array()
            .unwrap();
        assert_eq!(served.len(), references.len(), "{name}");
        assert_eq!(
            result["content"].as_array().unwrap().len(),
            3 + references.len(),
            "{name}: the files, then the tree hash"
        );
        let hash = result["structuredContent"]["tree_sha256"].as_str().unwrap();
        assert_eq!(
            result["content"][2 + references.len()]["text"],
            format!("skill-tree-sha256-v1 {hash}").as_str(),
            "{name}"
        );
        for (index, path) in references.iter().enumerate() {
            let bytes = fs::read(path).unwrap();
            let relative = format!("references/{}", path.file_name().unwrap().to_str().unwrap());
            assert_eq!(served[index]["path"], relative.as_str(), "{name}");
            assert_eq!(
                served[index]["text"].as_str().unwrap().as_bytes(),
                bytes,
                "{name}"
            );
            assert_eq!(
                result["content"][2 + index]["text"]
                    .as_str()
                    .unwrap()
                    .as_bytes(),
                bytes,
                "{name}"
            );
        }
        if name == "bas-preparation" {
            assert_eq!(served[0]["path"], "references/transaction-gst-review.md");
        }
    }
}

#[test]
fn the_stateless_revision_needs_no_initialize() {
    let root = repository();
    let lines = [
        request(1, "server/discover", stateless(json!({}))),
        request(2, "tools/list", stateless(json!({}))),
        request(
            3,
            "tools/call",
            stateless(json!({"name": "get_skill", "arguments": {"name": "bas-preparation"}})),
        ),
        request(
            4,
            "tools/call",
            stateless(json!({"name": "search_skills", "arguments": {"query": "BAS gst"}})),
        ),
        request(5, "ping", stateless(json!({}))),
    ];
    let replies = session(&root, &lines);
    let discover = &reply(&replies, 1)["result"];
    assert_eq!(discover["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(discover["resultType"], "complete");
    assert_eq!(
        discover["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "accounting-skills"
    );
    assert_eq!(
        reply(&replies, 2)["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    let skill_md = fs::read(root.join(".claude/skills/bas-preparation/SKILL.md")).unwrap();
    assert_eq!(
        reply(&replies, 3)["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .as_bytes(),
        skill_md
    );
    let found = reply(&replies, 4)["result"]["structuredContent"]["skills"]
        .as_array()
        .unwrap();
    let in_head: Vec<(bool, &str)> = found
        .iter()
        .map(|skill| {
            let name = skill["name"].as_str().unwrap();
            let head = format!("{name}\n{}", skill["description"].as_str().unwrap()).to_lowercase();
            (head.contains("bas") && head.contains("gst"), name)
        })
        .collect();
    assert!(in_head.contains(&(true, "bas-preparation")), "{in_head:?}");
    assert!(
        in_head.iter().any(|(head, _)| !head),
        "some matches are in SKILL.md only: {in_head:?}"
    );
    assert!(
        in_head.is_sorted_by(|a, b| a.0 >= b.0),
        "name and description matches come first: {in_head:?}"
    );
    for (_, name) in &in_head {
        let body = fs::read_to_string(root.join(".claude/skills").join(name).join("SKILL.md"))
            .unwrap()
            .to_lowercase();
        assert!(body.contains("bas") && body.contains("gst"), "{name}");
    }
    assert_eq!(
        reply(&replies, 5)["error"]["code"],
        -32601,
        "2026-07-28 removed ping"
    );
}

#[test]
fn version_and_message_errors_follow_the_specification() {
    let root = repository();
    let mut unknown_version = stateless(json!({}));
    unknown_version["_meta"]["io.modelcontextprotocol/protocolVersion"] = json!("1900-01-01");
    let lines = [
        request(1, "tools/list", json!({})),
        request(2, "tools/list", unknown_version),
        request(
            3,
            "tools/list",
            json!({"_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28"}}),
        ),
        "not json".to_owned(),
        "[]".to_owned(),
        json!([{"jsonrpc": "2.0", "id": 12, "method": "ping"}]).to_string(),
        json!({"jsonrpc": "1.0", "method": "tools/list"}).to_string(),
        json!({"id": 4, "method": "ping"}).to_string(),
        request(5, "resources/list", stateless(json!({}))),
        request(
            6,
            "tools/call",
            stateless(json!({"name": "delete_skill", "arguments": {}})),
        ),
        request(
            7,
            "tools/call",
            stateless(json!({"name": "get_skill", "arguments": {}})),
        ),
        request(
            8,
            "tools/call",
            stateless(json!({"name": "search_skills", "arguments": {"query": "  "}})),
        ),
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/list", "params": []}).to_string(),
        json!({"jsonrpc": "2.0", "id": 10, "result": {}}).to_string(),
        request(
            11,
            "tools/call",
            stateless(json!({"name": "get_skill", "arguments": "bas-preparation"})),
        ),
    ];
    let replies = session(&root, &lines);
    let code = |id: u64| reply(&replies, id)["error"]["code"].as_i64().unwrap();
    assert_eq!(
        code(1),
        -32602,
        "a request with no version and no initialize is malformed"
    );
    assert_eq!(code(2), -32022);
    assert_eq!(
        reply(&replies, 2)["error"]["data"],
        json!({"supported": ["2026-07-28"], "requested": "1900-01-01"})
    );
    assert_eq!(code(3), -32602, "clientCapabilities is required");
    let unaddressed: Vec<i64> = replies
        .iter()
        .filter(|reply| reply["id"].is_null())
        .map(|reply| reply["error"]["code"].as_i64().unwrap())
        .collect();
    assert_eq!(
        unaddressed,
        [-32700, -32600, -32600, -32600],
        "a batch is refused whole, and a message with no id but the wrong jsonrpc is not a notification"
    );
    assert_eq!(code(4), -32600, "jsonrpc must be 2.0");
    assert_eq!(code(5), -32601);
    assert_eq!(code(6), -32602);
    for id in [7, 8] {
        assert_eq!(reply(&replies, id)["result"]["isError"], true, "{id}");
    }
    assert_eq!(code(9), -32602);
    assert_eq!(code(11), -32602);
    assert_eq!(replies.len(), 14, "the client's own response gets no reply");
}

#[test]
fn initialize_offers_the_newest_handshake_revision_for_an_unknown_one() {
    // 2025-03-26 requires a server to accept JSON-RPC batches, which this one
    // refuses, so a client asking for it is offered the newest instead.
    for (asked, agreed) in [
        ("2025-06-18", "2025-06-18"),
        ("2024-11-05", "2024-11-05"),
        ("2025-03-26", "2025-11-25"),
        ("2024-01-01", "2025-11-25"),
    ] {
        let replies = session(
            &repository(),
            &[
                initialize(asked),
                request(2, "tools/list", json!({})),
                request(3, "ping", json!({})),
            ],
        );
        assert_eq!(reply(&replies, 1)["result"]["protocolVersion"], agreed);
        assert_eq!(reply(&replies, 3)["result"]["resultType"], "complete");
        assert_eq!(
            reply(&replies, 2)["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
    }
}

const SECRET: &str = "SECRET-OUTSIDE-THE-SKILLS";

/// A tree with one skill, `a`, and a secret file beside `.claude`.
fn fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let skill = root.path().join(".claude/skills/a");
    fs::create_dir_all(&skill).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: a\ndescription: \"Fixture.\"\n---\n\n# A\n",
    )
    .unwrap();
    fs::write(root.path().join("secret.txt"), SECRET).unwrap();
    fs::create_dir(root.path().join("outside")).unwrap();
    fs::write(
        root.path().join("outside/SKILL.md"),
        format!("---\nname: x\ndescription: \"{SECRET}\"\n---\n"),
    )
    .unwrap();
    root
}

fn assert_refused(replies: &[Value], id: u64) {
    let result = &reply(replies, id)["result"];
    assert_eq!(result["isError"], true, "{id}: {result}");
    assert!(!result.to_string().contains(SECRET), "{id}: {result}");
}

#[test]
fn get_skill_refuses_any_name_that_is_not_a_listed_skill() {
    let root = fixture();
    let secret = root.path().join("secret.txt");
    let names = [
        "../../secret.txt".to_owned(),
        "..".to_owned(),
        ".".to_owned(),
        String::new(),
        "a/../../../secret.txt".to_owned(),
        "../../outside".to_owned(),
        "a/SKILL.md".to_owned(),
        "A".to_owned(),
        secret.to_str().unwrap().to_owned(),
        "/etc/passwd".to_owned(),
        r"..\..\secret.txt".to_owned(),
        r"C:\Windows\win.ini".to_owned(),
        "C:secret.txt".to_owned(),
        r"a\..//..\secret.txt".to_owned(),
        r"\\localhost\C$\Windows\win.ini".to_owned(),
        r"\\?\C:\Windows\win.ini".to_owned(),
        "a%2F..%2F..%2Fsecret.txt".to_owned(),
        "%2E%2E".to_owned(),
        "a.".to_owned(),
        "a ".to_owned(),
        "a/".to_owned(),
        "./a".to_owned(),
        "a\0".to_owned(),
        "a".repeat(100_000),
    ];
    let lines: Vec<String> = std::iter::once(initialize("2025-11-25"))
        .chain(
            names
                .iter()
                .enumerate()
                .map(|(i, name)| call(10 + i as u64, "get_skill", json!({"name": name}))),
        )
        .chain([call(2, "get_skill", json!({"name": "a"}))])
        .collect();
    let replies = session(root.path(), &lines);
    for id in 10..10 + names.len() as u64 {
        assert_refused(&replies, id);
    }
    assert_eq!(
        reply(&replies, 2)["result"]["structuredContent"]["sources"],
        Value::Null
    );
}

/// `list_skills` leaves out the skill folder `linked`, a link, and names it
/// on stderr; `get_skill` refuses that name and still serves `a`.
fn assert_linked_folder_skipped(replies: &[Value], log: &str) {
    let list = &reply(replies, 2)["result"];
    assert_eq!(
        list["structuredContent"]["skills"],
        json!([{"name": "a", "description": "Fixture."}]),
        "{list}"
    );
    assert!(log.contains("linked: a link is not followed"), "{log}");
    assert_refused(replies, 3);
    assert_eq!(reply(replies, 4)["result"]["isError"], false);
}

#[cfg(unix)]
#[test]
fn links_that_leave_the_skills_folder_are_refused() {
    use std::os::unix::fs::symlink;
    for (link, target) in [
        (".claude/skills/linked", "outside"),
        (".claude/skills/a/sources.json", "secret.txt"),
        (".claude/skills/a/references", "outside"),
    ] {
        let root = fixture();
        symlink(root.path().join(target), root.path().join(link)).unwrap();
        let (replies, log) = session_with_log(
            root.path(),
            &[
                initialize("2025-11-25"),
                call(2, "list_skills", json!({})),
                call(3, "get_skill", json!({"name": "linked"})),
                call(4, "get_skill", json!({"name": "a"})),
            ],
        );
        if link.ends_with("linked") {
            assert_linked_folder_skipped(&replies, &log);
        } else {
            assert_eq!(reply(&replies, 2)["result"]["isError"], false);
            assert_refused(&replies, 4);
        }
    }
}

/// Make a junction at `link` to `target`, both relative to `root`. Junctions
/// need no privilege on Windows, unlike symbolic links, and `mklink` reads a
/// forward slash as a switch.
#[cfg(windows)]
fn junction(root: &Path, link: &str, target: &str) {
    let status = Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(root.join(link.replace('/', "\\")))
        .arg(root.join(target))
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(windows)]
#[test]
fn junctions_that_leave_the_skills_folder_are_refused() {
    for (link, target) in [
        (".claude/skills/linked", "outside"),
        (".claude/skills/a/references", "outside"),
    ] {
        let root = fixture();
        junction(root.path(), link, target);
        let (replies, log) = session_with_log(
            root.path(),
            &[
                initialize("2025-11-25"),
                call(2, "list_skills", json!({})),
                call(3, "get_skill", json!({"name": "linked"})),
                call(4, "get_skill", json!({"name": "a"})),
            ],
        );
        if link.ends_with("linked") {
            assert_linked_folder_skipped(&replies, &log);
        } else {
            assert_eq!(reply(&replies, 2)["result"]["isError"], false);
            assert_refused(&replies, 4);
        }
    }
}

/// A server whose `.claude/skills` is a link to `outside`, run with stdin closed.
fn start_with_linked_skills(root: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["serve-mcp", "--root"])
        .arg(root.join("tree"))
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn assert_refused_at_start(output: &std::process::Output) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("leads out of"),
        "{output:?}"
    );
    assert!(output.stdout.is_empty());
}

/// `tree/.claude` holds only a `skills` link to `outside`, a folder of skills.
fn linked_skills_fixture() -> tempfile::TempDir {
    let root = fixture();
    fs::create_dir_all(root.path().join("tree/.claude")).unwrap();
    fs::create_dir_all(root.path().join("outside/b")).unwrap();
    fs::copy(
        root.path().join("outside/SKILL.md"),
        root.path().join("outside/b/SKILL.md"),
    )
    .unwrap();
    root
}

#[cfg(unix)]
#[test]
fn a_skills_folder_that_leads_out_of_the_root_is_refused_at_start() {
    let root = linked_skills_fixture();
    std::os::unix::fs::symlink(
        root.path().join("outside"),
        root.path().join("tree/.claude/skills"),
    )
    .unwrap();
    assert_refused_at_start(&start_with_linked_skills(root.path()));
}

#[cfg(windows)]
#[test]
fn a_skills_junction_that_leads_out_of_the_root_is_refused_at_start() {
    let root = linked_skills_fixture();
    junction(root.path(), "tree/.claude/skills", "outside");
    assert_refused_at_start(&start_with_linked_skills(root.path()));
}

#[test]
fn an_overlong_request_line_is_refused_and_the_server_carries_on() {
    let padding = "x".repeat(1 << 20);
    let replies = session(
        &repository(),
        &[
            request(1, "tools/list", stateless(json!({"padding": padding}))),
            request(2, "tools/list", stateless(json!({}))),
        ],
    );
    assert_eq!(replies.len(), 2, "{replies:?}");
    assert!(replies[0]["id"].is_null(), "{}", replies[0]);
    assert_eq!(replies[0]["error"]["code"], -32600);
    assert_eq!(reply(&replies, 2)["result"]["resultType"], "complete");
}

/// A tree whose skill `big` has a 17 MiB reference and whose skill `escaped`
/// has 3 MiB of control characters, which JSON escapes to 6 bytes each.
fn oversized_fixture() -> tempfile::TempDir {
    let root = fixture();
    for (skill, body) in [
        ("big", "x".repeat(17 << 20)),
        ("escaped", "\u{1}".repeat(3 << 20)),
    ] {
        let folder = root.path().join(".claude/skills").join(skill);
        fs::create_dir_all(folder.join("references")).unwrap();
        fs::write(
            folder.join("SKILL.md"),
            format!("---\nname: {skill}\ndescription: \"Fixture.\"\n---\n"),
        )
        .unwrap();
        fs::write(folder.join("references/body.md"), body).unwrap();
    }
    root
}

#[test]
fn a_reply_never_passes_16_mib() {
    let root = oversized_fixture();
    let lines: Vec<String> = [(1, "big"), (2, "escaped"), (3, "a")]
        .into_iter()
        .map(|(id, name)| {
            request(
                id,
                "tools/call",
                stateless(json!({"name": "get_skill", "arguments": {"name": name}})),
            )
        })
        .collect();
    let replies = session(root.path(), &lines);
    // serde_json writes compact JSON, so this is each line's length as sent.
    assert!(
        replies
            .iter()
            .all(|reply| reply.to_string().len() <= 16 << 20),
        "a reply line passed 16 MiB"
    );
    let big = &reply(&replies, 1)["result"];
    assert_eq!(big["isError"], true, "the 17 MiB file is not read whole");
    assert!(
        big["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("16 MiB")
    );
    let escaped = &reply(&replies, 2)["error"];
    assert_eq!(escaped["code"], -32603, "the escaped reply is refused");
    assert!(escaped["message"].as_str().unwrap().contains("16 MiB"));
    assert_eq!(reply(&replies, 3)["result"]["isError"], false);
}

/// 68,000 empty references with 250-byte names: 17 MB of names and no file
/// bytes. Unix only, as making 68,000 files on Windows takes minutes.
#[cfg(unix)]
#[test]
fn reference_names_count_towards_the_reply_cap() {
    let root = fixture();
    let folder = root.path().join(".claude/skills/a/references");
    fs::create_dir(&folder).unwrap();
    for index in 0..68_000 {
        fs::File::create(folder.join(format!("{index:06}{}", "x".repeat(244)))).unwrap();
    }
    let replies = session(
        root.path(),
        &[
            initialize("2025-11-25"),
            call(2, "get_skill", json!({"name": "a"})),
            call(3, "list_skills", json!({})),
        ],
    );
    let result = &reply(&replies, 2)["result"];
    assert_eq!(result["isError"], true, "{}", replies[1]["error"]);
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("a/references would take the reply past 16 MiB")
    );
    assert_eq!(reply(&replies, 3)["result"]["isError"], false);
}

#[test]
fn a_references_entry_that_is_not_a_folder_is_reported() {
    let root = fixture();
    fs::write(root.path().join(".claude/skills/a/references"), "a file").unwrap();
    let replies = session(
        root.path(),
        &[
            initialize("2025-11-25"),
            call(2, "get_skill", json!({"name": "a"})),
        ],
    );
    let result = &reply(&replies, 2)["result"];
    assert_eq!(result["isError"], true, "{result}");
    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("references is not a folder"),
        "{result}"
    );
}

#[test]
fn a_tree_without_skills_is_refused_at_start() {
    assert_no_skills_at_start(tempfile::tempdir().unwrap().path());
}

#[test]
fn a_regular_file_at_the_skills_path_is_refused_at_start() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join(".claude")).unwrap();
    fs::write(root.path().join(".claude/skills"), "a file").unwrap();
    assert_no_skills_at_start(root.path());
}

fn assert_no_skills_at_start(root: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_accounting-skills"))
        .args(["serve-mcp", "--root"])
        .arg(root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("holds no .claude/skills folder"));
    assert!(
        output.stdout.is_empty(),
        "nothing but MCP messages may reach stdout"
    );
}

fn hex_sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `get_skill` reports the tree hash of what it returns, computed as its
/// scheme says, and refuses the whole skill when an expected hash differs.
#[test]
fn get_skill_reports_its_tree_hash_and_refuses_a_skill_that_changed() {
    let root = fixture();
    let skill = root.path().join(".claude/skills/a");
    let sources = "{\"sources\": []}\n";
    fs::write(skill.join("sources.json"), sources).unwrap();
    fs::create_dir(skill.join("references")).unwrap();
    fs::write(skill.join("references/z.md"), "Z\n").unwrap();
    fs::write(skill.join("references/b.md"), "B\n").unwrap();
    let body = fs::read_to_string(skill.join("SKILL.md")).unwrap();
    let tree = format!(
        "SKILL.md\0{}\nsources.json\0{}\nreferences/b.md\0{}\nreferences/z.md\0{}\n",
        hex_sha256(body.as_bytes()),
        hex_sha256(sources.as_bytes()),
        hex_sha256(b"B\n"),
        hex_sha256(b"Z\n"),
    );
    let hash = hex_sha256(tree.as_bytes());
    let other = "0".repeat(64);
    let replies = session(
        root.path(),
        &[
            initialize("2025-11-25"),
            call(2, "get_skill", json!({"name": "a"})),
            call(3, "get_skill", json!({"name": "a", "sha256": hash})),
            call(4, "get_skill", json!({"name": "a", "sha256": other})),
            call(
                5,
                "get_skill",
                json!({"name": "a", "sha256": hash.to_uppercase()}),
            ),
            call(6, "get_skill", json!({"name": "a", "sha256": 7})),
        ],
    );
    for id in [2, 3] {
        let result = &reply(&replies, id)["result"];
        assert_eq!(result["isError"], false, "{id}: {result}");
        assert_eq!(result["structuredContent"]["tree_sha256"], hash.as_str());
        assert_eq!(
            result["structuredContent"]["tree_scheme"],
            "skill-tree-sha256-v1"
        );
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 5, "{id}: {result}");
        assert_eq!(
            content[4]["text"],
            format!("skill-tree-sha256-v1 {hash}").as_str()
        );
    }
    let changed = &reply(&replies, 4)["result"];
    assert_eq!(changed["isError"], true);
    let message = changed["content"][0]["text"].as_str().unwrap();
    assert!(message.contains(&hash), "{message}");
    assert!(!message.contains("# A"), "{message}");
    for id in [5, 6] {
        let result = &reply(&replies, id)["result"];
        assert_eq!(result["isError"], true, "{id}: {result}");
        assert_eq!(
            result["content"][0]["text"],
            "sha256 must be 64 lower-case hex digits"
        );
    }

    // Any change to a returned file changes the hash.
    fs::write(skill.join("references/b.md"), "B.\n").unwrap();
    let replies = session(
        root.path(),
        &[
            initialize("2025-11-25"),
            call(2, "get_skill", json!({"name": "a", "sha256": hash})),
        ],
    );
    assert_eq!(reply(&replies, 2)["result"]["isError"], true);
}

/// Each `search_sources` call in `arguments`, by the stateless revision,
/// answered in order.
fn search_sources(root: &Path, arguments: &[Value]) -> Vec<Value> {
    let lines: Vec<String> = arguments
        .iter()
        .enumerate()
        .map(|(id, arguments)| {
            request(
                id as u64,
                "tools/call",
                stateless(json!({"name": "search_sources", "arguments": arguments})),
            )
        })
        .collect();
    let replies = session(root, &lines);
    (0..arguments.len() as u64)
        .map(|id| reply(&replies, id)["result"].clone())
        .collect()
}

fn titles(result: &Value) -> Vec<&str> {
    result["structuredContent"]["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["title"].as_str().unwrap())
        .collect()
}

/// Skill `a` cites nothing; `b` cites 25 sources that all mention apples,
/// only the first in its title; `c` cites one titled 'Apple ruling'.
fn sources_fixture() -> tempfile::TempDir {
    let root = fixture();
    let mut records: Vec<Value> = (0..25)
        .map(|index| json!({"title": format!("Record {index}"), "url": "https://example.gov.au/", "fact": "Apples are fruit."}))
        .collect();
    records[0]["title"] = json!("Apple Act");
    for (skill, records) in [
        ("b", records),
        (
            "c",
            vec![
                json!({"title": "Apple ruling", "url": "https://example.gov.au/ruling", "fact": "None.", "checked_at": "2026-11-29", "verification_status": "verified", "limitations": "Kiwi fruit aside."}),
            ],
        ),
    ] {
        let folder = root.path().join(".claude/skills").join(skill);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("SKILL.md"),
            format!("---\nname: {skill}\ndescription: \"Fixture.\"\n---\n"),
        )
        .unwrap();
        fs::write(
            folder.join("sources.json"),
            json!({"skill": skill, "sources": records}).to_string(),
        )
        .unwrap();
    }
    root
}

#[test]
fn search_sources_ranks_title_matches_first_and_bounds_the_list() {
    let root = sources_fixture();
    let results = search_sources(
        root.path(),
        &[
            json!({"query": "APPLE"}),
            json!({"query": "apple", "limit": 100}),
            json!({"query": "apple", "limit": 1}),
            json!({"query": "pear"}),
            json!({"query": "apple ruling"}),
            json!({"query": "kiwi"}),
            json!({"query": "apple", "limit": 2.0}),
            json!({"query": "fruit", "limit": 3}),
        ],
    );
    for result in &results {
        assert_eq!(result["isError"], false, "{result}");
    }
    let first = &results[0]["structuredContent"];
    assert_eq!(first["matched"], 26);
    let mut expected = vec!["Apple Act", "Apple ruling"];
    let rest: Vec<String> = (1..25).map(|index| format!("Record {index}")).collect();
    expected.extend(rest.iter().map(String::as_str));
    assert_eq!(titles(&results[0]), expected[..20], "20 without a limit");
    assert_eq!(titles(&results[1]), expected, "every match within 100");
    assert_eq!(titles(&results[2]), ["Apple Act"]);
    assert_eq!(
        first["sources"][1],
        json!({"skill": "c", "title": "Apple ruling", "url": "https://example.gov.au/ruling", "fact": "None.", "checked_at": "2026-11-29", "verification_status": "verified"})
    );
    assert_eq!(first["sources"][0]["skill"], "b");
    assert_eq!(first["sources"][0]["verification_status"], Value::Null);
    assert_eq!(first["sources"][0]["checked_at"], Value::Null);
    assert_eq!(
        results[0]["content"][0]["text"].as_str().unwrap(),
        first.to_string()
    );
    assert_eq!(
        results[3]["structuredContent"],
        json!({"matched": 0, "sources": []})
    );
    assert_eq!(titles(&results[4]), ["Apple ruling"]);
    assert_eq!(titles(&results[5]), ["Apple ruling"], "limitations match");
    assert_eq!(titles(&results[6]), ["Apple Act", "Apple ruling"]);
    let fruit = &results[7]["structuredContent"];
    assert_eq!(fruit["matched"], 26);
    assert_eq!(titles(&results[7]), ["Apple Act", "Record 1", "Record 2"]);
}

#[test]
fn search_sources_refuses_malformed_arguments() {
    let root = sources_fixture();
    let refused = [
        (json!({}), "query must be a string"),
        (json!({"query": 7}), "query must be a string"),
        (json!({"query": "  "}), "query must contain a word"),
        (json!({"query": "apple", "limit": 0}), "limit must be"),
        (json!({"query": "apple", "limit": 101}), "limit must be"),
        (json!({"query": "apple", "limit": -1}), "limit must be"),
        (json!({"query": "apple", "limit": 2.5}), "limit must be"),
        (json!({"query": "apple", "limit": "5"}), "limit must be"),
    ];
    let arguments: Vec<Value> = refused
        .iter()
        .map(|(arguments, _)| arguments.clone())
        .collect();
    for (result, (arguments, message)) in
        search_sources(root.path(), &arguments).iter().zip(&refused)
    {
        assert_eq!(result["isError"], true, "{arguments}: {result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains(message), "{arguments}: {text}");
    }
}

#[test]
fn search_sources_reports_a_sources_file_it_cannot_read() {
    let root = sources_fixture();
    let file = root.path().join(".claude/skills/b/sources.json");
    for (body, message) in [
        ("not json", "b/sources.json: expected"),
        ("{}", "b/sources.json has no sources list"),
        (
            r#"{"sources": [{"title": 1, "url": "u", "fact": "f"}]}"#,
            "b/sources.json record 0: title must be a string",
        ),
        (
            r#"{"sources": [{"title": "t", "url": "u", "fact": "f", "checked_at": 5}]}"#,
            "b/sources.json record 0: checked_at must be a string",
        ),
        (
            r#"{"sources": [7]}"#,
            "b/sources.json record 0: title must be a string",
        ),
    ] {
        fs::write(&file, body).unwrap();
        let result = &search_sources(root.path(), &[json!({"query": "apple"})])[0];
        assert_eq!(result["isError"], true, "{result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains(message), "{text}");
    }
}

#[test]
fn search_sources_finds_a_source_the_pack_cites() {
    let result = &search_sources(
        &repository(),
        &[json!({"query": "how gst works", "limit": 100})],
    )[0];
    assert_eq!(result["isError"], false, "{result}");
    let hits = result["structuredContent"]["sources"].as_array().unwrap();
    assert!(
        hits.iter().any(|hit| hit["skill"] == "bas-preparation"
            && hit["title"] == "How GST works"
            && hit["url"]
                == "https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/how-gst-works"),
        "{result}"
    );
}
