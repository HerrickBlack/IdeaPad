#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use cpui::{
    App, Bitmap, FileDialog, FileDialogOutcome, IconName, Key, Options, Response, Shortcut, Sizing,
    Ui, Widget, Window,
};
use printpdf::*;
use pulldown_cmark::{Parser, html};
use std::path::{Path, PathBuf};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_NUMBER: &str = "1013";
const BUILD_TYPE: &str = "Development";

#[derive(Clone, PartialEq, Eq)]
enum PendingDocumentAction {
    New,
    Open,
    OpenRecent(PathBuf),
}

struct StatusBar<'a> {
    status: &'a str,
    format_label: &'a str,
    word_count: usize,
    zoom: &'a mut f32,
}

impl<'a> StatusBar<'a> {
    fn new(status: &'a str, format_label: &'a str, word_count: usize, zoom: &'a mut f32) -> Self {
        Self {
            status,
            format_label,
            word_count,
            zoom,
        }
    }
}

impl Widget for StatusBar<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.row()
            .w(Sizing::FILL)
            .h(32.0)
            .px(14.0)
            .gap(12.0)
            .bg_surface()
            .children(|ui| {
                ui.text(self.status).text_sm().muted();
                ui.spacer();
                ui.text(format_args!("{} words", self.word_count))
                    .text_sm()
                    .muted();
                ui.text(self.format_label).text_sm().muted();
                let zoom_pct = (*self.zoom * 100.0).round() as i32;
                ui.text(format_args!("{zoom_pct}%")).text_sm().muted();
                ui.slider(self.zoom, 0.5..=2.0).w(120.0);
            });

        ui.canvas(0, 0).paint(|_| {})
    }
}

#[derive(Default)]
struct IdeaPad {
    draft: String,
    preview_mode: bool,
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    status: String,
    format_label: String,
    zoom: f32,
    current_path: Option<PathBuf>,
    find_text: String,
    replace_text: String,
    find_status: String,
    editor_response: Option<Response>,
    baseline_draft: String,
    close_confirming: bool,
    pending_document_action: Option<PendingDocumentAction>,
    recent_paths: Vec<PathBuf>,
    pending_close: bool,
}

impl IdeaPad {
    fn new() -> Self {
        let draft = String::new();
        Self {
            draft: draft.clone(),
            preview_mode: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            status: "Ready to Write".into(),
            format_label: "Markdown (md)".into(),
            zoom: 1.0,
            current_path: None,
            find_text: String::new(),
            replace_text: String::new(),
            find_status: String::new(),
            editor_response: None,
            baseline_draft: draft,
            close_confirming: false,
            pending_document_action: None,
            recent_paths: load_recent_paths(),
            pending_close: false,
        }
    }

    fn is_dirty(&self) -> bool {
        self.draft != self.baseline_draft
    }

    // Starts a clean document while preserving the baseline used for unsaved-state detection.
    fn new_document(&mut self) {
        self.draft.clear();
        self.baseline_draft.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.current_path = None;
        self.preview_mode = false;
        self.status = "New document".into();
    }

    fn add_recent(&mut self, path: &Path) {
        // Keep the most recent documents unique and bounded, both in memory and on disk.
        self.recent_paths.retain(|recent| recent != path);
        self.recent_paths.insert(0, path.to_path_buf());
        self.recent_paths.truncate(8);
        save_recent_paths(&self.recent_paths);
    }

    fn open_document(&mut self, path: &Path) {
        match std::fs::read_to_string(path) {
            Ok(draft) => {
                self.draft = draft;
                self.baseline_draft = self.draft.clone();
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.current_path = Some(path.to_path_buf());
                self.status = format!("Opened {}", path.display());
                self.add_recent(path);
            }
            Err(error) => self.status = format!("Open failed: {error}"),
        }
    }

    fn push_undo_snapshot(&mut self) {
        if self.undo_stack.last() != Some(&self.draft) {
            self.undo_stack.push(self.draft.clone());
            self.redo_stack.clear();
        }
    }

