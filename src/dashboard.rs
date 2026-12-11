use crate::{
    AppMsg, DownloadItem, DownloadStatus, YtDlpApp,
    egui::Color32,
    helpers::{impersonate_target_for, load_config, needs_cookies, needs_impersonate, save_config},
    main_functions::run_yt_dlp_streaming,
};
use eframe::egui::{self, RichText};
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

            //collect the basic data that will be needed to hold the function.
            //should the first test be killed off?
            // Why would YT throttle the upload?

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
        //examples:
        // let back_button_raw = egui::RichText::new("⬅ Path Back")
        //     .color(self.theme.text_dashboard)
        //     .size(20.0);
        // let back_button = egui::Button::new(back_button_raw).fill(self.theme.path_btn);
        // 2. TOP BAR: [Clipboard Paste] [Manual Link Input + Submit] ... [Start Downloads]
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                //===================================================================================
                let clipboardraw = egui::RichText::new("📋 Paste Clipboard")
                    .color(Color32::WHITE)
                    .size(13.0);
                let clipboard =
                    egui::Button::new(clipboardraw).fill(Color32::from_hex("#2d365c").unwrap());

                let submitraw = egui::RichText::new("➕ Submit")
                    .color(Color32::WHITE)
                    .size(13.0);
                let submit =
                    egui::Button::new(submitraw).fill(Color32::from_hex("#2d365c").unwrap());

                let downloadraw = egui::RichText::new("⬇ Start Downloads")
                    .color(Color32::WHITE)
                    .size(13.0);
                let download =
                    egui::Button::new(downloadraw).fill(Color32::from_hex("#2d365c").unwrap());

                let clearraw = egui::RichText::new("🗑 Clear")
                    .color(Color32::WHITE)
                    .size(13.0);
                let clear = egui::Button::new(clearraw).fill(Color32::from_hex("#2d365c").unwrap());

                //==================================================================================
                if ui.add(clipboard).clicked() {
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

                if ui.add(submit).clicked() || enter_pressed {
                    let input = self.url_input.clone();
                    self.add_links(&input);
                    self.url_input.clear();
                }

                // Top Right: Start all downloads
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_pending = self.items.iter().any(|i| {
                        matches!(i.status, DownloadStatus::Queued | DownloadStatus::Failed(_))
                    });

                    if ui.add_enabled(has_pending, download).clicked() {
                        self.start_downloads(ctx);
                    }
                    if ui.add_enabled(!self.items.is_empty(), clear).clicked() {
                        self.items.clear();
                        self.items.shrink_to_fit();
                    }
                });
            });
            ui.add_space(6.0);
        });

        // 3. BOTTOM BAR: [Select Output Path] [Current Path] ... [Choose Browser]
        egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
            //---------------------------------------------------
            let outraw = egui::RichText::new("📁 Output Folder")
                .color(Color32::WHITE)
                .size(13.0);
            let output = egui::Button::new(outraw).fill(Color32::from_hex("#2d365c").unwrap());

            let pathtext = RichText::new(format!("Path: {}", self.config.output_dir.display()))
                .color(Color32::WHITE)
                .size(13.0);

            // --------------------------------------------------
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Bottom Left: Choose output folder
                if ui.add(output).clicked() {
                    if let Some(folder) = FileDialog::new()
                        .set_directory(&self.config.output_dir)
                        .pick_folder()
                    {
                        self.config.output_dir = folder;
                        save_config(&self.config);
                    }
                }

                ui.separator();

                //use the pathtext custom here.
                ui.label(pathtext);

                // Bottom Right: Browser / cookies.txt selector
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    //====================================================================
                    let browser_label = if Path::new(&self.config.browser).is_file() {
                        "cookies.txt".to_string()
                    } else {
                        self.config.browser.clone()
                    };
                    let browsertext = RichText::new(format!("🍪 Browser: {}", browser_label))
                        .color(Color32::WHITE)
                        .size(13.0);
                    // let browserbutton =
                    //     egui::Button::new(browsertext).fill(Color32::from_hex("#2d365c").unwrap());
                    let cookfileraw = egui::RichText::new("📄 Select cookies.txt...")
                        .color(Color32::WHITE)
                        .size(13.0);
                    let cookiebutton =
                        egui::Button::new(cookfileraw).fill(Color32::from_hex("#2d365c").unwrap());

                    //===================================================================
                    ui.menu_button(browsertext, |ui| {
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
                        if ui.add(cookiebutton).clicked() {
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
            let centertext =
                RichText::new("No links queued yet. Paste from clipboard or enter a URL above.")
                    .color(Color32::WHITE)
                    .size(13.0);
            if self.items.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(centertext);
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
