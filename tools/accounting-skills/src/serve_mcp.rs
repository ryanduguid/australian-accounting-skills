// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `accounting-skills serve-mcp`: a read-only Model Context Protocol server
//! over stdio. Its 4 tools list, search and return the skills under
//! `.claude/skills` of one tree, and search the primary sources they cite.
//! It reads only regular files inside that
//! folder, follows no link that leaves it and opens no network connection.
//!
//! It speaks the stateless 2026-07-28 revision, where each request carries its
//! protocol version in `_meta`, and answers `initialize` for clients of the
//! handshake revisions listed in `HANDSHAKE`.
//!
//! A request line may hold at most `MAX_LINE` bytes. One request reads at
//! most `MAX_REPLY` bytes of files, and no reply line is longer than that.
use crate::{
    Result, canonical_root, discover_skills, source_content::sha256, strict_yaml::card_mapping,
    within_root,
};
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File},
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

/// The revision a request names in `_meta`.
const STATELESS: &[&str] = &["2026-07-28"];
/// Revisions that begin with `initialize`, newest first. The messages this
/// server sends have the same shape in each. 2025-03-26 is left out: it
/// requires a server to accept JSON-RPC batches, which this one refuses.
const HANDSHAKE: &[&str] = &["2025-11-25", "2025-06-18", "2024-11-05"];
const MAX_LINE: usize = 1 << 20;
const MAX_REPLY: usize = 16 << 20;
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";
/// The scheme `get_skill`'s `tree_sha256` follows: the SHA-256 of one
/// `PATH NUL SHA256 LF` line for each file it returns, in the order returned,
/// with PATH relative to the skill folder and SHA256 the file's own, in hex.
const TREE_SCHEME: &str = "skill-tree-sha256-v1";
/// How many records `search_sources` returns without a `limit`, and the most
/// a `limit` may ask for.
const SOURCES_DEFAULT: usize = 20;
const SOURCES_MAX: usize = 100;
const INSTRUCTIONS: &str = "Australian accounting and tax preparation workflows. Call list_skills or search_skills to find a workflow, then get_skill and follow the SKILL.md it returns. Call search_sources to find the legislation, rulings and guidance the skills cite. Preparation only: nothing here lodges, files or pays, and an authorised person reviews every output.";

/// A JSON-RPC error: code, message and optional data.
struct Fault(i64, String, Option<Value>);

fn invalid_params(message: impl Into<String>) -> Fault {
    Fault(-32602, message.into(), None)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    platform: (u64, u64, i64, i64),
    #[cfg(windows)]
    platform: (u32, u64, u64),
}

impl FileStamp {
    fn from_metadata(metadata: &fs::Metadata) -> Option<Self> {
        if !metadata.is_file() {
            return None;
        }
        let modified = metadata.modified().ok()?;
        #[cfg(unix)]
        let platform = {
            use std::os::unix::fs::MetadataExt;
            (
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            )
        };
        #[cfg(windows)]
        let platform = {
            use std::os::windows::fs::MetadataExt;
            (
                metadata.file_attributes(),
                metadata.creation_time(),
                metadata.last_write_time(),
            )
        };
        Some(Self {
            len: metadata.len(),
            modified,
            platform,
        })
    }
}

enum FileState {
    Missing,
    Stamp(FileStamp),
    Unstamped,
}

fn file_state(path: &Path) -> Result<FileState> {
    let Some(metadata) = optional_metadata(fs::symlink_metadata(path))? else {
        return Ok(FileState::Missing);
    };
    Ok(FileStamp::from_metadata(&metadata).map_or(FileState::Unstamped, FileState::Stamp))
}

struct CachedSkill {
    stamp: Option<FileStamp>,
    body_len: usize,
    description: String,
    head_lower: String,
    body_lower: String,
}

struct CachedSource {
    title_lower: String,
    rest_lower: String,
    hit: Value,
}

impl CachedSource {
    fn rank(&self, words: &[String]) -> Option<usize> {
        if words.iter().all(|word| self.title_lower.contains(word)) {
            Some(0)
        } else if words
            .iter()
            .all(|word| self.title_lower.contains(word) || self.rest_lower.contains(word))
        {
            Some(1)
        } else {
            None
        }
    }
}

struct CachedSourcesFile {
    stamp: Option<FileStamp>,
    file_len: usize,
    records: Vec<CachedSource>,
}

struct Server {
    root: PathBuf,
    skills: PathBuf,
    /// The revision agreed by `initialize`, if a client sent one.
    handshake: Option<&'static str>,
    skills_cache: BTreeMap<String, CachedSkill>,
    sources_cache: BTreeMap<String, CachedSourcesFile>,
}

