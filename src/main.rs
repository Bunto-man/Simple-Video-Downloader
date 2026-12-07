//use rfd::FileDialog;
//should hardly use anything tbh
use std::{
    ////env, fs,
    //io::{self, Write},
    path::PathBuf,
    // process::{Command, Output},
    //thread,
};

mod helpers;
mod main_functions;
const CONFIG_FILE: &str = "OutPath.ini";

struct AppConfig {
    output_dir: PathBuf,
    browser: String,
}

fn main() {
    let mut links: Vec<String> = Vec::new();
    let mut config: AppConfig = helpers::load_config();

    loop {
        println!("\n========================================");
        println!("yt-dlp Concurrent Downloader");
        println!("Output Folder: {}", config.output_dir.display());
        println!("Browser:       {}", config.browser);
        println!("Queued Links:  {}", links.len());
        println!("========================================");
        println!("[1] Paste Mode (Add links)");
        println!("[2] Download Mode (Start concurrent downloads)");
        println!("[3] Choose Output Folder");
        println!("[4] Choose Browser");
        println!("[5] Clear Queue");
        println!("[6] Quit");

        match helpers::read_line("\nSelect an option: ").as_str() {
            "1" => main_functions::paste_mode(&mut links),
            "2" => main_functions::download_mode(&mut links, &config),
            "3" => helpers::choose_output_dir(&mut config),
            "4" => helpers::choose_browser(&mut config),
            "5" => {
                links.clear();
                println!("Queue cleared.");
            }
            "6" | "q" | "quit" => break,
            _ => println!("Invalid option. Please enter 1–6."),
        }
    }
}
