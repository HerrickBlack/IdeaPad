

use cpui::{App, IconName, Options, Response, Sizing, Ui, Widget};

struct StatusBar<'a> {
    status: &'a str,
    format_label: &'a str,
    zoom: &'a mut f32,
}

impl<'a> StatusBar<'a> {
    fn new(status: &'a str, format_label: &'a str, zoom: &'a mut f32) -> Self {
        Self {
            status,
            format_label,
            zoom,
        }
    }
}

impl Widget for StatusBar<'_> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.row()
            .w(Sizing::FILL)
            .h(30.0)
            .px(12.0)
            .gap(12.0)
            .children(|ui| {
                // Left: status text
                ui.text(self.status).text_sm().muted();

                ui.spacer();

                // Center: document format indicator
                ui.text(self.format_label).text_sm().muted();

                ui.spacer();

                // Right: zoom percentage + slider
                let zoom_pct = (*self.zoom * 100.0).round() as i32;
                ui.text(format_args!("{zoom_pct}%")).text_sm().muted();
                // Replace `.slider(...)` if your Ui uses a different slider method name
                ui.slider(self.zoom, 0.5..=2.0);
            });

        ui.canvas(0, 0).paint(|_| {})
    }
}

#[derive(Default)]
struct IdeaPad {
    draft: String,
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    status: String,
    format_label: String,
    zoom: f32,
}

impl IdeaPad {
    fn new() -> Self {
        Self {
            draft: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            status: "Ready to Write".into(),
            format_label: "Markdown (md)".into(),
            zoom: 1.0,
        }
    }

    fn record_undo(&mut self) {
        if self.undo_stack.last() != Some(&self.draft) {
            self.undo_stack.push(self.draft.clone());
            self.redo_stack.clear();
        }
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
        ui.row().w(Sizing::FILL).h(32.0).px(12.0).children(|ui| {
            ui.text("Build 1001. In-Dev").text_sm();
        });
    }

    fn show_toolbar(&mut self, ui: &mut Ui<'_>) {
        ui.row()
            .w(Sizing::FILL)
            .h(36.0)
            .px(12.0)
            .gap(16.0)
            .children(|ui| {
                // Left-side file & export actions
                if ui.button("Save").icon(IconName::Save).clicked() {
                    self.status = "Saved idea".into();
                }
                if ui.button("Save As").icon(IconName::Save).clicked() {
                    self.status = "Save As triggered".into();
                }
                if ui.button("Open").icon(IconName::FolderOpen).clicked() {
                    self.status = "Open triggered".into();
                }
                if ui.button("Export As PDF").icon(IconName::FileText).clicked() {
                    self.status = "Export As PDF triggered".into();
                }

                ui.spacer();

                // Right-side Undo / Redo group
                ui.row().gap(4.0).children(|ui| {
                    if ui.button("Undo").icon(IconName::Undo).icon_only().tooltip("Undo").clicked() {
                        self.undo();
                    }
                    if ui.button("Redo").icon(IconName::Redo).icon_only().tooltip("Redo").clicked() {
                        self.redo();
                    }
                });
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

            // Center writing area stretches across width and remaining height
            ui.column()
                .w(Sizing::FILL)
                .h(Sizing::FILL)
                .p(8.0)
                .children(|ui| {
                    let before = self.draft.clone();
                    let _ = ui.textarea(&mut self.draft).w(Sizing::FILL).h(Sizing::FILL);
                    if self.draft != before && self.undo_stack.last() != Some(&before) {
                        self.undo_stack.push(before);
                        self.redo_stack.clear();
                    }
                });

            ui.add(StatusBar::new(
                &self.status,
                &self.format_label,
                &mut self.zoom,
            ));
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::new("IdeaPad"), IdeaPad::new())
}
