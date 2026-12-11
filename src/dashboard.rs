use crate::{
    AppMsg, DownloadItem, DownloadStatus, YtDlpApp,
    helpers::{impersonate_target_for, load_config, needs_cookies, needs_impersonate, save_config},
    main_functions::run_yt_dlp_streaming,
};
use eframe::egui;
use rfd::FileDialog;
use std::path::Path;
use std::sync::mpsc::{self};
use std::thread;

impl Default for YtDlpApp {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            config: load_config(),
            url_input: String::new(),
            items: Vec::new(),
            next_id: 1,
            tx,
            rx,
        }
    }
}

impl YtDlpApp {
    fn add_links(&mut self, raw: &str) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let already_queued = self.items.iter().any(|item| item.url == trimmed);
            if !already_queued {
                self.items.push(DownloadItem {
                    id: self.next_id,
                    url: trimmed.to_string(),
                    status: DownloadStatus::Queued,
                });
                self.next_id += 1;
            }
        }
    }

    fn start_downloads(&mut self, ctx: &egui::Context) {
        // Flush finished downloads from the previous run
        self.items
            .retain(|item| item.status != DownloadStatus::Finished);
        for item in &mut self.items {
            if !matches!(
                item.status,
                DownloadStatus::Queued | DownloadStatus::Failed(_)
            ) {
                continue;
            }

            item.status = DownloadStatus::Downloading(0.0);

            let id = item.id;
            let url = item.url.clone();
            let folder = self.config.output_dir.clone();
            let browser = self.config.browser.clone();
            let tx = self.tx.clone();
            let ctx_clone = ctx.clone();

            thread::spawn(move || {
                let mut result =
                    run_yt_dlp_streaming(id, &url, &folder, &browser, false, &[], &tx, &ctx_clone);

                // Attempt 2a (Cloudflare): Retry with browser impersonation
                let mut used_impersonate = false;

                let target = impersonate_target_for(&browser);
                let impersonate_args = [
                    "--extractor-args",
                    "generic:impersonate",
                    "--impersonate",
                    target,
                ];

                if let Err(ref err) = result {
                    if needs_impersonate(err) {
                        used_impersonate = true;
                        let _ = tx.send(AppMsg::CloudFlareSpoof(id));
                        ctx_clone.request_repaint();
                        // No inner quotes needed—Command passes each slice element as a raw argument
                        result = run_yt_dlp_streaming(
                            id,
                            &url,
                            &folder,
                            &browser,
                            false,
                            &impersonate_args,
                            &tx,
                            &ctx_clone,
                        );
                    }
                }

                // Attempt 2: Retry with browser/file cookies (keeping impersonate if Cloudflare triggered)
                if let Err(ref err) = result {
                    if needs_cookies(err) {
                        // fix for " if needs_cookies(err) || is_twitter_url(&url)  "
                        let _ = tx.send(AppMsg::RetryingCookies(id));
                        ctx_clone.request_repaint();

                        let retry_args: &[&str] = if used_impersonate {
                            &impersonate_args
                        } else {
                            &[]
                        };

                        result = run_yt_dlp_streaming(
                            id, &url, &folder, &browser, true, retry_args, &tx, &ctx_clone,
                        );
                    }
                }

                match result {
                    Ok(()) => {
                        let _ = tx.send(AppMsg::Finished(id));
                    }
                    Err(err) => {
                        let _ = tx.send(AppMsg::Failed(id, err));
                    }
                }
                ctx_clone.request_repaint();
            });
        }
    }
}

