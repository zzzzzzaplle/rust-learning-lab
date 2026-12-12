use anyhow::{ensure, Result};
use chrono::Local;
use eframe::egui;
use paperdesk::{import_folder, pdf_path, Catalog, Filter, Library, Note, Paper, Progress, STATES};
use rfd::FileDialog;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Duration,
};

enum Event {
    Step(usize, usize),
    Finished(Result<Progress>),
}

struct Desk {
    path: PathBuf,
    db: Library,
    catalog: Catalog,
    filter: Filter,
    draft: Option<Paper>,
    tags: String,
    message: String,
    errors: Vec<String>,
    receiver: Option<Receiver<Event>>,
    progress: (usize, usize),
}

fn main() -> Result<()> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| ".lab/library.sqlite".into());
    if let Some(parent) = path.parent().filter(|x| !x.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let db = Library::open(&path)?;
    let catalog = Catalog::new(db.all()?);
    let desk = Desk {
        path,
        db,
        catalog,
        filter: Filter::default(),
        draft: None,
        tags: String::new(),
        message: "添加一篇 PDF，或导入一个目录。编辑后记得保存。".into(),
        receiver: None,
        progress: (0, 0),
        errors: vec![],
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 730.0])
            .with_min_inner_size([850.0, 550.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Paperdesk · 我的文献库",
        options,
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            Ok(Box::new(desk))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

fn configure_fonts(ctx: &egui::Context) {
    let paths = [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "C:/Windows/Fonts/msyh.ttc",
    ];
    for path in paths {
        if let Ok(bytes) = fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("chinese".into(), egui::FontData::from_owned(bytes).into());
            for names in fonts.families.values_mut() {
                names.push("chinese".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
    eprintln!("未找到中文字体，请在 configure_fonts 中补充本机字体路径");
}

fn choose_pdf() -> Option<PathBuf> {
    FileDialog::new().add_filter("PDF", &["pdf"]).pick_file()
}

fn open_pdf(path: &Path) -> Result<()> {
    let path = pdf_path(path)?;
    #[cfg(target_os = "macos")]
    let mut command = Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = Command::new("explorer");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = Command::new("xdg-open");
    ensure!(command.arg(path).status()?.success(), "阅读器启动失败");
    Ok(())
}

impl Desk {
    fn reload(&mut self) -> Result<()> {
        self.catalog = Catalog::new(self.db.all()?);
        Ok(())
    }

    fn select(&mut self, id: i64) {
        self.draft = self.catalog.papers.iter().find(|p| p.id == id).cloned();
        self.tags = self
            .draft
            .as_ref()
            .map(|p| p.tags.join(" "))
            .unwrap_or_default();
    }

    fn dirty(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|d| self.tags != d.tags.join(" ") || !self.catalog.papers.contains(d))
    }

    fn start_import(&mut self, dir: PathBuf) {
        let db_path = self.path.clone();
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.errors.clear();
        self.message = "扫描目录中…".into();
        self.progress = (0, 0);
        thread::spawn(move || {
            let result = Library::open(&db_path).and_then(|db| {
                import_folder(&db, &dir, |done, total| {
                    let _ = tx.send(Event::Step(done, total));
                })
            });
            let _ = tx.send(Event::Finished(result));
        });
    }

    fn receive(&mut self, ctx: &egui::Context) -> Result<()> {
        while let Some(rx) = &self.receiver {
            match rx.try_recv() {
                Ok(Event::Step(done, total)) => self.progress = (done, total),
                Ok(Event::Finished(result)) => {
                    self.receiver = None;
                    self.reload()?;
                    let p = result?;
                    self.message = format!(
                        "新增 {} 篇 · 重复 {} 篇 · 警告 {} 条",
                        p.added,
                        p.duplicates,
                        p.warnings.len()
                    );
                    self.errors = p.warnings;
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    break;
                }
                Err(TryRecvError::Disconnected) => {
                    self.receiver = None;
                    self.reload()?;
                    anyhow::bail!("后台任务中断，已完成的导入仍保留");
                }
            }
        }
        Ok(())
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) -> Result<()> {
        if ui.button("添加 PDF").clicked() {
            if let Some(path) = choose_pdf() {
                let id = self.db.add_pdf(&path)?;
                self.reload()?;
                if let Some(id) = id {
                    self.filter = Filter::default();
                    self.select(id);
                    self.message = "已添加，可在右侧补充作者和标签".into();
                } else {
                    self.message = "同一路径已入库".into();
                }
            }
        }
        if ui.button("导入目录").clicked() {
            if let Some(dir) = FileDialog::new().pick_folder() {
                self.start_import(dir);
            }
        }
        if ui.button("导出 JSON").clicked() {
            if let Some(path) = FileDialog::new().set_file_name("library.json").save_file() {
                self.db.export(&path)?;
                self.message = "已导出题录、标签和笔记。PDF 需另外保管".into();
            }
        }
        if ui.button("恢复到空库").clicked() {
            if let Some(path) = FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                let n = self.db.restore(&path)?;
                self.reload()?;
                self.filter = Filter::default();
                self.message = format!("已恢复 {n} 篇");
            }
        }
        Ok(())
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.heading("检索");
        ui.add(
            egui::TextEdit::singleline(&mut self.filter.query).hint_text("标题、作者、标签或笔记"),
        );
        ui.checkbox(&mut self.filter.exact, "按空白分词，查单个完整词");
        ui.add(egui::TextEdit::singleline(&mut self.filter.tag).hint_text("一个完整标签"));
        ui.add(egui::TextEdit::singleline(&mut self.filter.since).hint_text("阅读起日 YYYY-MM-DD"));
        ui.add(egui::TextEdit::singleline(&mut self.filter.until).hint_text("阅读止日 YYYY-MM-DD"));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.filter.status, String::new(), "全部");
            for state in STATES {
                ui.selectable_value(&mut self.filter.status, state.to_owned(), state);
            }
        });
        if ui.button("清空筛选").clicked() {
            self.filter = Filter::default();
        }
        ui.separator();
        let dirty = self.dirty();
        let mut pick = None;
        match self.catalog.find(&self.filter) {
            Ok(papers) => {
                ui.label(format!(
                    "{} / {} 篇",
                    papers.len(),
                    self.catalog.papers.len()
                ));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for p in papers {
                        let active = self.draft.as_ref().is_some_and(|d| p.id == d.id);
                        let title = format!("{} · {}", p.status, p.title);
                        if ui.selectable_label(active, title).clicked() {
                            pick = Some(p.id);
                        }
                    }
                });
            }
            Err(e) => {
                ui.colored_label(egui::Color32::DARK_RED, e.to_string());
            }
        }
        if let Some(id) = pick {
            if dirty {
                self.message = "请先保存或撤销本篇修改".into();
            } else {
                self.select(id);
            }
        }
    }

    fn detail(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let dirty = self.dirty();
        let Some(p) = &mut self.draft else {
            ui.heading("从一篇论文开始");
            ui.label("在左侧选择文献。笔记保存在本地，不会改动原文。");
            return Ok(());
        };
        let id = p.id;
        let (save, cancel) = ui
            .horizontal(|ui| {
                ui.heading("文献详情");
                let save = ui.button("保存修改").clicked();
                let cancel = ui.button("撤销未保存修改").clicked();
                if dirty {
                    ui.label("有未保存的编辑");
                }
                (save, cancel)
            })
            .inner;
        if cancel {
            self.select(id);
            self.message = "已撤销".into();
            return Ok(());
        }
        if save {
            p.tags = self.tags.split_whitespace().map(str::to_owned).collect();
            self.db.save(p)?;
            self.reload()?;
            self.select(id);
            self.message = "已保存并更新索引".into();
            return Ok(());
        }
        ui.label(p.path.display().to_string());
        if !p.path.is_file() {
            ui.colored_label(egui::Color32::DARK_RED, "原文件已移动，请重新关联");
        }
        let (open, relink) = ui
            .horizontal(|ui| {
                (
                    ui.button("打开原文").clicked(),
                    ui.button("重新关联文件").clicked(),
                )
            })
            .inner;
        if open {
            open_pdf(&p.path)?;
        }
        if relink {
            ensure!(!dirty, "重新关联前请先保存或撤销修改");
            if let Some(path) = choose_pdf() {
                self.db.relink(id, &path)?;
                self.reload()?;
                self.select(id);
                self.message = "已重新关联，笔记保留".into();
            }
            return Ok(());
        }
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("metadata")
                .num_columns(2)
                .spacing([16.0, 9.0])
                .show(ui, |ui| {
                    for (label, value) in [
                        ("标题", &mut p.title),
                        ("作者", &mut p.author),
                        ("年份", &mut p.year),
                        ("标签（空格分隔）", &mut self.tags),
                        ("最近阅读 YYYY-MM-DD", &mut p.last_read),
                    ] {
                        ui.label(label);
                        ui.add(egui::TextEdit::singleline(value).desired_width(360.0));
                        ui.end_row();
                    }
                });
            ui.horizontal(|ui| {
                for state in STATES {
                    ui.selectable_value(&mut p.status, state.into(), state);
                }
                if ui.button("记为今天阅读").clicked() {
                    p.last_read = Local::now().date_naive().to_string();
                    if p.status == "未读" {
                        p.status = "在读".into();
                    }
                }
            });
            ui.separator();
            if ui.button("新增页码笔记").clicked() {
                p.notes.push(Note {
                    page: 1,
                    quote: String::new(),
                    comment: String::new(),
                });
            }
            let mut remove = None;
            for (i, n) in p.notes.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("第");
                        ui.add(egui::DragValue::new(&mut n.page).range(1..=u32::MAX));
                        ui.label("页");
                        if ui.button("移除此条").clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut n.quote)
                            .hint_text("原文摘录")
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut n.comment)
                            .hint_text("我的批注")
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    ui.separator();
                });
            }
            if let Some(i) = remove {
                p.notes.remove(i);
            }
        });
        Ok(())
    }
}