impl Server {
    /// A server for the tree at `root`, which must hold `.claude/skills`.
    fn new(root: &Path) -> Result<Self> {
        let root = canonical_root(root)?;
        let spelled = root.join(".claude/skills");
        let missing = || format!("{} holds no .claude/skills folder", root.display());
        // The real path is checked against the root before anything else uses it.
        let skills = match fs::canonicalize(&spelled) {
            Ok(skills) => skills,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(missing().into()),
            Err(error) => return Err(error.into()),
        };
        if !skills.starts_with(&root) {
            return Err(format!("{} leads out of {}", spelled.display(), root.display()).into());
        }
        if !skills.is_dir() {
            return Err(missing().into());
        }
        Ok(Self {
            root,
            skills,
            handshake: None,
            skills_cache: BTreeMap::new(),
            sources_cache: BTreeMap::new(),
        })
    }

    /// The reply to one line of input, or `None` for a notification or a
    /// response from the client.
    fn handle(&mut self, line: &[u8]) -> Option<Value> {
        let Ok(message) = serde_json::from_slice::<Value>(line) else {
            return Some(reply(
                Value::Null,
                Err(Fault(-32700, "Parse error".into(), None)),
            ));
        };
        let Some(request) = message.as_object() else {
            return Some(reply(
                Value::Null,
                Err(Fault(-32600, "Invalid Request".into(), None)),
            ));
        };
        let method = request.get("method").and_then(Value::as_str);
        if method.is_none() && (request.contains_key("result") || request.contains_key("error")) {
            return None;
        }
        let id = request.get("id");
        let readable_id = id.filter(|id| id.is_string() || id.is_i64() || id.is_u64());
        let well_formed =
            request.get("jsonrpc") == Some(&json!("2.0")) && id.is_none() == readable_id.is_none();
        let (Some(method), true) = (method, well_formed) else {
            return Some(reply(
                readable_id.cloned().unwrap_or(Value::Null),
                Err(Fault(-32600, "Invalid Request".into(), None)),
            ));
        };
        // A well-formed request without an id is a notification: no reply.
        let id = readable_id?;
        let empty = Map::new();
        let params = match request.get("params") {
            None => &empty,
            Some(Value::Object(params)) => params,
            Some(_) => {
                return Some(reply(
                    id.clone(),
                    Err(invalid_params("params must be an object")),
                ));
            }
        };
        Some(reply(id.clone(), self.respond(method, params)))
    }

    fn respond(
        &mut self,
        method: &str,
        params: &Map<String, Value>,
    ) -> std::result::Result<Value, Fault> {
        if method == "initialize" {
            return self.initialize(params);
        }
        let stateless = self.check_version(method, params)?;
        match method {
            "server/discover" => Ok(complete(json!({
                "supportedVersions": STATELESS,
                "capabilities": {"tools": {}},
                "instructions": INSTRUCTIONS,
                "ttlMs": 0,
                "cacheScope": "public",
            }))),
            // 2026-07-28 removed ping; the handshake revisions keep it.
            "ping" if !stateless => Ok(complete(json!({}))),
            "tools/list" => Ok(complete(
                json!({"tools": tools(), "ttlMs": 0, "cacheScope": "public"}),
            )),
            "tools/call" => self.call(params),
            _ => Err(Fault(-32601, format!("Method not found: {method}"), None)),
        }
    }

    /// Whether the request names a stateless revision in `_meta`. Refuses a
    /// request that names an unsupported version there, or names none when no
    /// `initialize` came first. `server/discover` needs no version.
    fn check_version(
        &self,
        method: &str,
        params: &Map<String, Value>,
    ) -> std::result::Result<bool, Fault> {
        let meta = params.get("_meta").and_then(Value::as_object);
        let Some(version) = meta.and_then(|meta| meta.get(VERSION_KEY)) else {
            if method == "server/discover" || self.handshake.is_some() {
                return Ok(false);
            }
            return Err(invalid_params(format!(
                "_meta must carry {VERSION_KEY}, or the client must send initialize first"
            )));
        };
        let version = version.as_str().unwrap_or_default();
        if !STATELESS.contains(&version) {
            return Err(Fault(
                -32022,
                "Unsupported protocol version".into(),
                Some(json!({"supported": STATELESS, "requested": version})),
            ));
        }
        let declared = meta
            .and_then(|meta| meta.get(CAPABILITIES_KEY))
            .is_some_and(Value::is_object);
        if method != "server/discover" && !declared {
            return Err(invalid_params(format!(
                "_meta must carry {CAPABILITIES_KEY}"
            )));
        }
        Ok(true)
    }

