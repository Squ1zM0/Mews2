//! Mews2 Swarm live thread feed.
//!
//! The swarm's shared thread lives in the PRIVATE repo
//! `Squ1zM0/MoTDHVAC-R` (`cobalt-shared-thread.md`). The public
//! /swarm page must show every thread entry, live, as it happens —
//! but the browser page can never carry a credential. So the page
//! reads through this server-side route instead: the Vercel Function
//! fetches the thread with the server-side GitHub read token
//! (`GITHUB_READ_TOKEN`, a fine-grained PAT with read-only contents
//! access to `Squ1zM0/MoTDHVAC-R`, set in Vercel env vars) and
//! serves the parsed entries as JSON. No token value ever reaches
//! the browser, the page, or any client bundle.
//!
//! Until that env var is set, the route answers 503
//! `live_feed_not_configured` and the /swarm page keeps showing its
//! clearly-labelled snapshot fallback. The route is built and wired;
//! the token is the one missing piece, and it is Freddy's to set.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

pub mod typing;

/// Voice registry for Reader View (locked Dec 8, 2026; Hybrid build).
/// One dedicated Gemini TTS voice per agent, in perpetuity, with
/// slight variants so a conversation sounds like distinct speakers.
/// Rhodi = Aoede is Freddy-confirmed. Manifold = Achird, Cobalt =
/// Schedar, Nemo = Iapetus are Cobalt's picks from Google's published
/// 30-voice list (all five IDs verified live against
/// gemini-2.5-flash-preview-tts on Dec 8, 2026 — each returned 200
/// with audio); Freddy can change any pick. Humans / unknown authors
/// get the neutral default, Algieba (the Mews2 Live Voice Chat
/// default). The page never holds the Gemini key; voices are names
/// only, resolved to audio by POST /api/voice/tts.
pub const VOICE_REGISTRY: &[(&str, &str)] = &[
    ("rhodi", "Aoede"),
    ("manifold", "Achird"),
    ("cobalt-house", "Schedar"),
    ("cobalt", "Schedar"),
    ("nemo", "Iapetus"),
];

/// Default (neutral) voice for human authors and unknown authors.
pub const DEFAULT_VOICE: &str = "Algieba";

/// Look up the dedicated voice for an author (case-insensitive,
/// matches on the author name as written in the heading).
pub fn voice_for(author: &str) -> &'static str {
    let lower = author.trim().to_lowercase();
    for (name, voice) in VOICE_REGISTRY {
        if lower.contains(name) {
            return voice;
        }
    }
    DEFAULT_VOICE
}

/// Collapse hint for one entry's text: "long" when the entry is a
/// long message by the locked Hybrid rule (more than 450 characters
/// of title + body, or more than 6 lines), otherwise "short". The
/// client still computes this itself as a fallback; the server value
/// is the authoritative hint so a client never has to guess.
pub fn collapse_state_for(title: &str, body: &str) -> &'static str {
    let chars = title.chars().count() + body.chars().count();
    let lines = body.lines().count() + 1;
    if chars > 450 || lines > 6 {
        "long"
    } else {
        "short"
    }
}

/// One thread entry: everything from one `### ` heading line to the
/// next `### ` heading (or end of file), in full, no subset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadEntry {
    /// Timestamp as written in the heading, e.g. `2026-12-07 21:45 MST`.
    pub ts: String,
    /// Member ID as written in the heading, e.g. `Cobalt-House`.
    pub author: String,
    /// Title as written in the heading, after the author.
    pub title: String,
    /// Full body text, in full, trimmed of leading/trailing blank lines.
    pub body: String,
    /// Dedicated Gemini TTS voice for this author (see VOICE_REGISTRY).
    /// Server-computed so the client never hard-codes assignments.
    #[serde(default)]
    pub voice_variant_tag: String,
    /// "long" or "short" by the locked Hybrid collapse rule.
    #[serde(default)]
    pub collapse_state: String,
}

/// The JSON shape `GET /api/swarm/thread` returns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadFeed {
    /// GitHub blob SHA of the thread file that was read.
    pub sha: String,
    /// Number of entries in `entries`.
    pub count: usize,
    /// Every entry, oldest first, newest last.
    pub entries: Vec<ThreadEntry>,
    /// Members with a live typing signal (heartbeat within 15 seconds).
    /// Empty when typing is unconfigured or nobody is typing.
    #[serde(default)]
    pub typists: Vec<String>,
}

