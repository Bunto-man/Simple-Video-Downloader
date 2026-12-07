//these are just a collection of the small fucntions to declutter the file.
use rfd::FileDialog;
//should hardly use anything tbh
use crate::{AppConfig, CONFIG_FILE};
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::{Command, Output},
};

pub fn run_yt_dlp(
    url: &str,
    folder: &PathBuf,
    browserchoice: &str,
    use_cookies: bool,
) -> io::Result<Output> {
    let mut cmd = Command::new("yt-dlp");
    cmd.args(["--js-runtimes", "node"]).arg("-P").arg(folder);

    if use_cookies {
        cmd.args(["--cookies-from-browser", browserchoice]);
    }

    cmd.arg(url).output()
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

pub fn save_config(config: &AppConfig) {
    let ini_content = format!(
        "[Settings]\noutput_dir = {}\nbrowser = {}\n",
        config.output_dir.display(),
        config.browser
    );

    if let Err(e) = fs::write(CONFIG_FILE, ini_content) {
        eprintln!("Warning: Could not save {}: {}", CONFIG_FILE, e);
    } else {
        println!("Saved settings to {}.", CONFIG_FILE);
    }
}

pub fn load_config() -> AppConfig {
    let config = AppConfig {
        output_dir: env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        browser: String::new(), // Empty means not chosen yet
    };
    config
}

pub fn choose_browser(config: &mut AppConfig) {
    let prompt = "\nWhat browser do you use for cookies?\n\
        [1] FireFox\n[2] Chrome\n[3] Brave\n[4] Chromium\n[5] Edge\n\
        [6] Opera\n[7] Safari\n[8] Vivaldi\n[9] Whale\n\n\
        Note: Close your browser before downloading if cookies are needed.\n
        NOTE! if nothing else works, sign in with firefox and choose firefox.\n> ";

    let choice = match read_line(prompt).as_str() {
        "1" => "firefox",
        "2" => "chrome",
        "3" => "brave",
        "4" => "chromium",
        "5" => "edge",
        "6" => "opera",
        "7" => "safari",
        "8" => "vivaldi",
        "9" => "whale",
        _ => {
            println!("Invalid choice, defaulting to firefox.");
            "firefox"
        }
    };

    config.browser = choice.to_string();
    println!("Browser set to: {}", config.browser);
    save_config(config);
}

pub fn choose_output_dir(config: &mut AppConfig) {
    println!("Opening folder picker...");

    if let Some(folder) = FileDialog::new()
        .set_directory(&config.output_dir)
        .pick_folder()
    {
        config.output_dir = folder;
        println!("Output folder set to: {}", config.output_dir.display());
        save_config(config);
    } else {
        println!("Folder selection cancelled.");
    }
}

/// #### Takes a string
/// - This function is used in the match statement. That's really all
pub fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