    fn initialize(&mut self, params: &Map<String, Value>) -> std::result::Result<Value, Fault> {
        let requested = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid_params("initialize needs protocolVersion"))?;
        // Speak, friend, and enter: a client asking for a revision this server
        // lacks is offered the newest.
        let agreed = HANDSHAKE
            .iter()
            .copied()
            .find(|version| *version == requested)
            .unwrap_or(HANDSHAKE[0]);
        self.handshake = Some(agreed);
        Ok(complete(json!({
            "protocolVersion": agreed,
            "capabilities": {"tools": {}},
            "serverInfo": server_info(),
            "instructions": INSTRUCTIONS,
        })))
    }

    fn call(&mut self, params: &Map<String, Value>) -> std::result::Result<Value, Fault> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid_params("tools/call needs a tool name"))?;
        let empty = Map::new();
        let arguments = match params.get("arguments") {
            None => &empty,
            Some(Value::Object(arguments)) => arguments,
            Some(_) => return Err(invalid_params("arguments must be an object")),
        };
        let outcome = match name {
            "list_skills" => self.list(None),
            "search_skills" => {
                text_argument(arguments, "query").and_then(|query| self.list(Some(query)))
            }
            "get_skill" => text_argument(arguments, "name")
                .and_then(|skill| self.get(skill, expected_hash(arguments)?)),
            "search_sources" => text_argument(arguments, "query")
                .and_then(|query| self.sources(query, limit(arguments)?)),
            _ => return Err(invalid_params(format!("Unknown tool: {name}"))),
        };
        Ok(complete(match outcome {
            Ok((content, structured)) => {
                json!({"content": content, "structuredContent": structured, "isError": false})
            }
            Err(error) => json!({"content": [text(&error.to_string())], "isError": true}),
        }))
    }

    /// Every skill, or those whose name, description or `SKILL.md` holds each
    /// word of `query`; name and description matches first, then by name.
    fn list(&mut self, query: Option<&str>) -> Result<(Value, Value)> {
        let words = query.map(words).transpose()?;
        let skills = discover_skills(&self.root)?;
        self.skills_cache
            .retain(|name, _| skills.binary_search(name).is_ok());
        let mut found = Vec::new();
        let mut room = MAX_REPLY;
        for skill in &skills {
            let cached = self.cached_skill(skill, &mut room)?;
            let rank = match &words {
                None => 0,
                Some(words) => {
                    if words.iter().all(|word| cached.head_lower.contains(word)) {
                        0
                    } else if words.iter().all(|word| {
                        cached.head_lower.contains(word) || cached.body_lower.contains(word)
                    }) {
                        1
                    } else {
                        continue;
                    }
                }
            };
            found.push((
                rank,
                json!({"name": skill, "description": cached.description}),
            ));
        }
        // discover_skills returns names in order, and the sort is stable.
        found.sort_by_key(|(rank, _)| *rank);
        let structured =
            json!({"skills": found.into_iter().map(|(_, skill)| skill).collect::<Vec<_>>()});
        Ok((json!([text(&structured.to_string())]), structured))
    }

    fn cached_skill(&mut self, skill: &str, room: &mut usize) -> Result<&CachedSkill> {
        let path = self.skills.join(skill).join("SKILL.md");
        if let FileState::Stamp(stamp) = file_state(&path)?
            && self
                .skills_cache
                .get(skill)
                .is_some_and(|cached| cached.stamp == Some(stamp))
        {
            let cached = &self.skills_cache[skill];
            *room = room
                .checked_sub(cached.body_len)
                .ok_or_else(|| past_cap(&format!("{skill}/SKILL.md")))?;
            return Ok(cached);
        }
        self.skills_cache.remove(skill);
        let (body, stamp) = self
            .read_with_stamp(skill, "SKILL.md", room)?
            .ok_or_else(|| format!("{skill}/SKILL.md is missing"))?;
        let description =
            description(&body).map_err(|error| format!("{skill}/SKILL.md: {error}"))?;
        let built = CachedSkill {
            stamp,
            body_len: body.len(),
            head_lower: format!("{skill}\n{description}").to_lowercase(),
            body_lower: body.to_lowercase(),
            description,
        };
        self.skills_cache.insert(skill.to_owned(), built);
        Ok(&self.skills_cache[skill])
    }

    /// The first `limit` records of every skill's `sources.json` whose title,
    /// URL, fact or limitations hold each word of `query`: title matches
    /// first, then by skill and place in the file. `matched` counts them all.
    /// Refuses a record `parse_source_record` refuses.
    fn sources(&mut self, query: &str, limit: usize) -> Result<(Value, Value)> {
        let words = words(query)?;
        let skills = discover_skills(&self.root)?;
        self.sources_cache
            .retain(|name, _| skills.binary_search(name).is_ok());
        // Only the first `limit` matches of each rank are kept.
        let mut found = [Vec::new(), Vec::new()];
        let mut matched = 0;
        let mut room = MAX_REPLY;
        for skill in &skills {
            let Some(file) = self.cached_sources(skill, &mut room)? else {
                continue;
            };
            for record in &file.records {
                let Some(rank) = record.rank(&words) else {
                    continue;
                };
                matched += 1;
                if found[rank].len() < limit {
                    found[rank].push(record.hit.clone());
                }
            }
        }
        // Skills come in name order, so each rank is in skill and file order.
        let [mut hits, rest] = found;
        hits.extend(rest);
        hits.truncate(limit);
        let structured = json!({"matched": matched, "sources": hits});
        Ok((json!([text(&structured.to_string())]), structured))
    }

    fn cached_sources(
        &mut self,
        skill: &str,
        room: &mut usize,
    ) -> Result<Option<&CachedSourcesFile>> {
        let path = self.skills.join(skill).join("sources.json");
        let state = file_state(&path)?;
        if let FileState::Stamp(stamp) = state
            && self
                .sources_cache
                .get(skill)
                .is_some_and(|cached| cached.stamp == Some(stamp))
        {
            let cached = &self.sources_cache[skill];
            *room = room
                .checked_sub(cached.file_len)
                .ok_or_else(|| past_cap(&format!("{skill}/sources.json")))?;
            return Ok(Some(cached));
        }
        self.sources_cache.remove(skill);
        if !matches!(state, FileState::Missing)
            && let Some((file, stamp)) = self.read_with_stamp(skill, "sources.json", room)?
        {
            let file_len = file.len();
            let parsed: Value = serde_json::from_str(&file)
                .map_err(|error| format!("{skill}/sources.json: {error}"))?;
            let raw_records = parsed["sources"]
                .as_array()
                .ok_or_else(|| format!("{skill}/sources.json has no sources list"))?;
            let mut records = Vec::with_capacity(raw_records.len());
            for (index, record) in raw_records.iter().enumerate() {
                records
                    .push(parse_source_record(record, skill).map_err(|error| {
                        format!("{skill}/sources.json record {index}: {error}")
                    })?);
            }
            self.sources_cache.insert(
                skill.to_owned(),
                CachedSourcesFile {
                    stamp,
                    file_len,
                    records,
                },
            );
            return Ok(Some(&self.sources_cache[skill]));
        }
        Ok(None)
    }

    /// A skill's `SKILL.md`, its sources file and the files in its
    /// `references` folder, which its `SKILL.md` tells the agent to read, each
    /// exactly as on disk, then their tree hash. Refuses the skill, returning
    /// none of it, when `expected` is given and the tree hash differs.
    fn get(&self, skill: &str, expected: Option<&str>) -> Result<(Value, Value)> {
        // Only a name list_skills returns is read, so a path, `..` or a
        // different spelling never reaches the file system.
        if !discover_skills(&self.root)?
            .iter()
            .any(|known| known == skill)
        {
            return Err(format!("no skill is named {skill:?}; list_skills gives the names").into());
        }
        let mut room = MAX_REPLY;
        let body = self.read_required(skill, "SKILL.md", &mut room)?;
        let mut tree = format!("SKILL.md\0{}\n", sha256(body.as_bytes()));
        let mut content = vec![text(&body)];
        let mut structured =
            json!({"name": skill, "skill_md": body, "sources_file": null, "sources": null});
        for file in ["sources.json", "sources.exempt.json"] {
            if let Some(sources) = self.read(skill, file, &mut room)? {
                tree.push_str(&format!("{file}\0{}\n", sha256(sources.as_bytes())));
                content.push(text(&sources));
                structured["sources_file"] = json!(file);
                structured["sources"] = json!(sources);
                break;
            }
        }
        let mut references = Vec::new();
        for (path, body) in self.references(skill, &mut room)? {
            tree.push_str(&format!("{path}\0{}\n", sha256(body.as_bytes())));
            content.push(text(&body));
            references.push(json!({"path": path, "text": body}));
        }
        let hash = sha256(tree.as_bytes());
        if let Some(expected) = expected
            && expected != hash
        {
            return Err(format!(
                "{skill} has tree hash {hash}, not the expected {expected}: the skill changed since it was pinned"
            )
            .into());
        }
        content.push(text(&format!("{TREE_SCHEME} {hash}")));
        structured["references"] = json!(references);
        structured["tree_sha256"] = json!(hash);
        structured["tree_scheme"] = json!(TREE_SCHEME);
        Ok((Value::Array(content), structured))
    }

    /// Each file in the skill's `references` folder, by name, as
    /// (`references/NAME`, text).
    fn references(&self, skill: &str, room: &mut usize) -> Result<Vec<(String, String)>> {
        let folder = within_root(&self.skills, &Path::new(skill).join("references"))
            .map_err(|error| format!("{skill}/references: {error}"))?;
        let Some(metadata) = optional_metadata(fs::symlink_metadata(&folder))? else {
            return Ok(Vec::new());
        };
        if !metadata.is_dir() {
            return Err(format!("{skill}/references is not a folder").into());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&folder)? {
            let name = entry?
                .file_name()
                .into_string()
                .map_err(|_| format!("{skill}/references holds a name that is not Unicode"))?;
            // The reply carries each name too, so names take from `room`.
            *room = room
                .checked_sub(name.len())
                .ok_or_else(|| past_cap(&format!("{skill}/references")))?;
            names.push(name);
        }
        names.sort();
        let mut files = Vec::new();
        for name in names {
            let path = format!("references/{name}");
            let body = self.read_required(skill, &path, room)?;
            files.push((path, body));
        }
        Ok(files)
    }

    fn read_required(&self, skill: &str, file: &str, room: &mut usize) -> Result<String> {
        self.read(skill, file, room)?.ok_or_else(|| {
            let reason = if file.starts_with("references/") {
                "disappeared"
            } else {
                "is missing"
            };
            format!("{skill}/{file} {reason}").into()
        })
    }

    /// The text of `file` in the skill folder, or `None` when it does not
    /// exist, taking its length from `room`. Refuses a path, or a link along
    /// it, that leaves `.claude/skills`, a file longer than `room` and a file
    /// that is not UTF-8.
    fn read(&self, skill: &str, file: &str, room: &mut usize) -> Result<Option<String>> {
        Ok(self
            .read_with_stamp(skill, file, room)?
            .map(|(text, _)| text))
    }

    fn read_with_stamp(
        &self,
        skill: &str,
        file: &str,
        room: &mut usize,
    ) -> Result<Option<(String, Option<FileStamp>)>> {
        let path = within_root(&self.skills, &Path::new(skill).join(file))
            .map_err(|error| format!("{skill}/{file}: {error}"))?;
        let Some(metadata) = optional_metadata(fs::symlink_metadata(&path))? else {
            return Ok(None);
        };
        if !metadata.is_file() {
            return Err(format!("{skill}/{file} is not a regular file").into());
        }
        let handle = File::open(&path)?;
        // Capture stamp from the open handle before reading so concurrent writes
        // cannot pair old bytes with a newer stamp.
        let stamp = handle
            .metadata()
            .ok()
            .and_then(|meta| FileStamp::from_metadata(&meta));
        let mut bytes = Vec::new();
        handle.take(*room as u64 + 1).read_to_end(&mut bytes)?;
        *room = room
            .checked_sub(bytes.len())
            .ok_or_else(|| past_cap(&format!("{skill}/{file}")))?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{skill}/{file} is not UTF-8"))?;
        Ok(Some((text, stamp)))
    }
}