impl eframe::App for Desk {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }
}

impl Desk {
    fn render(&mut self, ctx: &egui::Context) {
        if let Err(e) = self.receive(ctx) {
            self.message = format!("{e:#}");
        }
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Paperdesk");
                ui.add_enabled_ui(self.receiver.is_none() && !self.dirty(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if let Err(e) = self.toolbar(ui) {
                            self.message = format!("{e:#}");
                        }
                    });
                });
            });
            if self.receiver.is_some() {
                let (n, total) = self.progress;
                ui.add(
                    egui::ProgressBar::new(n as f32 / total.max(1) as f32)
                        .text(format!("{n} / {total}")),
                );
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            ui.label(&self.message);
            if !self.errors.is_empty() {
                ui.collapsing("查看导入警告", |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(100.0)
                        .show(ui, |ui| {
                            for e in &self.errors {
                                ui.label(e);
                            }
                        });
                });
            }
        });
        egui::SidePanel::left("filter")
            .default_width(280.0)
            .show(ctx, |ui| self.sidebar(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Err(e) = self.detail(ui) {
                self.message = format!("{e:#}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_and_import_without_opening_a_window() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("test.db");
        fs::write(temp.path().join("测试.pdf"), b"%PDF-1.4\nfixture")?;
        let db = Library::open(&path)?;
        let mut app = Desk {
            path,
            db,
            catalog: Catalog::default(),
            filter: Filter::default(),
            draft: None,
            tags: String::new(),
            message: String::new(),
            errors: vec![],
            receiver: None,
            progress: (0, 0),
        };
        let ctx = egui::Context::default();
        configure_fonts(&ctx);
        let empty = ctx.run(Default::default(), |ctx| app.render(ctx));
        assert!(!empty.shapes.is_empty());
        app.start_import(temp.path().into());
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while app.receiver.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.receive(&ctx)?;
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(app.progress, (1, 1));
        app.select(app.catalog.papers[0].id);
        assert!(!app.dirty());
        app.tags = "并发".into();
        assert!(app.dirty());
        let detail = ctx.run(Default::default(), |ctx| app.render(ctx));
        assert!(!detail.shapes.is_empty());
        #[cfg(target_os = "macos")]
        assert!(ctx.fonts(|fonts| fonts.has_glyph(&egui::FontId::proportional(16.0), '读')));
        Ok(())
    }
}
