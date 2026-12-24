#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use cpui::{
    App, Bitmap, FileDialog, IconName, Key, Options, Response, Shortcut, Sizing, Ui, Widget,
};
use printpdf::*;
use pulldown_cmark::{Parser, html};
use std::path::{Path, PathBuf};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_NUMBER: &str = "1009";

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
}

impl IdeaPad {
    fn new() -> Self {
        Self {
            draft: String::from("# My Idea\n\n- Key thought\n- Next step\n\n> Quick note"),
            preview_mode: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            status: "Ready to Write".into(),
            format_label: "Markdown (md)".into(),
            zoom: 1.0,
            current_path: None,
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
                ui.spacer();
                ui.text(format_args!("v{APP_VERSION} · Build {BUILD_NUMBER} Indev"))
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
            .h(40.0)
            .px(14.0)
            .gap(10.0)
            .bg_surface()
            .children(|ui| {
                if ui
                    .button("Save")
                    .icon(IconName::Save)
                    .small()
                    .tooltip("Save (Ctrl+S)")
                    .clicked()
                    || ui.shortcut_pressed(Shortcut::command('s'))
                {
                    if let Some(path) = self.current_path.clone() {
                        match std::fs::write(&path, &self.draft) {
                            Ok(_) => self.status = format!("Saved {}", path.display()),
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
                    .tooltip("Open (Ctrl+O)")
                    .clicked()
                    || ui.shortcut_pressed(Shortcut::command('o'))
                {
                    ui.show_file_dialog(
                        "open",
                        FileDialog::open_file().filter("Markdown", &["md", "markdown", "txt"]),
                    );
                }
                if ui
                    .button("Export As PDF")
                    .icon(IconName::FileText)
                    .small()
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

                ui.spacer();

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

                ui.row().gap(6.0).children(|ui| {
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
        ui.column()
            .w(Sizing::FILL)
            .h(Sizing::FILL)
            .p(12.0)
            .bg_surface()
            .gap(6.0)
            .children(|ui| {
                let mut in_code_block = false;

                for line in self.draft.lines() {
                    let trimmed_start = line.trim_start();
                    if trimmed_start.starts_with("```") {
                        in_code_block = !in_code_block;
                        continue;
                    }

                    if in_code_block {
                        ui.text(line).text_sm().muted();
                    } else if let Some(h3) = trimmed_start.strip_prefix("### ") {
                        ui.text(h3);
                    } else if let Some(h2) = trimmed_start.strip_prefix("## ") {
                        ui.text(h2);
                    } else if let Some(h1) = trimmed_start.strip_prefix("# ") {
                        ui.text(h1);
                    } else if let Some(item) = trimmed_start
                        .strip_prefix("- ")
                        .or_else(|| trimmed_start.strip_prefix("* "))
                    {
                        ui.text(format_args!("• {item}")).text_sm();
                    } else if let Some(quote) = trimmed_start.strip_prefix("> ") {
                        ui.text(format_args!("| {quote}")).text_sm().muted();
                    } else if line.trim().is_empty() {
                        ui.text("").text_sm();
                    } else {
                        ui.text(line).text_sm();
                    }
                }
            });
    }
}

impl App for IdeaPad {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.format_label.is_empty() {
            *self = Self::new();
        }

        let open_path = ui
            .file_dialog_result("open")
            .and_then(|paths| paths.first())
            .cloned();
        if let Some(path) = open_path {
            match std::fs::read_to_string(&path) {
                Ok(draft) => {
                    self.draft = draft;
                    self.undo_stack.clear();
                    self.redo_stack.clear();
                    self.current_path = Some(path.clone());
                    self.status = format!("Opened {}", path.display());
                }
                Err(error) => self.status = format!("Open failed: {error}"),
            }
        }

        let save_as_path = ui
            .file_dialog_result("save-as")
            .and_then(|paths| paths.first())
            .cloned();
        if let Some(path) = save_as_path {
            match std::fs::write(&path, &self.draft) {
                Ok(_) => {
                    self.current_path = Some(path.clone());
                    self.status = format!("Saved {}", path.display());
                }
                Err(error) => self.status = format!("Save failed: {error}"),
            }
        }

        let export_path = ui
            .file_dialog_result("export-pdf")
            .and_then(|paths| paths.first())
            .cloned();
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
                ui.text(format_args!("Build {BUILD_NUMBER} Indev"))
                    .text_sm()
                    .muted();
                if ui.button("Close").clicked() {
                    ui.close_dialog("about");
                }
            });
        });
    }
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
    let icon = Bitmap::from_png(include_bytes!("../icon.png")).expect("embedded icon.png is valid");
    cpui::run(
        Options::new(format!(
            "IdeaPad v{APP_VERSION} — Build {BUILD_NUMBER} Indev"
        ))
        .decorations(false)
        .icon(icon),
        IdeaPad::new(),
    )
}
