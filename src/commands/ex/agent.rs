//! Ex commands for agent tasks: `:ai`, `:task-cancel`. The app does the
//! work (`ExRequest::Agent`), because only it starts processes.

use super::{ExArgs, ExCommand};
use crate::editor::tasks::TaskId;
use crate::editor::{AgentRequest, Editor, ExRequest, PickerRequest};

/// The commands of this module, in match order.
pub static COMMANDS: [ExCommand; 7] = [
    ExCommand {
        name: "ai",
        abbrev: "ai",
        aliases: &["agent"],
        doc: "Start a background agent task: :[range]ai [@agent] {prompt}",
        bang: false,
        takes_args: true,
        run: ai,
    },
    ExCommand {
        name: "tasks",
        abbrev: "tasks",
        aliases: &["task-list"],
        doc: "Open the picker of the agent tasks",
        bang: false,
        takes_args: false,
        run: tasks,
    },
    ExCommand {
        name: "task-open",
        abbrev: "task-open",
        aliases: &[],
        doc: "Show the log of an agent task (the newest one, or the id)",
        bang: false,
        takes_args: true,
        run: task_open,
    },
    ExCommand {
        name: "task-diff",
        abbrev: "task-diff",
        aliases: &[],
        doc: "Show the diff of a worktree task (the newest one to review, or the id)",
        bang: false,
        takes_args: true,
        run: task_diff,
    },
    ExCommand {
        name: "task-apply",
        abbrev: "task-apply",
        aliases: &[],
        doc: "Apply the changes of a worktree task; with !, merge with --3way",
        bang: true,
        takes_args: true,
        run: task_apply,
    },
    ExCommand {
        name: "task-discard",
        abbrev: "task-discard",
        aliases: &[],
        doc: "Delete the worktree of a task and its changes",
        bang: false,
        takes_args: true,
        run: task_discard,
    },
    ExCommand {
        name: "task-cancel",
        abbrev: "task-cancel",
        aliases: &[],
        doc: "Stop an agent task (the newest running one, or the id)",
        bang: false,
        takes_args: true,
        run: task_cancel,
    },
];

fn ai(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let (agent, prompt) = split_agent(&args.args);
    if prompt.is_empty() {
        return Err("E471: Argument required: :[range]ai [@agent] {prompt}".into());
    }
    editor
        .ex_requests
        .push(ExRequest::Agent(AgentRequest::Start {
            agent: agent.map(str::to_string),
            prompt: prompt.to_string(),
            lines: args.range.map(|r| (r.start, r.end)),
        }));
    Ok(())
}

/// `@name rest` gives `(Some(name), rest)`; any other text gives `(None, text)`.
fn split_agent(args: &str) -> (Option<&str>, &str) {
    let args = args.trim();
    match args.strip_prefix('@') {
        Some(rest) => {
            let (name, prompt) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            (Some(name), prompt.trim())
        }
        None => (None, args),
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "every ex command has the ExFn signature"
)]
fn tasks(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::Tasks);
    Ok(())
}

fn task_open(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let id = match parse_id(&args.args)? {
        Some(id) => id,
        None => editor
            .tasks
            .all()
            .last()
            .map(|t| t.id)
            .ok_or("E904: no tasks yet")?,
    };
    editor.open_task_window(id, std::time::Instant::now())
}

fn task_diff(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let id = match parse_id(&args.args)? {
        Some(id) => id,
        None => review_target(editor)?,
    };
    editor.open_task_diff(id, std::time::Instant::now())
}

/// The newest task that waits for review, or an error.
fn review_target(editor: &Editor) -> Result<TaskId, String> {
    editor
        .tasks
        .newest_pending_review()
        .ok_or_else(|| "E911: no worktree task waits for review".to_string())
}

fn task_apply(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let id = parse_id(&args.args)?;
    editor
        .ex_requests
        .push(ExRequest::Agent(AgentRequest::Apply {
            id,
            three_way: args.bang,
        }));
    Ok(())
}

fn task_discard(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let id = parse_id(&args.args)?;
    editor
        .ex_requests
        .push(ExRequest::Agent(AgentRequest::Discard(id)));
    Ok(())
}

fn task_cancel(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let id = parse_id(&args.args)?;
    editor
        .ex_requests
        .push(ExRequest::Agent(AgentRequest::Cancel(id)));
    Ok(())
}

/// An optional task id: `3` or `#3`.
///
/// # Errors
///
/// Returns `E474` for text that is not a number.
pub fn parse_id(text: &str) -> Result<Option<TaskId>, String> {
    let text = text.trim().trim_start_matches('#');
    if text.is_empty() {
        return Ok(None);
    }
    text.parse()
        .map(|n| Some(TaskId(n)))
        .map_err(|_| format!("E474: Invalid argument: {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_prefix() {
        assert_eq!(split_agent("fix it"), (None, "fix it"));
        assert_eq!(split_agent("@codex fix it"), (Some("codex"), "fix it"));
        assert_eq!(split_agent("@codex"), (Some("codex"), ""));
        assert_eq!(split_agent("  a @b "), (None, "a @b"));
    }

    #[test]
    fn ids() {
        assert_eq!(parse_id(""), Ok(None));
        assert_eq!(parse_id(" #12 "), Ok(Some(TaskId(12))));
        assert!(parse_id("x").is_err());
    }
}
