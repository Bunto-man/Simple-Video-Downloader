//these are just a collection of the small fucntions to declutter the file.

use std::env;
use std::fs;
use std::path::PathBuf;
//should hardly use anything tbh
use crate::{AppConfig, CONFIG_FILE};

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
    let lower = stderr.to_lowercase();
    lower.contains("sign in to confirm")
        || lower.contains("cookies")
        || lower.contains("age-restricted")
        || lower.contains("private video")
        || lower.contains("members-only")
        // Twitter / X specific triggers:
        || lower.contains("nsfw")
        || lower.contains("sensitive")
        || lower.contains("not authorized")
        || lower.contains("protected")
        || lower.contains("guest token")
        || lower.contains("failed to parse json")
        || lower.contains("error(s) while querying api")
        || lower.contains("http error 403")
        || lower.contains("http error 429")
        || lower.contains("no video could be found")
}
pub fn needs_impersonate(stderr: &str) -> bool {
    let lower = stderr.to_lowercase();
    lower.contains("generic:impersonate") || lower.contains("cloudflare anti-bot")
}

pub fn impersonate_target_for(browser: &str) -> &'static str {
    let lower = browser.to_lowercase();
    if lower.starts_with("firefox") {
        "firefox"
    } else if lower.starts_with("safari") {
        "safari"
    } else if lower.starts_with("edge") {
        "edge"
    } else {
        // Covers chrome, brave, chromium, opera, vivaldi, or a Brave/Chrome cookies.txt
        "chrome"
    }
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