impl eframe::App for YtDlpApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Drain background progress/status messages
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                AppMsg::Progress(id, pct) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        item.status = match item.status {
                            DownloadStatus::RetryingCookies(_) => {
                                DownloadStatus::RetryingCookies(pct)
                            }
                            DownloadStatus::CloudFlareSpoof(_) => {
                                DownloadStatus::CloudFlareSpoof(pct)
                            }
                            _ => DownloadStatus::Downloading(pct),
                        };
                    }
                }
                AppMsg::RetryingCookies(id) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        item.status = DownloadStatus::RetryingCookies(0.0);
                    }
                }
                AppMsg::CloudFlareSpoof(id) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        item.status = DownloadStatus::CloudFlareSpoof(0.0);
                    }
                }
                AppMsg::Finished(id) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        item.status = DownloadStatus::Finished;
                    }
                }
                AppMsg::Failed(id, err) => {
                    if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                        item.status = DownloadStatus::Failed(err);
                    }
                }
            }
        }

        // 2. TOP BAR: [Clipboard Paste] [Manual Link Input + Submit] ... [Start Downloads]
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Top Left: Paste from clipboard
                if ui.button("📋 Paste Clipboard").clicked() {
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        if let Ok(text) = clipboard.get_text() {
                            self.add_links(&text);
                        }
                    }
                }

                ui.separator();

                // Top Middle: Manual input + Submit button
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.url_input)
                        .hint_text("Paste video URL here...")
                        .desired_width(300.0),
                );
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("➕ Submit").clicked() || enter_pressed {
                    let input = self.url_input.clone();
                    self.add_links(&input);
                    self.url_input.clear();
                }

                // Top Right: Start all downloads
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_pending = self.items.iter().any(|i| {
                        matches!(i.status, DownloadStatus::Queued | DownloadStatus::Failed(_))
                    });

                    if ui
                        .add_enabled(has_pending, egui::Button::new("⬇ Start Downloads"))
                        .clicked()
                    {
                        self.start_downloads(ctx);
                    }
                    if ui
                        .add_enabled(!self.items.is_empty(), egui::Button::new("🗑 Clear"))
                        .clicked()
                    {
                        self.items.clear();
                        self.items.shrink_to_fit();
                    }
                });
            });
            ui.add_space(6.0);
        });

        // 3. BOTTOM BAR: [Select Output Path] [Current Path] ... [Choose Browser]
        egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Bottom Left: Choose output folder
                if ui.button("📁 Output Folder").clicked() {
                    if let Some(folder) = FileDialog::new()
                        .set_directory(&self.config.output_dir)
                        .pick_folder()
                    {
                        self.config.output_dir = folder;
                        save_config(&self.config);
                    }
                }

                ui.separator();

                // Bottom Middle: Current path display
                ui.label(format!("Path: {}", self.config.output_dir.display()));

                // Bottom Right: Browser / cookies.txt selector
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let browser_label = if Path::new(&self.config.browser).is_file() {
                        "cookies.txt".to_string()
                    } else {
                        self.config.browser.clone()
                    };

                    ui.menu_button(format!("🍪 Browser: {}", browser_label), |ui| {
                        let browsers = [
                            "chrome", "firefox", "brave", "chromium", "edge", "opera", "safari",
                            "vivaldi", "whale",
                        ];
                        for b in browsers {
                            if ui.button(b).clicked() {
                                self.config.browser = b.to_string();
                                save_config(&self.config);
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button("📄 Select cookies.txt...").clicked() {
                            if let Some(path) = FileDialog::new()
                                .add_filter("Cookies File", &["txt"])
                                .pick_file()
                            {
                                self.config.browser = path.to_string_lossy().to_string();
                                save_config(&self.config);
                            }
                            ui.close_menu();
                        }
                    });
                });
            });
            ui.add_space(6.0);
        });

        // 4. MIDDLE AREA: Links, live progress bars, and completion status
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.items.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label("No links queued yet. Paste from clipboard or enter a URL above.");
                });
                return;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                for item in &self.items {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&item.url).strong());
                        });

                        ui.add_space(4.0);

                        match &item.status {
                            DownloadStatus::Queued => {
                                ui.label("⏳ Queued");
                            }
                            DownloadStatus::Downloading(pct) => {
                                ui.add(
                                    egui::ProgressBar::new(*pct).show_percentage().animate(true),
                                );
                            }
                            DownloadStatus::RetryingCookies(pct) => {
                                ui.add(
                                    egui::ProgressBar::new(*pct)
                                        .text(format!(
                                            "🍪 Retrying with cookies ({:.0}%)",
                                            pct * 100.0
                                        ))
                                        .animate(true),
                                );
                            }
                            DownloadStatus::CloudFlareSpoof(pct) => {
                                ui.add(
                                    egui::ProgressBar::new(*pct)
                                        .text(format!(
                                            "☁ Bypassing Cloudflare ({:.0}%)",
                                            pct * 100.0
                                        ))
                                        .animate(true),
                                );
                            }
                            DownloadStatus::Finished => {
                                ui.colored_label(
                                    egui::Color32::from_rgb(40, 200, 90),
                                    "✅ Finished",
                                );
                            }
                            DownloadStatus::Failed(err) => {
                                ui.colored_label(egui::Color32::from_rgb(220, 60, 60), "❌ Failed");
                                ui.push_id(item.id, |ui| {
                                    ui.collapsing("Show error details", |ui| {
                                        ui.monospace(err);
                                    });
                                });
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        });
    }
}