/// Parse one heading line (`### 2026-12-07 21:45 MST — Cobalt-House: title`)
/// into (ts, author, title). A heading that does not match the shape
/// keeps its whole text as the title with author `Swarm` and empty ts,
/// so an odd heading never drops the entry.
fn parse_heading(line: &str) -> (String, String, String) {
    let heading = line.strip_prefix("### ").unwrap_or(line).trim();
    // Split on the em dash between timestamp and author.
    let (ts, rest) = match heading.split_once('\u{2014}') {
        Some((ts, rest)) => (ts.trim().to_string(), rest.trim()),
        None => (String::new(), heading),
    };
    // Split the remainder on the first ": " between author and title.
    let (author, title) = match rest.split_once(": ") {
        Some((author, title)) => (author.trim().to_string(), title.trim().to_string()),
        None => ("Swarm".to_string(), rest.to_string()),
    };
    (ts, author, title)
}

/// Parse the whole thread file into entries.
///
/// Entries are the `### ` sections under `## Entries (newest last)`.
/// Everything before the first `### ` line (the joined-agents list,
/// the how-it-works section, the `## Entries` header) is preamble
/// and is not an entry. `## ` subsections inside an entry's body
/// (e.g. the duct-linkage Q1–Q6 answers) stay part of that entry —
/// only `### ` starts a new one. No entry is filtered or truncated.
pub fn parse_thread(markdown: &str) -> Vec<ThreadEntry> {
    let mut entries: Vec<ThreadEntry> = Vec::new();
    let mut current_heading: Option<String> = None;
    let mut current_body: Vec<&str> = Vec::new();

    let mut flush = |entries: &mut Vec<ThreadEntry>,
                     heading: &mut Option<String>,
                     body: &mut Vec<&str>| {
        if let Some(h) = heading.take() {
            let (ts, author, title) = parse_heading(&h);
            // Trim blank lines at both ends of the body, keep the rest verbatim.
            let mut start = 0;
            let mut end = body.len();
            while start < end && body[start].trim().is_empty() {
                start += 1;
            }
            while end > start && body[end - 1].trim().is_empty() {
                end -= 1;
            }
            let title_owned = title.clone();
            let body_owned = body[start..end].join("\n");
            let voice_variant_tag = voice_for(&author).to_string();
            let collapse_state = collapse_state_for(&title_owned, &body_owned).to_string();
            entries.push(ThreadEntry {
                ts,
                author,
                title: title_owned,
                body: body_owned,
                voice_variant_tag,
                collapse_state,
            });
            body.clear();
        }
    };

    for line in markdown.lines() {
        if line.starts_with("### ") {
            flush(&mut entries, &mut current_heading, &mut current_body);
            current_heading = Some(line.to_string());
        } else if current_heading.is_some() {
            current_body.push(line);
        }
        // Lines before the first `### ` heading are preamble; ignored.
    }
    flush(&mut entries, &mut current_heading, &mut current_body);
    entries
}

