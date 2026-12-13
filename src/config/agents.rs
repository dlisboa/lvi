//! The agent table. `user_config.rs` can add, remove or change agents.
//!
//! An agent is a program that gets a prompt and works on the project
//! (Claude Code, Codex, or any other). `:ai` starts it as a background
//! task. See `docs/agents.md`.

/// How a task treats the files of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    /// The agent runs in the project root and edits the working tree.
    /// Buffers that the agent changed reload (`docs/agents.md`).
    InPlace,
    /// The agent runs in the project root and is not meant to change
    /// files. lvi does not enforce this: the flags in the command must.
    ReadOnly,
    /// The agent runs in its own `git worktree`. The user applies its diff.
    Worktree,
}

/// How the prompt gets to the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptVia {
    /// In the command: each `{prompt}` word is replaced by the prompt.
    Arg,
    /// On the standard input of the program.
    Stdin,
}

/// How to read the standard output of the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Each line is a line of the log.
    Plain,
    /// `claude --output-format stream-json`: one JSON object on each line.
    ClaudeStreamJson,
}

/// How to start one agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSpec {
    /// The name that `:ai @name` uses.
    pub name: String,
    /// The program and its arguments. With `PromptVia::Arg`, a word that
    /// is exactly `{prompt}` becomes the prompt.
    pub command: Vec<String>,
    /// How the prompt gets to the program.
    pub prompt_via: PromptVia,
    /// How to read the output.
    pub output: OutputFormat,
    /// How the task treats the files.
    pub isolation: Isolation,
}

impl AgentSpec {
    /// The program name, for messages.
    pub fn program(&self) -> &str {
        self.command.first().map_or("", String::as_str)
    }
}

/// All agents.
#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// The agents.
    pub agents: Vec<AgentSpec>,
    /// The name of the agent that `:ai` uses without `@name`.
    pub default: String,
    /// At most this many tasks run at the same time. More tasks wait.
    pub max_parallel: usize,
}

impl Default for AgentConfig {
    fn default() -> Self {
        let words = |s: &str| s.split(' ').map(str::to_string).collect();
        Self {
            agents: vec![
                AgentSpec {
                    name: "claude".into(),
                    command: words(
                        "claude -p {prompt} --output-format stream-json --verbose \
                         --permission-mode acceptEdits",
                    ),
                    prompt_via: PromptVia::Arg,
                    output: OutputFormat::ClaudeStreamJson,
                    isolation: Isolation::InPlace,
                },
                AgentSpec {
                    name: "codex".into(),
                    command: words("codex exec {prompt}"),
                    prompt_via: PromptVia::Arg,
                    output: OutputFormat::Plain,
                    isolation: Isolation::InPlace,
                },
            ],
            default: "claude".into(),
            max_parallel: 3,
        }
    }
}

impl AgentConfig {
    /// The agent called `name`.
    pub fn find(&self, name: &str) -> Option<&AgentSpec> {
        self.agents.iter().find(|a| a.name == name)
    }

    /// The agent that `:ai` uses without `@name`.
    pub fn default_agent(&self) -> Option<&AgentSpec> {
        self.find(&self.default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_claude_and_codex_in_place() {
        let cfg = AgentConfig::default();
        let claude = cfg.default_agent().expect("the default agent exists");
        assert_eq!(claude.name, "claude");
        assert_eq!(claude.isolation, Isolation::InPlace);
        assert_eq!(claude.program(), "claude");
        assert!(claude.command.iter().any(|w| w == "{prompt}"));
        assert_eq!(cfg.find("codex").map(AgentSpec::program), Some("codex"));
        assert!(cfg.find("nope").is_none());
        assert!(cfg.max_parallel >= 1);
    }
}
