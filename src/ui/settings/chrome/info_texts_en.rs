pub(super) fn setting_help_details_en(setting_id: &str) -> (&'static str, &'static str) {
    match setting_id {
        "editor.fontFamily" => (
            "Sets the primary monospace font family for code tabs. Fallback fonts can be listed separated by commas.",
            "Takes effect immediately on open editor views.",
        ),
        "editor.lineHeight" => (
            "Controls vertical line spacing as a multiplier of the font size. Values between 1.35 and 1.55 improve readability.",
            "Takes effect immediately · Default: 1.40",
        ),
        "editor.lineNumbers" => (
            "Switches between absolute line numbers (On), distances relative to the cursor line (Relative), and hidden gutter numbers (Off).",
            "Takes effect immediately · Default: On",
        ),
        "editor.rendering" => (
            "Controls font ligatures (e.g. !=, =>), smooth scrolling, and the target column for word wrapping in the editor.",
            "Takes effect immediately · Default: Ligatures on, column 100",
        ),
        "editor.cursorStyle" => (
            "Configures the cursor shape (Line, Block, Underline) and blinking animation in the active code editor.",
            "Takes effect immediately · Default: Line + Blinking",
        ),
        "editor.editingAssist" => (
            "Groups editing helpers: insert spaces on Tab, bracket pair colorization, HTML auto-close tags, and commit characters.",
            "Takes effect immediately for new input.",
        ),
        "editor.whitespaceAndQuotes" => (
            "Sets when spaces and tabs are visually rendered (Off, Boundary, All) and whether quotes auto-close in pairs.",
            "Takes effect immediately · Default: Boundary, auto-quotes on",
        ),
        "editor.minimap.maxColumn" => (
            "Controls the width of the code overview strip on the right edge of the editor in pixels. Smaller values leave more room for code.",
            "Takes effect immediately · Default: 56 px",
        ),
        "files.autoSave" => (
            "Automatically saves modified files after a delay or when focus changes so edits are not lost.",
            "Takes effect immediately · Default: Off",
        ),
        "files.eol" => (
            "Defines the default line ending (LF for Linux/macOS, CRLF for Windows), trailing whitespace trimming, and final newline insertion.",
            "Applied on the next save.",
        ),
        "files.hotExitAndEncoding" => (
            "Enables Hot Exit (remembers unsaved changes on exit), picks the default text encoding, and caps file size for workspace search.",
            "Default: Hot Exit on, UTF-8, 2048 KB",
        ),
        "files.exclude" => (
            "Comma-separated list of folders and patterns skipped by workspace search and quick open (e.g. target, node_modules, .git).",
            "Takes effect on the next search.",
        ),
        "files.previewAndRepoMap" => (
            "Enables live auto-reload for the built-in web preview (HTML/CSS/JS/PHP/SVG) and configures .gitignore filtering and Repo-Map token budget.",
            "Default: Auto-reload & .gitignore on · 4000 tokens",
        ),
        "workbench.language" => (
            "Switches the entire UI (menus, dialogs, status bar, settings) across all available JSON language packs.",
            "Takes effect immediately without restart.",
        ),
        "workbench.colorTheme" => (
            "Selects the global color theme for editor, sidebars, dialogs, and the settings window (including your custom palette).",
            "Takes effect immediately · Default: CodeCraft Dark",
        ),
        "workbench.layoutDensity" => (
            "Tightens or restores padding and row spacing across the UI — useful on smaller displays.",
            "Takes effect immediately · Default: Default",
        ),
        "editor.autocompletePopup" => (
            "Enables or disables the automatic code completion popup while typing in the editor.",
            "Takes effect immediately · Default: Enabled",
        ),
        "editor.tabAndFontSize" => (
            "Controls indentation width per tab (2-8 spaces) and the primary editor font size in pixels.",
            "Takes effect immediately · Default: 4 spaces, 13.5 px",
        ),
        "editor.autoPairsAndIndent" => (
            "Automatically closes brackets/pairs as you type and preserves indentation intelligently on new lines.",
            "Takes effect immediately · Default: Both enabled",
        ),
        "editor.formattingAndView" => (
            "Quick toggles for word wrap, visible whitespace, code minimap, and format-on-save.",
            "Takes effect immediately · Saved in settings.json",
        ),
        "workbench.profile" => (
            "Switches panel layouts in one click between Default, Focus (minimal distractions), and AI-First presets.",
            "Takes effect immediately · Default: Default",
        ),
        "workbench.editor.tabGrouping" => (
            "Automatically groups open editor tabs by folder or file type and controls tab close-button behavior.",
            "Takes effect immediately on the tab bar.",
        ),
        "workbench.chrome" => (
            "Shows or hides chrome elements like breadcrumbs, status bar, and activity bar, and configures exit confirmation.",
            "Takes effect immediately on the main window.",
        ),
        "window.panelVisibility" => (
            "Toggles visibility of the left sidebar, right AI chat panel, and bottom terminal panel.",
            "Takes effect immediately on the main window.",
        ),
        "window.zoomLevel" => (
            "Scales the entire CodeCraft interface in 10% increments (-40% to +100%).",
            "Takes effect immediately · Default: 0 (100%)",
        ),
        "workbench.panelsAndStartup" => (
            "Controls primary panel visibility and whether the welcome page opens on startup.",
            "Takes effect immediately · Saved in settings.json",
        ),
        "terminal.integrated.defaultProfile.linux" => (
            "Selects the default shell (e.g. bash, zsh, python) launched for new integrated terminal tabs.",
            "Applied to newly opened terminal tabs.",
        ),
        "terminal.integrated.environment" => (
            "Configures independent terminal font size, default working directory for new tabs, and optional terminal bell.",
            "Default: 12.5 px, Workspace folder, bell off",
        ),
        "terminal.integrated.scrollback" => (
            "Sets how many output lines stay buffered in the terminal, plus cursor shape, wrapping, and close prompt.",
            "Takes effect immediately · Default: 2000 lines",
        ),
        "chat.context.attachActiveTab" => (
            "Automatically attaches the active editor file as context to new AI chat messages and opens LLM/API provider setup.",
            "Applied on the next chat request.",
        ),
        "chat.agent.safetyAndLimits" => (
            "Blocks destructive shell commands (rm -rf, sudo, force-push), stops repeated identical tool loops (Loop Guard), and caps agent steps.",
            "Takes effect immediately · Default: Safety filter & Loop Guard on",
        ),
        "chat.agent.context" => (
            "Controls whether compiler/LSP diagnostics and terminal output feed into AI context, plus the maximum context line limit.",
            "Applied on the next chat/agent request.",
        ),
        "chat.agent.behavior" => (
            "Controls model creativity (temperature), agent tool approval level, and an optional custom system instruction.",
            "Default: Temperature 0.20, Smart (Write/Shell)",
        ),
        "chat.agent.routingAndGates" => (
            "Configures automatic task routing, the Planner->Coder->Reviewer pipeline, model capability gates (Small/Medium/Large), and file write limits.",
            "Default: Auto-router & gates on · Max 8 files",
        ),
        "chat.learningLayer" => (
            "Enables the optional Learning Mode with plain explanations, live context budget meter, and explain hooks (off by default for pro workflow).",
            "Default: Learning Mode off · Budget & hooks on",
        ),
        "features.diagnosticsAndSnippets" => (
            "Toggles inline error hints at the end of editor lines (Error Lens) and opens your local snippets.json for editing.",
            "Takes effect immediately · Snippets stored in ~/.config/codecraft/",
        ),
        "features.lspSearchGit" => (
            "Configures LSP hover popups, autocomplete delay, default search options (case sensitivity, regex), and automatic Git refresh.",
            "Takes effect immediately on editor, search, and Git sidebar.",
        ),
        "features.lspRecoveryAndInstaller" => (
            "Automatically restarts crashed language servers (e.g. rust-analyzer) and suggests install commands for missing packages.",
            "Takes effect immediately · Default: Both enabled",
        ),
        "features.remoteSshLsp" => (
            "Launches language servers on a remote SSH host over stdio with a configurable default host and connection timeout.",
            "Applied on the next remote LSP start · Default: 5000 ms",
        ),
        "build.tasksAndDiagnostics" => (
            "Auto-discovers .vscode/tasks.json and Cargo build profiles, and jumps directly to the first compiler error.",
            "Applied on the next build run · Default: Enabled",
        ),
        "testing.discoveryAndDap" => (
            "Enables automatic test discovery for Cargo, Python, Go, and JavaScript in the Test Explorer plus DAP variable expansion sync.",
            "Takes effect immediately on Test Explorer and Debug panel.",
        ),
        "git.hunksAndMerge" => (
            "Displays changed line ranges (hunks) in the editor gutter and opens the 3-way diff3 merge view by default for conflicts.",
            "Takes effect immediately on editor and Git merge workflow.",
        ),
        "application.syncAndUpdates" => (
            "Opens the local Settings Sync dialog to export/import your configuration bundle and checks for new CodeCraft releases.",
            "Local-first with no cloud requirement.",
        ),
        "application.hybridSyncHub" => (
            "Configures the local LAN sync hub port, optional X-CodeCraft-Token protection, and a remote manifest sync URL.",
            "Default: LAN hub off · Port 8765 · Token protection on",
        ),
        "security.privacyInfo" => (
            "Opens the privacy statement: CodeCraft stores all settings, snippets, and sync bundles locally with zero telemetry.",
            "Zero telemetry · Local path ~/.config/codecraft/",
        ),
        "security.workspace.trust" => (
            "Protects against untrusted code in unfamiliar folders and lets you restrict AI features strictly to local models (e.g. Ollama).",
            "Takes effect immediately · Zero telemetry.",
        ),
        "security.sandboxAndSignatures" => (
            "Controls bwrap (Linux) / Seatbelt (macOS) / win-safe (Windows) process sandboxing (--unshare-net, read-only mounts) and strict Ed25519 manifest signature checks.",
            "Recommended: Keep all protections enabled.",
        ),
        "extensions.general" => (
            "Opens the Extensions sidebar directly in catalog mode or reloads local themes and snippets from ~/.codecraft/extensions/.",
            "Takes effect immediately without restart.",
        ),
        "extensions.autoUpdate" => (
            "Checks installed extensions against Open VSX in the background for newer versions.",
            "Applied on the next catalog refresh.",
        ),
        "extensions.catalog" => (
            "Sets how many extensions load per catalog page (25 / 50 / 100) and which Open VSX registry base URL is used.",
            "Default: 50 per page · https://open-vsx.org",
        ),
        "theme.basePreset" => (
            "Switches the base IDE color scheme (Dark, Midnight Blue, High Contrast, Light, or custom palette).",
            "Takes effect immediately · Saved in settings.json",
        ),
        "theme.quickAccent" => (
            "Applies a matching accent color to buttons, active tabs, focus rings, and selections in one click.",
            "Takes effect immediately · Switches to Custom theme",
        ),
        "theme.customAreas" => (
            "Lets you fine-tune each color surface individually (chrome, editor, inputs, hover, borders, text) and toggle light base mode.",
            "Takes effect live across all open panels.",
        ),
        "theme.welcomeLogoColor" => (
            "Controls coloring of the CodeCraft logo on the welcome page (original blue, theme accent, or custom colors).",
            "Takes effect immediately · Texture updates live",
        ),
        "theme.appIconColor" => (
            "Adjusts the title bar app icon colors to match your theme accent or custom colors.",
            "Takes effect immediately · Icon texture updates live",
        ),
        "keybindings.editor" => (
            "Defines core editor shortcuts (inline AI edit, toggle line comment, move line up, quick open).",
            "Saved in settings.json · Default: Ctrl+K, Ctrl+/, Alt+Up, Ctrl+P",
        ),
        "keybindings.tools" => (
            "Defines shortcuts for build tasks, go-to-symbol, integrated terminal, and the settings window.",
            "Saved in settings.json · Default: Ctrl+Shift+B, Ctrl+T, Ctrl+`, Ctrl+,",
        ),
        "guiDesigner.options" => (
            "Controls live preview, whether generated egui code is wrapped in pub fn render_generated_ui(...), and which marker tag (// BEGIN <TAG>) CodeCraft uses.",
            "Applies immediately in the GUI Designer tab · Default tag: CODECRAFT-GUI",
        ),
        "databases.options" => (
            "Configures automatic discovery of local SQLite/DuckDB files in the workspace and the default engine (SQLite, PostgreSQL, MySQL, Redis, DuckDB, MongoDB) for the Databases sidebar.",
            "Accessible via the left Activity Bar, File → Open Database, or the DB button in GUI Designer",
        ),
        "variables.options" => (
            "Controls the global project variable system (.codecraft/vars.json) for {{key}} template resolution in GUI widgets, colors, and DB connections, plus ENV export.",
            "Editable in the GUI Designer Vars tab · Secrets stay local to your workspace",
        ),
        "multiAi.options" => (
            "Controls whether CodeCraft runs a single AI, a linear Planner → Coder → Reviewer pipeline, or a multi-model team discourse with configurable rounds, auto-verification, and write limits.",
            "Takes effect immediately · Presets also configure matching roles and mode in Agent Chat",
        ),
        _ => (
            "This setting is stored in settings.json and controls the corresponding behavior in CodeCraft.",
            "Changes apply live and persist once you save settings.json.",
        ),
    }
}