fn optional_metadata(result: io::Result<fs::Metadata>) -> io::Result<Option<fs::Metadata>> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        other => other.map(Some),
    }
}

fn past_cap(path: &str) -> String {
    format!("{path} would take the reply past {} MiB", MAX_REPLY >> 20)
}

fn reply(id: Value, outcome: std::result::Result<Value, Fault>) -> Value {
    match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(Fault(code, message, data)) => {
            let mut error = json!({"code": code, "message": message});
            if let Some(data) = data {
                error["data"] = data;
            }
            json!({"jsonrpc": "2.0", "id": id, "error": error})
        }
    }
}

fn server_info() -> Value {
    json!({"name": "accounting-skills", "version": env!("CARGO_PKG_VERSION")})
}

/// A result as the 2026-07-28 revision requires it; earlier revisions ignore
/// the added fields.
fn complete(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["_meta"] = json!({SERVER_INFO_KEY: server_info()});
    result
}

fn text(body: &str) -> Value {
    json!({"type": "text", "text": body})
}

fn text_argument<'a>(arguments: &'a Map<String, Value>, name: &str) -> Result<&'a str> {
    Ok(arguments
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{name} must be a string"))?)
}

/// Parses and validates one `sources.json` record into its pre-lowercased
/// searchable fields and output payload. Refuses a title, URL or fact that is
/// not a string, and limitations, a check date or a verification status that is
/// neither a string nor absent.
fn parse_source_record(record: &Value, skill: &str) -> Result<CachedSource> {
    let field = |name: &str, required: bool| -> Result<String> {
        match &record[name] {
            Value::String(text) => Ok(text.to_lowercase()),
            Value::Null if !required => Ok(String::new()),
            _ => Err(format!("{name} must be a string").into()),
        }
    };
    for name in ["checked_at", "verification_status"] {
        if !matches!(&record[name], Value::String(_) | Value::Null) {
            return Err(format!("{name} must be a string").into());
        }
    }
    let title_lower = field("title", true)?;
    let rest_lower = [
        field("url", true)?,
        field("fact", true)?,
        field("limitations", false)?,
    ]
    .join("\n");
    let mut hit = json!({"skill": skill});
    for name in ["title", "url", "fact", "checked_at", "verification_status"] {
        hit[name] = record[name].clone();
    }
    Ok(CachedSource {
        title_lower,
        rest_lower,
        hit,
    })
}

