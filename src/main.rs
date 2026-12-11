#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//this is the egui version
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

mod dashboard;
mod helpers;
mod main_functions;
const CONFIG_FILE: &str = "OutPath.ini";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct AppConfig {
    output_dir: PathBuf,
    browser: String,
}
#[derive(Clone, PartialEq)]
enum DownloadStatus {
    Queued,
    Downloading(f32),
    RetryingCookies(f32),
    CloudFlareSpoof(f32),
    Finished,
    Failed(String),
}

struct DownloadItem {
    id: usize,
    url: String,
    status: DownloadStatus,
}

enum AppMsg {
    Progress(usize, f32),
    RetryingCookies(usize),
    CloudFlareSpoof(usize),
    Finished(usize),
    Failed(usize, String),
}

struct YtDlpApp {
    config: AppConfig,
    url_input: String,
    items: Vec<DownloadItem>,
    next_id: usize,
    tx: Sender<AppMsg>,
    rx: Receiver<AppMsg>,
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "yt-dlp Concurrent Downloader",
        options,
        Box::new(|_cc| Ok(Box::new(YtDlpApp::default()))),
    )
}
