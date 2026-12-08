use openidea_plugin::{Error, Event, Invocation, Plugin, host, register_plugin};

#[derive(Default)]
struct CopyLineReference;

register_plugin!(CopyLineReference);

impl Plugin for CopyLineReference {
    fn handle_events(&mut self, _: &[Event], _: &Invocation) {
        let formats = host::setting_string("formats").unwrap_or_default();
        let _ = host::set_context("claudeOnly", formats == "Claude Code");
        let _ = host::set_context("claude", matches!(formats.as_str(), "Claude Code" | "Both"));
    }

    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        _: Option<&str>,
    ) -> Result<Option<String>, Error> {
        let editor = ctx.editor().ok_or("Open a file in the editor first.")?;
        let selections = editor.selections()?;
        let range = selections.first().ok_or("No editor selection.")?;
        let first = range.start.line + 1;
        // An exclusive end at column zero belongs to the preceding line.
        let last = if range.end.character == 0 && range.end.line > range.start.line {
            range.end.line
        } else {
            range.end.line + 1
        };
        let lines = if first == last {
            first.to_string()
        } else {
            format!("{first}-{last}")
        };

        let claude =
            id == "claude" || host::setting_string("formats").as_deref() == Some("Claude Code");
        let mut mode = host::setting_string("path");
        if mode.as_deref() == Some("Set per format") {
            mode = host::setting_string(if claude { "claudePath" } else { "linePath" });
        }
        let mut path = editor.path();
        if mode.as_deref() == Some("Relative to project root")
            && let Some(project) = host::project_of(&path)
        {
            let root = project.root()?;
            if let Some(relative) = path
                .strip_prefix(root.trim_end_matches(['/', '\\']))
                .and_then(|tail| tail.strip_prefix(['/', '\\']))
            {
                path = relative.to_owned();
            }
        }

        let reference = if claude {
            let target = format!("{}#L{lines}", path.replace('\\', "/"));
            if path.contains(char::is_whitespace) {
                format!("@\"{target}\"")
            } else {
                format!("@{target}")
            }
        } else {
            format!("{path}:{lines}")
        };
        host::copy_to_clipboard(&reference)?;
        Ok(None)
    }
}
