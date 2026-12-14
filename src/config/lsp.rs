//! The language server table. `user_config.rs` can add, remove or change
//! servers. vibi starts the first server for a language whose command is on
//! `PATH`.

use crate::lsp::json::Json;

/// All language servers.
#[derive(Debug, Clone, Default)]
pub struct LspConfig {
    /// The servers, in order of preference.
    pub servers: Vec<ServerSpec>,
}

/// How to start one language server.
#[derive(Debug, Clone)]
pub struct ServerSpec {
    /// The LSP `languageId`s that the server handles.
    pub languages: Vec<&'static str>,
    /// The program and its arguments.
    pub command: Vec<String>,
    /// Files or directories that mark the root of a server. If none of
    /// them (`.git` excluded) is in the project root of the file, the
    /// nearest directory above the file with a marker is the server root.
    /// See `lsp::registry::server_root`.
    pub roots: Vec<&'static str>,
    /// The `initializationOptions` of `initialize`.
    pub init_options: Option<Json>,
}

impl ServerSpec {
    /// The program name, for messages and `--health`.
    pub fn program(&self) -> &str {
        self.command.first().map_or("", String::as_str)
    }
}

/// A spec for `languages` with `command` (split on spaces) and the root
/// markers `roots` plus `.git`.
fn spec(languages: &[&'static str], command: &str, roots: &[&'static str]) -> ServerSpec {
    ServerSpec {
        languages: languages.to_vec(),
        command: command.split(' ').map(str::to_string).collect(),
        roots: roots.iter().copied().chain([".git"]).collect(),
        init_options: None,
    }
}

impl LspConfig {
    /// True if a server is configured for `language` (an LSP `languageId`).
    pub fn handles(&self, language: &str) -> bool {
        self.servers.iter().any(|s| s.languages.contains(&language))
    }

    /// The usual servers for the languages of spec §6.
    pub fn defaults() -> Self {
        let js = [
            "typescript",
            "typescriptreact",
            "javascript",
            "javascriptreact",
        ];
        let py_roots = ["pyproject.toml", "setup.py", "requirements.txt"];
        let rb_roots = ["Gemfile", ".ruby-version", "Rakefile"];
        let servers = vec![
            spec(&["rust"], "rust-analyzer", &["Cargo.toml"]),
            spec(
                &js,
                "typescript-language-server --stdio",
                &["package.json", "tsconfig.json"],
            ),
            spec(&["go"], "gopls", &["go.mod"]),
            spec(&["python"], "basedpyright-langserver --stdio", &py_roots),
            spec(&["python"], "pyright-langserver --stdio", &py_roots),
            spec(
                &["c", "cpp"],
                "clangd",
                &["compile_commands.json", "CMakeLists.txt"],
            ),
            spec(&["lua"], "lua-language-server", &[".luarc.json"]),
            spec(&["markdown"], "marksman server", &[]),
            spec(&["toml"], "taplo lsp stdio", &[]),
            spec(
                &["json"],
                "vscode-json-language-server --stdio",
                &["package.json"],
            ),
            spec(
                &["css"],
                "vscode-css-language-server --stdio",
                &["package.json"],
            ),
            spec(
                &["html"],
                "vscode-html-language-server --stdio",
                &["package.json"],
            ),
            spec(&["shellscript"], "bash-language-server start", &[]),
            spec(&["ruby"], "ruby-lsp", &rb_roots),
            spec(&["ruby"], "solargraph stdio", &rb_roots),
        ];
        Self { servers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruby_servers_in_order() {
        let config = LspConfig::defaults();
        let ruby: Vec<&ServerSpec> = config
            .servers
            .iter()
            .filter(|s| s.languages.contains(&"ruby"))
            .collect();
        let commands: Vec<String> = ruby.iter().map(|s| s.command.join(" ")).collect();
        assert_eq!(commands, ["ruby-lsp", "solargraph stdio"]);
        for spec in ruby {
            assert_eq!(spec.roots, ["Gemfile", ".ruby-version", "Rakefile", ".git"]);
        }
    }
}