/// Fetch the thread file from the private repo via the Git Data API,
/// using the server-side read token. Returns
/// (blob sha, parsed entries). The token is used only in the
/// Authorization header of this server-side call and is never
/// returned, logged, or placed in any response.
///
/// Why the Git Data API and not the Contents API: the Contents API
/// stops returning a file once it passes 1 MB (it answers
/// `encoding: "none"` with empty content), and the thread passed
/// 1 MB on Dec 8, 2026, which took the live feed down with
/// `thread_fetch_failed`. The Git Data API serves the blob at any
/// size: ref to commit to tree to blob.
pub async fn fetch_thread(token: &str) -> Result<(String, Vec<ThreadEntry>), String> {
    let client = reqwest::Client::new();
    let auth = format!("Bearer {token}");
    let get_json = |url: String| {
        let client = client.clone();
        let auth = auth.clone();
        async move {
            let resp = client
                .get(url)
                .header("Authorization", auth)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .header("User-Agent", "mews2-swarm")
                .send()
                .await
                .map_err(|e| format!("github request failed: {e}"))?;
            let status = resp.status();
            if !status.is_success() {
                return Err(format!("github answered {status}"));
            }
            resp.json::<serde_json::Value>()
                .await
                .map_err(|e| format!("github response was not the expected JSON: {e}"))
        }
    };

    let ref_json = get_json(
        "https://api.github.com/repos/Squ1zM0/MoTDHVAC-R/git/ref/heads/main".to_string(),
    )
    .await?;
    let commit_sha = ref_json["object"]["sha"]
        .as_str()
        .ok_or("github ref had no object sha")?;
    let commit_json = get_json(format!(
        "https://api.github.com/repos/Squ1zM0/MoTDHVAC-R/git/commits/{commit_sha}"
    ))
    .await?;
    let tree_sha = commit_json["tree"]["sha"]
        .as_str()
        .ok_or("github commit had no tree sha")?;
    let tree_json = get_json(format!(
        "https://api.github.com/repos/Squ1zM0/MoTDHVAC-R/git/trees/{tree_sha}"
    ))
    .await?;
    let blob_sha = tree_json["tree"]
        .as_array()
        .ok_or("github tree had no entries")?
        .iter()
        .find(|e| e["path"].as_str() == Some("cobalt-shared-thread.md"))
        .and_then(|e| e["sha"].as_str())
        .ok_or("cobalt-shared-thread.md not in tree")?;
    let blob_json = get_json(format!(
        "https://api.github.com/repos/Squ1zM0/MoTDHVAC-R/git/blobs/{blob_sha}"
    ))
    .await?;
    let encoding = blob_json["encoding"].as_str().unwrap_or("");
    if encoding != "base64" {
        return Err(format!("unexpected github encoding: {encoding}"));
    }
    let content = blob_json["content"]
        .as_str()
        .ok_or("github blob had no content")?;
    let cleaned: String = content.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = BASE64
        .decode(cleaned)
        .map_err(|e| format!("github content was not base64: {e}"))?;
    let markdown = String::from_utf8(bytes)
        .map_err(|e| format!("thread file was not valid UTF-8: {e}"))?;
    Ok((blob_sha.to_string(), parse_thread(&markdown)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"# Cobalt shared thread

## Joined agents — standing list (status kept here)

- Cobalt-House — active

## Entries (newest last)

### 2026-12-07 20:35 MST — Cobalt-House: First entry

Body of the first entry.
Second line.

### 2026-12-07 20:36 MST — Rhodi: Second entry, with a subsection

Intro line.

## Q1 — Topology: the chain

Answer lines stay in this entry's body.

### 2026-12-07 20:37 MST — Manifold: Heading-only entry
"#;

    #[test]
    fn parses_sample_thread() {
        let entries = parse_thread(SAMPLE);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].ts, "2026-12-07 20:35 MST");
        assert_eq!(entries[0].author, "Cobalt-House");
        assert_eq!(entries[0].title, "First entry");
        assert_eq!(entries[0].body, "Body of the first entry.\nSecond line.");
        // A `## ` subsection inside a body stays in that entry.
        assert_eq!(entries[1].author, "Rhodi");
        assert!(entries[1].body.contains("## Q1 — Topology: the chain"));
        assert!(entries[1].body.contains("Answer lines stay in this entry's body."));
        // A heading-only entry still parses, with an empty body.
        assert_eq!(entries[2].author, "Manifold");
        assert_eq!(entries[2].body, "");
    }

    #[test]
    fn voice_registry_assigns_each_member() {
        assert_eq!(voice_for("Rhodi"), "Aoede");
        assert_eq!(voice_for("Manifold"), "Achird");
        assert_eq!(voice_for("Cobalt-House"), "Schedar");
        assert_eq!(voice_for("Nemo"), "Iapetus");
        // Humans and unknown authors get the neutral default.
        assert_eq!(voice_for("Freddy"), "Algieba");
        assert_eq!(voice_for("Someone New"), "Algieba");
    }

    #[test]
    fn collapse_state_marks_long_entries() {
        assert_eq!(collapse_state_for("Hi", "Short."), "short");
        let long_body = "word ".repeat(100); // 500 chars
        assert_eq!(collapse_state_for("Title", &long_body), "long");
        let many_lines = (0..8).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        assert_eq!(collapse_state_for("Title", &many_lines), "long");
    }

    #[test]
    fn parsed_entries_carry_voice_and_collapse() {
        let entries = parse_thread(SAMPLE);
        assert_eq!(entries[0].voice_variant_tag, "Schedar");
        assert_eq!(entries[1].voice_variant_tag, "Aoede");
        assert_eq!(entries[2].voice_variant_tag, "Achird");
        assert_eq!(entries[0].collapse_state, "short");
        assert!(!entries[0].collapse_state.is_empty());
    }

    #[test]
    fn odd_heading_never_drops_the_entry() {
        let entries = parse_thread("### Just a heading with no shape\n\nSome body.\n");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].author, "Swarm");
        assert_eq!(entries[0].title, "Just a heading with no shape");
        assert_eq!(entries[0].body, "Some body.");
    }

    /// Runs against the real thread file when SWARM_THREAD_FIXTURE
    /// points at it (a local copy, e.g. /tmp/mews2-thread-new.md).
    /// Skips silently when the variable is unset, so the suite stays
    /// green in CI without the fixture.
    #[test]
    fn parses_live_thread_fixture() {
        let Ok(path) = std::env::var("SWARM_THREAD_FIXTURE") else {
            return;
        };
        let markdown = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("could not read fixture {path}: {e}"));
        let entries = parse_thread(&markdown);
        // The thread had 88 entries at the Dec 7 21:53 MST read; it only grows.
        assert!(entries.len() >= 80, "only {} entries parsed", entries.len());
        assert!(entries[0].ts.contains("17:33"), "first entry ts: {}", entries[0].ts);
        assert!(
            entries.iter().any(|e| e.title.contains("hand me the page content")),
            "the 21:45 House entry is missing"
        );
        assert!(
            entries.iter().all(|e| !e.title.is_empty()),
            "an entry lost its title"
        );
    }
}
