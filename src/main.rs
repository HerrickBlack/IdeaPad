use cpui::{
    App,
    IconName::{self, Heading1},
    Options, Response, Sizing, Ui, Widget,
    accesskit::Role::Heading,
};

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
                ui.slider(self.zoom, 0.5..=2.0);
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
            .h(34.0)
            .px(14.0)
            .bg_surface()
            .children(|ui| {
                ui.text("IdeaPad Build 1004 Indev").text_sm();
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
                if ui.button("Save").icon(IconName::Save).clicked() {
                    self.status = "Saved Markdown idea".into();
                }
                if ui.button("Save As").icon(IconName::Save).clicked() {
                    self.status = "Save As (.md) triggered".into();
                }
                if ui.button("Open").icon(IconName::FolderOpen).clicked() {
                    self.status = "Open Markdown file triggered".into();
                }
                if ui
                    .button("Export As PDF")
                    .icon(IconName::FileText)
                    .tooltip("Export As PDF")
                    .clicked()
                {
                    self.status = "Export As PDF triggered".into();
                }

                ui.spacer();

                if ui.switch(&mut self.preview_mode, "Preview").changed() {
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
                        .tooltip("Undo")
                        .clicked()
                    {
                        self.undo();
                    }
                    if ui
                        .button("Redo")
                        .icon(IconName::Redo)
                        .icon_only()
                        .tooltip("Redo")
                        .clicked()
                    {
                        self.redo();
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
                    .tooltip("Heading1")
                    .clicked()
                {
                    self.insert_markdown("# ", "heading");
                }
                if ui
                    .button("Bold")
                    .icon(IconName::Bold)
                    .icon_only()
                    .tooltip("Bold")
                    .clicked()
                {
                    self.insert_markdown("****", "bold markers");
                }
                if ui
                    .button("List")
                    .icon(IconName::List)
                    .icon_only()
                    .tooltip("List")
                    .clicked()
                {
                    self.insert_markdown("- ", "list item");
                }
                if ui
                    .button("Quote")
                    .icon(IconName::Quote)
                    .icon_only()
                    .tooltip("Quote")
                    .clicked()
                {
                    self.insert_markdown("> ", "quote");
                }
                if ui
                    .button("Code")
                    .icon(IconName::Code)
                    .icon_only()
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

        ui.column().w(Sizing::FILL).h(Sizing::FILL).children(|ui| {
            self.show_header(ui);
            self.show_toolbar(ui);
            self.show_markdown_bar(ui);

            // Dedicated gap and padding between the bars above and the editor/preview below
            ui.column()
                .w(Sizing::FILL)
                .h(Sizing::FILL)
                .mt(8.0)
                .p(12.0)
                .children(|ui| {
                    if self.preview_mode {
                        self.show_preview(ui);
                    } else {
                        let before = self.draft.clone();
                        let _ = ui.textarea(&mut self.draft).w(Sizing::FILL).h(Sizing::FILL);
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
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), IdeaPad::new())
}
