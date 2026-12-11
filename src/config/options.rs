//! Editor options: the settings that `:set` changes (Phase 2) and that
//! `user_config.rs` can set at build time.

/// All editor options, with their defaults in `Default`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each bool is an independent on/off option, as in vi's :set"
)]
pub struct Options {
    /// The width of a tab stop, in cells.
    pub tab_width: usize,
    /// Insert spaces for `<Tab>` (Task 1.10).
    pub expand_tab: bool,
    /// The minimum number of lines to keep above and below the cursor.
    pub scrolloff: usize,
    /// Show line numbers in the gutter.
    pub number: bool,
    /// Show line numbers relative to the cursor line (Phase 3).
    pub relative_number: bool,
    /// Highlight the line of the cursor.
    pub cursorline: bool,
    /// How long to wait after a lone Esc byte, in milliseconds.
    pub esc_timeout_ms: u64,
    /// How long to wait before the which-key popup shows (Phase 2).
    pub which_key_delay_ms: u64,
    /// The theme: from the terminal background, dark, light or your own.
    pub theme: ThemeChoice,
}

/// Which theme lvi uses.
#[derive(Debug, Clone, Copy, Default)]
pub enum ThemeChoice {
    /// Dark or light, from the terminal background (or the macOS
    /// appearance, if the terminal does not tell).
    #[default]
    Auto,
    /// The dark theme.
    Dark,
    /// The light theme.
    Light,
    /// A theme of your own: `ThemeChoice::Custom(my_theme)`.
    Custom(fn() -> crate::ui::theme::Theme),
}

impl Default for Options {
    fn default() -> Self {
        Self {
            tab_width: 4,
            expand_tab: true,
            scrolloff: 5,
            number: true,
            relative_number: false,
            cursorline: true,
            esc_timeout_ms: 25,
            which_key_delay_ms: 300,
            theme: ThemeChoice::Auto,
        }
    }
}

/// Two choices are equal if they are the same variant. Function pointers
/// have no reliable equality, so two `Custom` choices are always equal.
impl PartialEq for ThemeChoice {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

impl Eq for ThemeChoice {}