/// The lower-cased words of a search query, of which there must be one.
fn words(query: &str) -> Result<Vec<String>> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Err("query must contain a word".into());
    }
    Ok(words)
}

/// The optional `limit` argument of `search_sources`: a whole number from 1
/// to `SOURCES_MAX`, `SOURCES_DEFAULT` when absent.
fn limit(arguments: &Map<String, Value>) -> Result<usize> {
    let Some(limit) = arguments.get("limit") else {
        return Ok(SOURCES_DEFAULT);
    };
    // JSON Schema counts 2.0 as an integer, so a whole float is taken too.
    limit
        .as_f64()
        .filter(|limit| limit.fract() == 0.0 && (1.0..=SOURCES_MAX as f64).contains(limit))
        .map(|limit| limit as usize)
        .ok_or_else(|| format!("limit must be a whole number from 1 to {SOURCES_MAX}").into())
}

/// The optional `sha256` argument of `get_skill`: 64 lower-case hex digits.
fn expected_hash(arguments: &Map<String, Value>) -> Result<Option<&str>> {
    match arguments.get("sha256") {
        None => Ok(None),
        Some(Value::String(hash))
            if hash.len() == 64
                && hash
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) =>
        {
            Ok(Some(hash))
        }
        Some(_) => Err("sha256 must be 64 lower-case hex digits".into()),
    }
}

