//these are just a collection of the small fucntions to declutter the file.

use std::env;
use std::fs;
use std::path::PathBuf;
//should hardly use anything tbh
use crate::{AppConfig, CONFIG_FILE};

// pub fn run_yt_dlp(
//     url: &str,
//     folder: &PathBuf,
//     browserchoice: &str,
//     use_cookies: bool,
// ) -> io::Result<Output> {
//     let mut cmd = Command::new("yt-dlp");
//     cmd.args(["--js-runtimes", "node"]).arg("-P").arg(folder);

//     if use_cookies {
//         cmd.args(["--cookies-from-browser", browserchoice]);
//     }

//     cmd.arg(url).output()
// }

// pub fn needs_cookies(stderr: &str) -> bool {
//     let lower = stderr.to_lowercase();
//     lower.contains("sign in to confirm")
//         || lower.contains("cookies")
//         || lower.contains("age-restricted")
//         || lower.contains("private video")
//         || lower.contains("members-only")
// }

pub fn save_config(config: &AppConfig) {
    let ini_content = format!(
        "[Settings]\noutput_dir = {}\nbrowser = {}\n",
        config.output_dir.display(),
        config.browser
    );
    let _ = fs::write(CONFIG_FILE, ini_content);
}

pub fn load_config() -> AppConfig {
    let mut config = AppConfig {
        output_dir: env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        browser: "firefox".to_string(),
    };

    if let Ok(content) = fs::read_to_string(CONFIG_FILE) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
                continue;
            }
            if let Some((key, val)) = trimmed.split_once('=') {
                match key.trim().to_lowercase().as_str() {
                    "output_dir" => {
                        let saved_path = PathBuf::from(val.trim());
                        if saved_path.is_dir() {
                            config.output_dir = saved_path;
                        }
                    }
                    "browser" => {
                        let b = val.trim();
                        if !b.is_empty() {
                            config.browser = b.to_string();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    config
}

pub fn needs_cookies(stderr: &str) -> bool {
    //new
    let lower = stderr.to_lowercase();
    lower.contains("sign in to confirm")
        || lower.contains("cookies")
        || lower.contains("age-restricted")
        || lower.contains("private video")
        || lower.contains("members-only")
}

/// Extracts percentage (0.0..=1.0) from lines like: `[download]  45.2% of ...`
pub fn parse_progress(line: &str) -> Option<f32> {
    if !line.contains("[download]") || !line.contains('%') {
        return None;
    }
    for token in line.split_whitespace() {
        if let Some(num_str) = token.strip_suffix('%') {
            if let Ok(pct) = num_str.parse::<f32>() {
                return Some((pct / 100.0).clamp(0.0, 1.0));
            }
        }
    }
    None
}

// pub fn choose_browser(config: &mut AppConfig) {
//     let prompt = "\nWhat browser do you use for cookies?\n\
//         [1] FireFox\n[2] Chrome\n[3] Brave\n[4] Chromium\n[5] Edge\n\
//         [6] Opera\n[7] Safari\n[8] Vivaldi\n[9] Whale\n\n\
//         Note: Close your browser before downloading if cookies are needed.\n
//         NOTE! if nothing else works, sign in with firefox and choose firefox.\n> ";

//     let choice = match read_line(prompt).as_str() {
//         "1" => "firefox",
//         "2" => "chrome",
//         "3" => "brave",
//         "4" => "chromium",
//         "5" => "edge",
//         "6" => "opera",
//         "7" => "safari",
//         "8" => "vivaldi",
//         "9" => "whale",
//         _ => {
//             println!("Invalid choice, defaulting to firefox.");
//             "firefox"
//         }
//     };

//     config.browser = choice.to_string();
//     println!("Browser set to: {}", config.browser);
//     save_config(config);
// }

// pub fn choose_output_dir(config: &mut AppConfig) {
//     println!("Opening folder picker...");

//     if let Some(folder) = FileDialog::new()
//         .set_directory(&config.output_dir)
//         .pick_folder()
//     {
//         config.output_dir = folder;
//         println!("Output folder set to: {}", config.output_dir.display());
//         save_config(config);
//     } else {
//         println!("Folder selection cancelled.");
//     }
// }

// /// #### Takes a string
// /// - This function is used in the match statement. That's really all
// pub fn read_line(prompt: &str) -> String {
//     print!("{}", prompt);
//     io::stdout().flush().unwrap();
//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     input.trim().to_string()
// }