    fn insert_markdown(&mut self, snippet: &str, label: &str) {
        self.push_undo_snapshot();
        if !self.draft.is_empty() && !self.draft.ends_with('\n') && !self.draft.ends_with(' ') {
            self.draft.push('\n');
        }
        self.draft.push_str(snippet);
        self.preview_mode = false;
        self.status = format!("Inserted {label}");
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.draft.clone());
            self.draft = prev;
            self.status = "Undid last change".into();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.draft.clone());
            self.draft = next;
            self.status = "Redid change".into();
        }
    }

    fn show_header(&self, ui: &mut Ui<'_>) {
        ui.row()
            .w(Sizing::FILL)
            .h(38.0)
            .px(14.0)
            .drag_window()
            .bg_surface()
            .children(|ui| {
                ui.text("IdeaPad").text_sm();
                if self.is_dirty() {
                    ui.column().w(12.0).h(Sizing::FILL).children(|_| {});
                    ui.text("Unsaved").text_sm().muted();
                }
                ui.spacer();
                ui.text(format_args!(
                    "v{APP_VERSION} · Build {BUILD_NUMBER} {BUILD_TYPE}"
                ))
                .text_sm()
                .muted();
                ui.column().w(18.0).h(Sizing::FILL).children(|_| {});
                if ui
                    .button("Minimize")
                    .icon(IconName::Minus)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Minimize")
                    .clicked()
                {
                    ui.minimize_window();
                }
                let maximized = ui.window_maximized();
                if ui
                    .button(if maximized { "Restore" } else { "Maximize" })
                    .icon(if maximized {
                        IconName::WindowRestore
                    } else {
                        IconName::WindowMaximize
                    })
                    .icon_only()
                    .tooltip(if maximized { "Restore" } else { "Maximize" })
                    .small()
                    .ghost()
                    .maximize_button()
                    .clicked()
                {
                    ui.set_window_maximized(!maximized);
                }
                if ui
                    .button("Close")
                    .icon(IconName::Close)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Close")
                    .clicked()
                {
                    ui.request_close();
                }
            });
    }

    fn show_toolbar(&mut self, ui: &mut Ui<'_>) {
        ui.row()
            .w(Sizing::FILL)
            .h(44.0)
            .px(12.0)
            .gap(8.0)
            .items_center()
            .bg_surface()
            .children(|ui| {
                ui.row().gap(4.0).children(|ui| {
                    if ui
                        .button("New")
                        .icon(IconName::FileText)
                        .small()
                        .ghost()
                        .tooltip("New document (Ctrl+N)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('n'))
                    {
                        if self.is_dirty() {
                            self.pending_document_action = Some(PendingDocumentAction::New);
                            ui.open_dialog("unsaved-document");
                        } else {
                            self.new_document();
                        }
                    }
                    if ui
                        .button("Save")
                        .icon(IconName::Save)
                        .small()
                        .ghost()
                        .tooltip("Save (Ctrl+S)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('s'))
                    {
                        if let Some(path) = self.current_path.clone() {
                            match std::fs::write(&path, &self.draft) {
                                Ok(_) => {
                                    self.baseline_draft = self.draft.clone();
                                    self.add_recent(&path);
                                    self.status = format!("Saved {}", path.display());
                                }
                                Err(error) => self.status = format!("Save failed: {error}"),
                            }
                        } else {
                            ui.show_file_dialog(
                                "save-as",
                                FileDialog::save_file()
                                    .file_name("IdeaPad.md")
                                    .filter("Markdown", &["md"]),
                            );
                        }
                    }
                    if ui
                        .button("Save As")
                        .icon(IconName::Save)
                        .small()
                        .ghost()
                        .tooltip("Save As (Ctrl+Shift+S)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('s').shift())
                    {
                        ui.show_file_dialog(
                            "save-as",
                            FileDialog::save_file()
                                .file_name("IdeaPad.md")
                                .filter("Markdown", &["md"]),
                        );
                    }
                    if ui
                        .button("Open")
                        .icon(IconName::FolderOpen)
                        .small()
                        .ghost()
                        .tooltip("Open (Ctrl+O)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('o'))
                    {
                        if self.is_dirty() {
                            self.pending_document_action = Some(PendingDocumentAction::Open);
                            ui.open_dialog("unsaved-document");
                        } else {
                            ui.show_file_dialog(
                                "open",
                                FileDialog::open_file()
                                    .filter("Markdown", &["md", "markdown", "txt"]),
                            );
                        }
                    }
                    if ui
                        .button("Recent")
                        .icon(IconName::History)
                        .small()
                        .ghost()
                        .tooltip("Recent documents")
                        .clicked()
                    {
                        ui.open_dialog("recent");
                    }
                });

                ui.spacer();

                ui.row().gap(4.0).children(|ui| {
                    if ui
                        .button("Find")
                        .icon(IconName::Search)
                        .small()
                        .ghost()
                        .tooltip("Find and replace (Ctrl+F)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('f'))
                        || ui.shortcut_pressed(Shortcut::command('h'))
                    {
                        ui.open_dialog("find");
                    }
                    if ui.shortcut_pressed(Shortcut::command('p')) {
                        self.preview_mode = !self.preview_mode;
                    }
                    if ui.switch(&mut self.preview_mode, "Preview").changed()
                        || ui.shortcut_pressed(Shortcut::command('p'))
                    {
                        self.status = if self.preview_mode {
                            "Switched to Markdown Preview".into()
                        } else {
                            "Switched to Markdown Editor".into()
                        };
                    }
                });

                ui.row().gap(4.0).children(|ui| {
                    if ui
                        .button("Export PDF")
                        .icon(IconName::FileText)
                        .small()
                        .ghost()
                        .tooltip("Export As PDF (Ctrl+E)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('e'))
                    {
                        ui.show_file_dialog(
                            "export-pdf",
                            FileDialog::save_file()
                                .file_name("IdeaPad.pdf")
                                .filter("PDF", &["pdf"]),
                        );
                    }
                    if ui
                        .button("Help")
                        .icon(IconName::Info)
                        .icon_only()
                        .small()
                        .ghost()
                        .tooltip("Keyboard shortcuts (F1)")
                        .clicked()
                        || ui.key_pressed(Key::F1)
                    {
                        ui.open_dialog("shortcuts");
                    }
                    if ui
                        .button("Undo")
                        .icon(IconName::Undo)
                        .icon_only()
                        .small()
                        .ghost()
                        .tooltip("Undo (Ctrl+Z)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('z'))
                    {
                        self.undo();
                    }
                    if ui
                        .button("Redo")
                        .icon(IconName::Redo)
                        .icon_only()
                        .small()
                        .ghost()
                        .tooltip("Redo (Ctrl+Y)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('y'))
                        || ui.shortcut_pressed(Shortcut::command('z').shift())
                    {
                        self.redo();
                    }
                    if ui
                        .button("About")
                        .icon(IconName::Info)
                        .icon_only()
                        .small()
                        .ghost()
                        .tooltip("About IdeaPad (Ctrl+I)")
                        .clicked()
                        || ui.shortcut_pressed(Shortcut::command('i'))
                    {
                        ui.open_dialog("about");
                    }
                });
            });
    }

    fn show_markdown_bar(&mut self, ui: &mut Ui<'_>) {
        ui.row()
            .w(Sizing::FILL)
            .h(34.0)
            .px(14.0)
            .py(4.0)
            .gap(6.0)
            .bg_surface()
            .children(|ui| {
                if ui
                    .button("Heading 1")
                    .icon(IconName::Heading1)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Heading1")
                    .clicked()
                {
                    self.insert_markdown("# ", "heading");
                }
                if ui
                    .button("Bold")
                    .icon(IconName::Bold)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Bold")
                    .clicked()
                {
                    self.insert_markdown("****", "bold markers");
                }
                if ui
                    .button("List")
                    .icon(IconName::List)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("List")
                    .clicked()
                {
                    self.insert_markdown("- ", "list item");
                }
                if ui
                    .button("Quote")
                    .icon(IconName::Quote)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Quote")
                    .clicked()
                {
                    self.insert_markdown("> ", "quote");
                }
                if ui
                    .button("Code")
                    .icon(IconName::Code)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip("Code")
                    .clicked()
                {
                    self.insert_markdown("```\n\n```", "code block");
                }
            });
    }

    fn show_preview(&self, ui: &mut Ui<'_>) {
        ui.scroll()
            .w(Sizing::FILL)
            .h(Sizing::FILL)
            .p(12.0)
            .bg_surface()
            .children(|ui| {
                ui.column().w(Sizing::FILL).gap(8.0).children(|ui| {
                    let mut in_code_block = false;
                    let mut code = String::new();

                    for line in self.draft.lines().chain(std::iter::once("")) {
                        let trimmed = line.trim_start();
                        if trimmed.starts_with("```") {
                            if in_code_block {
                                ui.column()
                                    .w(Sizing::FILL)
                                    .p(10.0)
                                    .bg_muted()
                                    .rounded_md()
                                    .children(|ui| {
                                        ui.text(code.trim_end()).mono();
                                    });
                                code.clear();
                            }
                            in_code_block = !in_code_block;
                            continue;
                        }
                        if in_code_block {
                            if !code.is_empty() {
                                code.push('\n');
                            }
                            code.push_str(line);
                            continue;
                        }

                        if trimmed.is_empty() {
                            continue;
                        } else if let Some(h1) = trimmed.strip_prefix("# ") {
                            ui.heading(preview_inline(h1));
                        } else if let Some(h2) = trimmed.strip_prefix("## ") {
                            ui.text(preview_inline(h2)).font_bold();
                        } else if let Some(h3) = trimmed.strip_prefix("### ") {
                            ui.text(preview_inline(h3)).font_semibold();
                        } else if let Some(h4) = trimmed.strip_prefix("#### ") {
                            ui.text(preview_inline(h4)).font_bold();
                        } else if let Some(h5) = trimmed.strip_prefix("##### ") {
                            ui.text(preview_inline(h5)).font_medium();
                        } else if let Some(h6) = trimmed.strip_prefix("###### ") {
                            ui.text(preview_inline(h6)).text_sm().font_medium();
                        } else if is_horizontal_rule(trimmed) {
                            ui.column().w(Sizing::FILL).h(1.0).bg_muted();
                        } else if let Some(item) = trimmed
                            .strip_prefix("- ")
                            .or_else(|| trimmed.strip_prefix("* "))
                        {
                            ui.text(format_args!("• {}", preview_inline(item)))
                                .text_sm();
                        } else if let Some((number, item)) = ordered_list_item(trimmed) {
                            ui.text(format_args!("{number}. {}", preview_inline(item)))
                                .text_sm();
                        } else if let Some(quote) = trimmed.strip_prefix("> ") {
                            ui.text(format_args!("“{}”", preview_inline(quote)))
                                .text_sm()
                                .muted();
                        } else if trimmed.contains('|') && is_table_row(trimmed) {
                            ui.row().w(Sizing::FILL).gap(8.0).children(|ui| {
                                for cell in table_cells(trimmed) {
                                    ui.text(preview_inline(cell)).text_sm().mono();
                                }
                            });
                        } else {
                            ui.text(preview_inline(line)).text_sm();
                        }
                    }

                    // Keep an unterminated opening fence useful instead of silently dropping its code.
                    if in_code_block && !code.is_empty() {
                        ui.column()
                            .w(Sizing::FILL)
                            .p(10.0)
                            .bg_muted()
                            .rounded_md()
                            .children(|ui| {
                                ui.text(code.trim_end()).mono();
                            });
                    }
                });
            });
    }
}

fn preview_inline(text: &str) -> String {
    let text = text
        .replace("***", "")
        .replace("**", "")
        .replace("__", "")
        .replace('*', "")
        .replace('_', "");
    let mut output = String::new();
    let mut rest = text.as_str();
    while let Some(open) = rest.find('[') {
        output.push_str(&rest[..open]);
        let Some(close) = rest[open + 1..].find(']') else {
            output.push_str(rest);
            return output;
        };
        let close = open + 1 + close;
        let label = &rest[open + 1..close];
        output.push_str(label);
        if rest[close + 1..].starts_with('(') {
            if let Some(end) = rest[close + 2..].find(')') {
                rest = &rest[close + 2 + end + 1..];
                continue;
            }
        }
        rest = &rest[close + 1..];
    }
    output.push_str(rest);
    output
}

fn ordered_list_item(text: &str) -> Option<(usize, &str)> {
    let dot = text.find('.')?;
    let number = text[..dot].parse().ok()?;
    let item = text[dot + 1..].trim_start();
    (!item.is_empty()).then_some((number, item))
}

fn is_horizontal_rule(text: &str) -> bool {
    // Markdown horizontal rules use at least three of -, *, or _ characters (spaces allowed).
    let text = text.replace(' ', "");
    text.len() >= 3 && text.chars().all(|c| matches!(c, '-' | '*' | '_'))
}

fn is_table_row(text: &str) -> bool {
    text.contains('|')
        && text
            .split('|')
            .map(str::trim)
            .any(|cell| !cell.is_empty() && !cell.chars().all(|c| c == '-' || c == ':'))
}

fn table_cells(text: &str) -> Vec<&str> {
    text.trim_matches('|')
        .split('|')
        .map(str::trim)
        .filter(|cell| !cell.is_empty())
        .collect()
}

fn recent_file_path() -> Option<PathBuf> {
    // Recent-document metadata is app-local and may be unavailable on non-Windows platforms.
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|root| root.join("IdeaPad").join("recent.txt"))
}

fn load_recent_paths() -> Vec<PathBuf> {
    let Some(path) = recent_file_path() else {
        return Vec::new();
    };
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .take(8)
        .collect()
}

fn save_recent_paths(paths: &[PathBuf]) {
    let Some(path) = recent_file_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let contents = paths
        .iter()
        .map(|path| path.to_string_lossy())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = std::fs::write(path, contents);
}

fn ensure_markdown_extension(path: &Path) -> PathBuf {
    if path.extension().is_some() {
        path.to_path_buf()
    } else {
        let mut file_name = path.as_os_str().to_os_string();
        file_name.push(".md");
        PathBuf::from(file_name)
    }
}

impl App for IdeaPad {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.format_label.is_empty() {
            *self = Self::new();
        }

        if ui.dialog_dismissed("unsaved-document") {
            self.pending_document_action = None;
        }
        if ui.dialog_dismissed("unsaved-close") {
            self.close_confirming = false;
        }

        if self.close_confirming && self.is_dirty() && !ui.is_dialog_open("unsaved-close") {
            ui.open_dialog("unsaved-close");
        }

        if ui.shortcut_pressed(Shortcut::command('f'))
            || ui.shortcut_pressed(Shortcut::command('h'))
        {
            ui.open_dialog("find");
        }

        match ui.file_dialog_outcome("open") {
            Some(FileDialogOutcome::Chosen([path])) => self.open_document(path),
            Some(FileDialogOutcome::Cancelled) => self.status = "Open cancelled".into(),
            Some(FileDialogOutcome::Unavailable) => self.status = "Open dialog unavailable".into(),
            _ => {}
        }

        match ui.file_dialog_outcome("save-as") {
            Some(FileDialogOutcome::Chosen([path])) => {
                let path = ensure_markdown_extension(path);
                match std::fs::write(&path, &self.draft) {
                    Ok(_) => {
                        self.baseline_draft = self.draft.clone();
                        self.current_path = Some(path.clone());
                        self.add_recent(&path);
                        self.status = format!("Saved {}", path.display());
                        if self.pending_close {
                            self.pending_close = false;
                            self.close_confirming = false;
                            ui.close_window();
                        }
                    }
                    Err(error) => self.status = format!("Save failed: {error}"),
                }
            }
            Some(FileDialogOutcome::Cancelled) => self.status = "Save cancelled".into(),
            Some(FileDialogOutcome::Unavailable) => self.status = "Save dialog unavailable".into(),
            _ => {}
        }

        let export_path = match ui.file_dialog_outcome("export-pdf") {
            Some(FileDialogOutcome::Chosen([path])) => Some(path.clone()),
            Some(FileDialogOutcome::Cancelled) => {
                self.status = "PDF export cancelled".into();
                None
            }
            Some(FileDialogOutcome::Unavailable) => {
                self.status = "PDF export dialog unavailable".into();
                None
            }
            _ => None,
        };
        if let Some(path) = export_path {
            let export_path = if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
            {
                path
            } else {
                let mut file_name = path.as_os_str().to_os_string();
                file_name.push(".pdf");
                PathBuf::from(file_name)
            };
            match write_text_pdf(&export_path, &self.draft) {
                Ok(_) => self.status = format!("Exported PDF {}", export_path.display()),
                Err(error) => self.status = format!("PDF export failed: {error}"),
            }
        }

        ui.column().w(Sizing::FILL).h(Sizing::FILL).children(|ui| {
            self.show_header(ui);
            self.show_toolbar(ui);
            self.show_markdown_bar(ui);

            // Dedicated gap and padding between the bars above and the editor/preview below
            ui.column()
                .w(Sizing::FILL)
                .h(Sizing::FILL)
                .mt(8.0)
                .p(10.0)
                .scale(self.zoom)
                .children(|ui| {
                    if self.preview_mode {
                        self.show_preview(ui);
                    } else {
                        let before = self.draft.clone();
                        let editor = ui
                            .column()
                            .w(Sizing::FILL)
                            .h(Sizing::FILL)
                            .bordered()
                            .rounded_md()
                            .p(2.0)
                            .children_with_response(|ui| {
                                ui.textarea(&mut self.draft)
                                    .w(Sizing::FILL)
                                    .h(Sizing::FILL)
                                    .mono()
                                    .no_wrap()
                                    .response()
                            })
                            .1;
                        self.editor_response = Some(editor);
                        if ui.key_pressed(Key::Tab)
                            && let Some(selection) = ui.text_selection(&editor)
                        {
                            let range = selection.range();
                            ui.replace_text(&editor, range, "    ");
                        }
                        if self.draft != before && self.undo_stack.last() != Some(&before) {
                            self.undo_stack.push(before);
                            self.redo_stack.clear();
                        }
                    }
                });

            let words = self.draft.split_whitespace().count();
            ui.add(StatusBar::new(
                &self.status,
                &self.format_label,
                words,
                &mut self.zoom,
            ));

            ui.dialog("about").title("About IdeaPad").children(|ui| {
                ui.heading("IdeaPad");
                ui.text("Markdown editor");
                ui.text(format_args!("Version {APP_VERSION}"))
                    .text_sm()
                    .muted();
                ui.text(format_args!("Build {BUILD_NUMBER} {BUILD_TYPE}"))
                    .text_sm()
                    .muted();
                if ui.button("Close").clicked() {
                    ui.close_dialog("about");
                }
            });

            ui.dialog("find").title("Find and Replace").children(|ui| {
                ui.text_input(&mut self.find_text).placeholder("Find");
                ui.text_input(&mut self.replace_text).placeholder("Replace");

                ui.row().gap(8.0).children(|ui| {
                    if ui.button("Find Next").clicked()
                        && let Some(editor) = self.editor_response
                    {
                        find_next_match(
                            &mut self.draft,
                            &self.find_text,
                            &editor,
                            ui,
                            &mut self.find_status,
                        );
                    }
                    if ui.button("Find Previous").clicked()
                        && let Some(editor) = self.editor_response
                    {
                        find_previous_match(
                            &mut self.draft,
                            &self.find_text,
                            &editor,
                            ui,
                            &mut self.find_status,
                        );
                    }
                    if ui.button("Replace").clicked()
                        && let Some(editor) = self.editor_response
                    {
                        if let Some(selection) = ui.text_selection(&editor) {
                            let range = selection.range();
                            if range.start != range.end
                                && self
                                    .draft
                                    .get(range.clone())
                                    .is_some_and(|text| text == self.find_text)
                            {
                                self.push_undo_snapshot();
                                ui.replace_text(&editor, range, &self.replace_text);
                                self.find_status = "Replaced match".into();
                            } else {
                                find_next_match(
                                    &mut self.draft,
                                    &self.find_text,
                                    &editor,
                                    ui,
                                    &mut self.find_status,
                                );
                            }
                        }
                    }
                    if ui.button("Replace All").clicked() {
                        replace_all(self, ui);
                    }
                });
                ui.text(&self.find_status).text_sm().muted();
            });

            ui.dialog("recent")
                .title("Recent documents")
                .children(|ui| {
                    if self.recent_paths.is_empty() {
                        ui.text("No recent documents").muted();
                    } else {
                        let recent_paths = self.recent_paths.clone();
                        for path in recent_paths {
                            if ui.button(path.display().to_string()).clicked() {
                                if self.is_dirty() {
                                    self.pending_document_action =
                                        Some(PendingDocumentAction::OpenRecent(path));
                                    ui.open_dialog("unsaved-document");
                                } else {
                                    self.open_document(&path);
                                }
                                ui.close_dialog("recent");
                            }
                        }
                    }
                });

            ui.dialog("shortcuts")
                .title("Keyboard Shortcuts")
                .children(|ui| {
                    ui.column().w(460.0).p(18.0).gap(10.0).children(|ui| {
                        ui.heading("Keyboard shortcuts");
                        shortcut_row(ui, "New", "Ctrl+N");
                        shortcut_row(ui, "Open", "Ctrl+O");
                        shortcut_row(ui, "Save", "Ctrl+S");
                        shortcut_row(ui, "Save As", "Ctrl+Shift+S");
                        shortcut_row(ui, "Export PDF", "Ctrl+E");
                        shortcut_row(ui, "Find / Replace", "Ctrl+F or Ctrl+H");
                        shortcut_row(ui, "Preview", "Ctrl+P");
                        shortcut_row(ui, "Undo", "Ctrl+Z");
                        shortcut_row(ui, "Redo", "Ctrl+Y or Ctrl+Shift+Z");
                        shortcut_row(ui, "Help", "F1");
                        shortcut_row(ui, "Indent", "Tab");
                        ui.row().justify_end().children(|ui| {
                            if ui.button("Close").clicked() {
                                ui.close_dialog("shortcuts");
                            }
                        });
                    });
                });

            ui.dialog("unsaved-document")
                .title("Unsaved changes")
                .children(|ui| {
                    ui.column().w(420.0).p(18.0).gap(14.0).children(|ui| {
                        ui.heading("Unsaved changes");
                        ui.text("This document has changes that have not been saved.")
                            .text_sm()
                            .muted();
                        ui.row().gap(10.0).justify_end().children(|ui| {
                            if ui.button("Cancel").clicked() {
                                self.pending_document_action = None;
                                ui.close_dialog("unsaved-document");
                            }
                            if ui.button("Discard changes").danger().clicked() {
                                match self.pending_document_action.clone() {
                                    Some(PendingDocumentAction::New) => self.new_document(),
                                    Some(PendingDocumentAction::Open) => ui.show_file_dialog(
                                        "open",
                                        FileDialog::open_file()
                                            .filter("Markdown", &["md", "markdown", "txt"]),
                                    ),
                                    Some(PendingDocumentAction::OpenRecent(path)) => {
                                        self.open_document(&path);
                                    }
                                    None => {}
                                }
                                self.pending_document_action = None;
                                ui.close_dialog("unsaved-document");
                            }
                        });
                    });
                });

            ui.dialog("unsaved-close")
                .title("Unsaved changes")
                .children(|ui| {
                    ui.column().w(420.0).p(18.0).gap(14.0).children(|ui| {
                        ui.heading("Unsaved changes");
                        ui.text("Close IdeaPad and discard your unsaved changes?")
                            .text_sm()
                            .muted();
                        ui.row().gap(10.0).justify_end().children(|ui| {
                            if ui.button("Cancel").clicked() {
                                self.close_confirming = false;
                                self.pending_close = false;
                                ui.close_dialog("unsaved-close");
                            }
                            if ui.button("Save").clicked() {
                                if let Some(path) = self.current_path.clone() {
                                    match std::fs::write(&path, &self.draft) {
                                        Ok(_) => {
                                            self.baseline_draft = self.draft.clone();
                                            self.add_recent(&path);
                                            self.pending_close = false;
                                            self.close_confirming = false;
                                            ui.close_dialog("unsaved-close");
                                            ui.close_window();
                                        }
                                        Err(error) => self.status = format!("Save failed: {error}"),
                                    }
                                } else {
                                    ui.show_file_dialog(
                                        "save-as",
                                        FileDialog::save_file()
                                            .file_name("IdeaPad.md")
                                            .filter("Markdown", &["md"]),
                                    );
                                }
                            }
                            if ui.button("Discard and Close").danger().clicked() {
                                self.close_confirming = false;
                                self.pending_close = false;
                                ui.close_dialog("unsaved-close");
                                ui.close_window();
                            }
                        });
                    });
                });
        });
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        if self.is_dirty() {
            self.close_confirming = true;
            self.pending_close = true;
            false
        } else {
            true
        }
    }
}

fn find_next_match(
    draft: &str,
    find: &str,
    editor: &Response,
    ui: &mut Ui<'_>,
    status: &mut String,
) {
    if find.is_empty() {
        *status = "Enter text to find".into();
        return;
    }
    let selection = ui.text_selection(editor).map(|selection| selection.range());
    let from = selection
        .as_ref()
        .map(|range| range.end)
        .unwrap_or(0)
        .min(draft.len());
    let found = draft
        .get(from..)
        .and_then(|tail| tail.find(find).map(|at| from + at));
    let found = found.or_else(|| draft.find(find));
    if let Some(start) = found {
        ui.select_text(editor, start..start + find.len());
        let index = draft[..start].matches(find).count() + 1;
        let total = draft.matches(find).count();
        *status = format!("Match {index} of {total}");
    } else {
        *status = "No matches found".into();
    }
}

fn find_previous_match(
    draft: &str,
    find: &str,
    editor: &Response,
    ui: &mut Ui<'_>,
    status: &mut String,
) {
    if find.is_empty() {
        *status = "Enter text to find".into();
        return;
    }
    let selection = ui.text_selection(editor).map(|selection| selection.range());
    let caret = selection
        .as_ref()
        .map(|range| range.start)
        .unwrap_or(draft.len())
        .min(draft.len());
    let found = draft.get(..caret).and_then(|head| head.rfind(find));
    let found = found.or_else(|| draft.rfind(find));
    if let Some(start) = found {
        ui.select_text(editor, start..start + find.len());
        let index = draft[..start].matches(find).count() + 1;
        let total = draft.matches(find).count();
        *status = format!("Match {index} of {total}");
    } else {
        *status = "No matches found".into();
    }
}

fn replace_all(app: &mut IdeaPad, _ui: &mut Ui<'_>) {
    if app.find_text.is_empty() {
        app.find_status = "Enter text to find".into();
        return;
    }
    if app.draft.contains(&app.find_text) {
        app.push_undo_snapshot();
        let count = app.draft.matches(&app.find_text).count();
        app.draft = app.draft.replace(&app.find_text, &app.replace_text);
        app.find_status = format!("{count} replacement(s)");
    } else {
        app.find_status = "No matches found".into();
    }
}

fn shortcut_row(ui: &mut Ui<'_>, action: &str, shortcut: &str) {
    ui.row().w(Sizing::FILL).justify_between().children(|ui| {
        ui.text(action).text_sm();
        ui.text(shortcut).text_sm().muted();
    });
}

fn write_text_pdf(path: &Path, markdown: &str) -> std::io::Result<()> {
    let mut markdown_html = String::new();
    html::push_html(&mut markdown_html, Parser::new(markdown));
    let document_html = format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
        body {{ font-family: sans-serif; font-size: 11pt; line-height: 1.45; color: #222; margin: 18mm; }}
        h1 {{ font-size: 24pt; margin: 18pt 0 8pt; }} h2 {{ font-size: 20pt; margin: 16pt 0 7pt; }}
        h3 {{ font-size: 17pt; margin: 14pt 0 6pt; }} h4,h5,h6 {{ font-size: 13pt; margin: 12pt 0 5pt; }}
        p {{ margin: 0 0 8pt; }} blockquote {{ margin: 8pt 0 8pt 16pt; padding-left: 10pt; border-left: 3pt solid #bbb; color: #555; }}
        ul,ol {{ margin: 6pt 0 8pt 18pt; }} pre {{ background: #f4f4f4; padding: 8pt; font-family: monospace; white-space: pre-wrap; }}
        code {{ font-family: monospace; background: #f4f4f4; }}
        table {{ border-collapse: collapse; }} th,td {{ border: 1pt solid #999; padding: 4pt; }}
        </style></head><body>{markdown_html}</body></html>"#
    );

    let options = GeneratePdfOptions {
        page_width: Some(210.0),
        page_height: Some(297.0),
        margin_top: Some(18.0),
        margin_right: Some(18.0),
        margin_bottom: Some(18.0),
        margin_left: Some(18.0),
        ..Default::default()
    };
    let mut warnings = Vec::new();
    let document = PdfDocument::from_html(
        &document_html,
        &std::collections::BTreeMap::new(),
        &std::collections::BTreeMap::new(),
        &options,
        &mut warnings,
    )
    .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error.to_string()))?;
    let pdf = document.save(&PdfSaveOptions::default(), &mut warnings);
    std::fs::write(path, pdf)
}

fn main() -> Result<(), cpui::Error> {
    let icon = Bitmap::from_png(include_bytes!("../icon-256.png"))
        .expect("embedded icon-256.png is valid");
    cpui::run(
        Options::new(format!(
            "IdeaPad v{APP_VERSION} — Build {BUILD_NUMBER} {BUILD_TYPE}"
        ))
        .decorations(false)
        .icon(icon),
        IdeaPad::new(),
    )
}