fn tools() -> Value {
    let read_only = json!({"readOnlyHint": true, "openWorldHint": false});
    let string = |description: &str| json!({"type": "string", "description": description});
    json!([
        {
            "name": "list_skills",
            "description": "List every skill in the pack with its description.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false},
            "annotations": read_only,
        },
        {
            "name": "search_skills",
            "description": "List the skills whose name, description or SKILL.md contains every word of the query, ignoring case; name and description matches first.",
            "inputSchema": {
                "type": "object",
                "properties": {"query": string("Words to find, such as 'BAS GST'.")},
                "required": ["query"],
                "additionalProperties": false,
            },
            "annotations": read_only,
        },
        {
            "name": "get_skill",
            "description": "Return a skill's SKILL.md, then its sources.json (or sources.exempt.json), then each file in its references folder, exactly as in the pack, then their tree hash. Follow the SKILL.md.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": string("A name list_skills returns, such as 'bas-preparation'."),
                    "sha256": string("Optional: the tree hash a previous get_skill returned. The skill is refused if it has changed since."),
                },
                "required": ["name"],
                "additionalProperties": false,
            },
            "annotations": read_only,
        },
        {
            "name": "search_sources",
            "description": "List the primary sources (legislation, rulings and guidance) in every skill's sources.json whose title, URL, fact or limitations contain every word of the query, ignoring case: title matches first, then by skill. Each gives the skill that cites it, its title, URL, fact, check date and verification status; matched counts every match. Read the source itself before relying on it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": string("Words to find, such as 'Taxation Administration Act 388-52'."),
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": SOURCES_MAX,
                        "default": SOURCES_DEFAULT,
                        "description": format!("Optional: the most records to return, from 1 to {SOURCES_MAX}; {SOURCES_DEFAULT} when absent."),
                    },
                },
                "required": ["query"],
                "additionalProperties": false,
            },
            "annotations": read_only,
        },
    ])
}

/// The `description` field of a `SKILL.md` front matter block.
fn description(body: &str) -> Result<String> {
    let body = body.replace("\r\n", "\n");
    let raw = body
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .ok_or("front matter must open and close with '---'")?
        .0;
    Ok(card_mapping(raw)?["description"]
        .as_str()
        .ok_or("front matter needs a description")?
        .to_owned())
}

