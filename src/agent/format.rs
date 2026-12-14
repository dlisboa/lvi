//! Turn one line of agent output into lines of the task log.
//!
//! `OutputFormat::Plain` keeps the line. `ClaudeStreamJson` reads the
//! objects of `claude --output-format stream-json`:
//!
//! | `type` | Log |
//! |---|---|
//! | `assistant`, a `text` part | the text |
//! | `assistant`, a `tool_use` part | `▸ Edit src/a.rs` |
//! | `result` | `— done in 12 s, $0.0412`, or `— error: …` |
//! | other (`system`, `user`) | nothing |
//!
//! A line that is not JSON is kept as it is: a crash message of the
//! program must not vanish.

use crate::config::agents::OutputFormat;
use crate::lsp::json::{self, Json};

/// The log lines for `line` of the standard output.
pub fn log_lines(format: OutputFormat, line: &str) -> Vec<String> {
    match format {
        OutputFormat::Plain => vec![line.to_string()],
        OutputFormat::ClaudeStreamJson => match json::parse(line) {
            Ok(value) => stream_json(&value),
            Err(_) if line.trim().is_empty() => Vec::new(),
            Err(_) => vec![line.to_string()],
        },
    }
}

fn stream_json(value: &Json) -> Vec<String> {
    match value.get("type").and_then(Json::as_str) {
        Some("assistant") => value
            .path(&["message", "content"])
            .and_then(Json::as_arr)
            .map_or_else(Vec::new, |parts| {
                parts.iter().flat_map(part_lines).collect()
            }),
        Some("result") => vec![result_line(value)],
        _ => Vec::new(),
    }
}

/// The lines of one `content` part of an assistant message.
fn part_lines(part: &Json) -> Vec<String> {
    match part.get("type").and_then(Json::as_str) {
        Some("text") => part
            .get("text")
            .and_then(Json::as_str)
            .map_or_else(Vec::new, |t| t.lines().map(str::to_string).collect()),
        Some("tool_use") => vec![tool_line(part)],
        _ => Vec::new(),
    }
}

/// `▸ Edit src/a.rs`: the tool and its most useful argument.
fn tool_line(part: &Json) -> String {
    let name = part.get("name").and_then(Json::as_str).unwrap_or("tool");
    let input = part.get("input");
    let arg = ["file_path", "command", "pattern", "path", "url"]
        .iter()
        .find_map(|k| input.and_then(|i| i.get(k)).and_then(Json::as_str));
    match arg {
        Some(arg) => format!("▸ {name} {}", arg.lines().next().unwrap_or("")),
        None => format!("▸ {name}"),
    }
}

fn result_line(value: &Json) -> String {
    if value.get("is_error").and_then(Json::as_bool) == Some(true) {
        let why = value
            .get("result")
            .and_then(Json::as_str)
            .unwrap_or("failed");
        return format!("— error: {}", why.lines().next().unwrap_or(""));
    }
    let secs = value.get("duration_ms").and_then(Json::as_u64).unwrap_or(0) / 1000;
    match value.get("total_cost_usd").and_then(json_f64) {
        Some(cost) => format!("— done in {secs} s, ${cost:.4}"),
        None => format!("— done in {secs} s"),
    }
}

fn json_f64(value: &Json) -> Option<f64> {
    match value {
        Json::Num(n) => Some(*n),
        #[allow(clippy::cast_precision_loss, reason = "a cost is a small number")]
        Json::Int(n) => Some(*n as f64),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: OutputFormat = OutputFormat::ClaudeStreamJson;

    #[test]
    fn plain_keeps_the_line() {
        assert_eq!(log_lines(OutputFormat::Plain, "hi there"), ["hi there"]);
    }

    #[test]
    fn assistant_text_and_tools() {
        let line = r#"{"type":"assistant","message":{"content":[
            {"type":"text","text":"Fixing it.\nOne moment."},
            {"type":"tool_use","name":"Edit","input":{"file_path":"src/a.rs"}},
            {"type":"tool_use","name":"Bash","input":{"command":"cargo test\n--all"}},
            {"type":"tool_use","name":"Think","input":{}}]}}"#
            .replace('\n', "");
        assert_eq!(
            log_lines(S, &line),
            [
                "Fixing it.",
                "One moment.",
                "▸ Edit src/a.rs",
                "▸ Bash cargo test",
                "▸ Think"
            ]
        );
    }

    #[test]
    fn result_lines() {
        let ok =
            r#"{"type":"result","is_error":false,"duration_ms":12400,"total_cost_usd":0.0412}"#;
        assert_eq!(log_lines(S, ok), ["— done in 12 s, $0.0412"]);
        let bad = r#"{"type":"result","is_error":true,"result":"rate limited\nretry"}"#;
        assert_eq!(log_lines(S, bad), ["— error: rate limited"]);
    }

    #[test]
    fn other_objects_and_bad_lines() {
        let none: [&str; 0] = [];
        assert_eq!(log_lines(S, r#"{"type":"system","subtype":"init"}"#), none);
        assert_eq!(log_lines(S, "   "), none);
        assert_eq!(log_lines(S, "panic: oops"), ["panic: oops"]);
    }
}