/// Answer each line of `input` on `output` until `input` ends.
fn serve(root: &Path, mut input: impl BufRead, mut output: impl Write) -> Result<()> {
    let mut server = Server::new(root)?;
    let mut line = Vec::new();
    loop {
        line.clear();
        if (&mut input)
            .take(MAX_LINE as u64 + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            return Ok(());
        }
        if line.len() > MAX_LINE && line.last() != Some(&b'\n') {
            skip_line(&mut input)?;
            let message = format!("a request line may hold at most {} MiB", MAX_LINE >> 20);
            write_reply(
                &mut output,
                &reply(Value::Null, Err(Fault(-32600, message, None))),
            )?;
            continue;
        }
        let line = line.strip_suffix(b"\n").unwrap_or(&line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        if let Some(answer) = server.handle(line) {
            write_reply(&mut output, &answer)?;
        }
    }
}

/// Discard `input` up to and including the next newline.
fn skip_line(input: &mut impl BufRead) -> io::Result<()> {
    loop {
        let buffer = input.fill_buf()?;
        if buffer.is_empty() {
            return Ok(());
        }
        if let Some(end) = buffer.iter().position(|byte| *byte == b'\n') {
            input.consume(end + 1);
            return Ok(());
        }
        let length = buffer.len();
        input.consume(length);
    }
}

/// Write `answer` as one line, or an internal error in its place when it
/// would pass `MAX_REPLY`.
fn write_reply(output: &mut impl Write, answer: &Value) -> Result<()> {
    let mut line = Capped(Vec::new());
    // serde_json escapes every newline inside a string, so one reply is one line.
    if serde_json::to_writer(&mut line, answer).is_err() {
        let message = format!("the reply would pass {} MiB", MAX_REPLY >> 20);
        line.0 = serde_json::to_vec(&reply(
            answer["id"].clone(),
            Err(Fault(-32603, message, None)),
        ))?;
    }
    line.0.push(b'\n');
    output.write_all(&line.0)?;
    output.flush()?;
    Ok(())
}

/// A buffer that refuses to grow past `MAX_REPLY`.
struct Capped(Vec<u8>);

impl Write for Capped {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.0.len() + bytes.len() > MAX_REPLY {
            return Err(io::Error::other("reply too long"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn cli(mut args: impl Iterator<Item = OsString>) -> Result<u8> {
    let mut root = std::env::current_dir()?;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--root") => {
                root = PathBuf::from(
                    args.next()
                        .filter(|arg| !arg.as_encoded_bytes().starts_with(b"-"))
                        .ok_or("--root requires a path")?,
                );
            }
            _ => return Err("usage: accounting-skills serve-mcp [--root PATH]".into()),
        }
    }
    serve(&root, io::stdin().lock(), io::stdout().lock())?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::{Capped, MAX_REPLY, Server};
    use std::fs;
    use std::io::{ErrorKind, Write};

    #[test]
    fn only_absent_files_have_no_metadata() {
        let absent = super::optional_metadata(Err(ErrorKind::NotFound.into()));
        assert!(absent.unwrap().is_none());
        let denied = super::optional_metadata(Err(ErrorKind::PermissionDenied.into()));
        assert_eq!(denied.unwrap_err().kind(), ErrorKind::PermissionDenied);
    }

    #[test]
    fn read_required_errors_when_file_missing() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join(".claude/skills/demo")).expect("mkdir");
        let server = Server::new(dir.path()).expect("open");
        let mut room = MAX_REPLY;
        let err = server
            .read_required("demo", "missing.md", &mut room)
            .unwrap_err();
        assert!(err.to_string().contains("demo/missing.md is missing"));
        let err = server
            .read_required("demo", "references/lost.md", &mut room)
            .unwrap_err();
        assert_eq!(err.to_string(), "demo/references/lost.md disappeared");
        Capped(Vec::new()).flush().expect("flush");
    }

    #[test]
    fn caches_skills_and_invalidates_on_edit_add_and_delete() {
        let dir = tempfile::tempdir().expect("tempdir");
        let skills = dir.path().join(".claude/skills");
        let alpha = skills.join("alpha");
        fs::create_dir_all(&alpha).expect("mkdir alpha");
        fs::write(
            alpha.join("SKILL.md"),
            "---\nname: alpha\ndescription: first desc\n---\nalpha body\n",
        )
        .expect("write alpha SKILL.md");

        let mut server = Server::new(dir.path()).expect("open");
        let (_, listed) = server.list(None).expect("list");
        assert_eq!(listed["skills"][0]["description"], "first desc");
        let (_, found) = server.list(Some("body")).expect("search body");
        assert_eq!(found["skills"][0]["name"], "alpha");
        let (_, head_hit) = server.list(Some("first")).expect("search head");
        assert_eq!(head_hit["skills"][0]["name"], "alpha");
        let (_, miss) = server.list(Some("absent")).expect("search miss");
        assert!(miss["skills"].as_array().expect("array").is_empty());

        let mut tiny_room = 1;
        assert!(server.cached_skill("alpha", &mut tiny_room).is_err());
        assert!(
            server
                .cached_skill("missing", &mut MAX_REPLY.clone())
                .is_err()
        );

        let dir_state = super::file_state(&alpha).expect("dir state");
        assert!(matches!(dir_state, super::FileState::Unstamped));
        let updated = "---\nname: alpha\ndescription: updated description\n---\nnew body text\n";
        let revised = "---\nname: alpha\ndescription: revised description\n---\nold body text\n";
        assert_eq!(updated.len(), revised.len());
        fs::write(alpha.join("SKILL.md"), updated).expect("edit alpha SKILL.md");
        let (_, listed) = server.list(None).expect("list after edit");
        assert_eq!(listed["skills"][0]["description"], "updated description");
        let file = fs::File::create(alpha.join("SKILL.md")).expect("recreate SKILL.md");
        (&file)
            .write_all(revised.as_bytes())
            .expect("rewrite same-length SKILL.md");
        file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(2))
            .expect("advance mtime");
        let (_, listed) = server.list(None).expect("list after same-length edit");
        assert_eq!(listed["skills"][0]["description"], "revised description");

        let beta = skills.join("beta");
        fs::create_dir_all(&beta).expect("mkdir beta");
        fs::write(
            beta.join("SKILL.md"),
            "---\nname: beta\ndescription: beta desc\n---\nbeta body\n",
        )
        .expect("write beta SKILL.md");
        let (_, listed) = server.list(None).expect("list after add");
        assert_eq!(listed["skills"].as_array().expect("array").len(), 2);

        fs::remove_dir_all(&beta).expect("remove beta");
        let (_, listed) = server.list(None).expect("list after delete");
        assert_eq!(listed["skills"].as_array().expect("array").len(), 1);
        assert!(server.skills_cache.contains_key("alpha"));
        assert!(!server.skills_cache.contains_key("beta"));
    }

    #[test]
    fn caches_sources_and_invalidates_on_edit_and_delete() {
        let dir = tempfile::tempdir().expect("tempdir");
        let alpha = dir.path().join(".claude/skills/alpha");
        let beta = dir.path().join(".claude/skills/beta");
        fs::create_dir_all(&alpha).expect("mkdir alpha");
        fs::create_dir_all(&beta).expect("mkdir beta");
        fs::write(
            alpha.join("SKILL.md"),
            "---\nname: alpha\ndescription: a\n---\n",
        )
        .expect("md");
        fs::write(
            beta.join("SKILL.md"),
            "---\nname: beta\ndescription: b\n---\n",
        )
        .expect("md");
        fs::write(
            alpha.join("sources.json"),
            concat!(
                r#"{"sources":[{"title":"First Ruling","#,
                r#""url":"https://example.invalid/1","fact":"fact one"}]}"#,
            ),
        )
        .expect("write alpha sources.json");

        let mut server = Server::new(dir.path()).expect("open");
        let (_, src) = server.sources("ruling", 10).expect("sources");
        assert_eq!(src["matched"], 1);
        assert_eq!(src["sources"][0]["title"], "First Ruling");
        let (_, src_warm) = server.sources("fact", 10).expect("sources warm");
        assert_eq!(src_warm["matched"], 1);
        let (_, src_miss) = server.sources("nomatch", 10).expect("sources miss");
        assert_eq!(src_miss["matched"], 0);

        let mut tiny_room = 1;
        assert!(server.cached_sources("alpha", &mut tiny_room).is_err());

        let updated_src = concat!(
            r#"{"sources":[{"title":"Updated Ruling Title","#,
            r#""url":"https://example.invalid/2","fact":"fact two"}]}"#,
        );
        let revised_src = concat!(
            r#"{"sources":[{"title":"Revised Ruling Title","#,
            r#""url":"https://example.invalid/3","fact":"fact six"}]}"#,
        );
        assert_eq!(updated_src.len(), revised_src.len());
        fs::write(alpha.join("sources.json"), updated_src).expect("edit alpha sources.json");
        let (_, src) = server.sources("updated", 10).expect("sources after edit");
        assert_eq!(src["matched"], 1);
        let file = fs::File::create(alpha.join("sources.json")).expect("recreate sources.json");
        (&file)
            .write_all(revised_src.as_bytes())
            .expect("rewrite same-length sources.json");
        file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(2))
            .expect("advance mtime");
        let (_, src) = server
            .sources("revised", 10)
            .expect("sources after same-length edit");
        assert_eq!(src["matched"], 1);

        fs::remove_file(alpha.join("sources.json")).expect("remove sources.json");
        let (_, src) = server.sources("updated", 10).expect("sources after delete");
        assert_eq!(src["matched"], 0);
    }

    #[test]
    fn sources_cache_rejects_malformed_files_and_call_routes_tools() {
        let dir = tempfile::tempdir().expect("tempdir");
        let alpha = dir.path().join(".claude/skills/alpha");
        fs::create_dir_all(&alpha).expect("mkdir alpha");
        fs::write(
            alpha.join("SKILL.md"),
            "---\nname: alpha\ndescription: a\n---\n",
        )
        .expect("md");
        let mut server = Server::new(dir.path()).expect("open");

        let mut list_params = serde_json::Map::new();
        list_params.insert("name".into(), serde_json::json!("list_skills"));
        assert!(matches!(
            server.call(&list_params),
            Ok(ref called) if called["isError"] == false
        ));
        assert!(
            server
                .read_with_stamp("alpha", "../x", &mut MAX_REPLY.clone())
                .is_err()
        );
        fs::create_dir(alpha.join("sub")).expect("mkdir sub");
        assert!(
            server
                .read_with_stamp("alpha", "sub", &mut MAX_REPLY.clone())
                .is_err()
        );
        assert!(server.read_with_stamp("alpha", "SKILL.md", &mut 1).is_err());
        fs::write(alpha.join("bad.bin"), [0xff]).expect("write bad utf8");
        assert!(
            server
                .read_with_stamp("alpha", "bad.bin", &mut MAX_REPLY.clone())
                .is_err()
        );

        for (body, expected) in [
            ("{bad json", "alpha/sources.json:"),
            ("{}", "alpha/sources.json has no sources list"),
            (
                r#"{"sources":[{"checked_at":123}]}"#,
                "checked_at must be a string",
            ),
            (r#"{"sources":[{"title":123}]}"#, "record 0:"),
        ] {
            fs::write(alpha.join("sources.json"), body).expect("write malformed");
            let err = server.sources("a", 10).unwrap_err().to_string();
            assert!(err.contains(expected), "{err}");
            assert!(!server.sources_cache.contains_key("alpha"));
        }
    }
}
