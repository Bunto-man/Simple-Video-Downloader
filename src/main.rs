use rfd::FileDialog;
//should hardly use anything tbh
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::Command,
    thread,
};

const CONFIG_FILE: &str = "OutPath.ini";

fn load_output_dir() -> PathBuf {
    let fallback = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    if let Ok(content) = fs::read_to_string(CONFIG_FILE) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
                continue;
            }

            if let Some((key, val)) = trimmed.split_once('=') {
                if key.trim().eq_ignore_ascii_case("output_dir") {
                    let saved_path = PathBuf::from(val.trim());
                    if saved_path.is_dir() {
                        return saved_path;
                    }
                }
            }
        }
    }

    fallback
}

fn choose_output_dir(output_dir: &mut PathBuf) {
    println!("Opening folder picker...");

    if let Some(folder) = FileDialog::new().set_directory(&*output_dir).pick_folder() {
        *output_dir = folder;
        println!("Output folder set to: {}", output_dir.display());

        let ini_content = format!("[Settings]\noutput_dir = {}\n", output_dir.display());
        if let Err(e) = fs::write(CONFIG_FILE, ini_content) {
            eprintln!("Warning: Could not save {}: {}", CONFIG_FILE, e);
        } else {
            println!("Saved output folder to {}.", CONFIG_FILE);
        }
    } else {
        println!("Folder selection cancelled.");
    }
}

/// #### Takes a string
/// - This function is used in the match statement. That's really all
fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
///##### Paste mode
/// - Input: Links: Strings that you, the user, paste into the bar.
/// - To exit: Press the enter key on an empty line.
/// - This function builds the links list for you.
fn paste_mode(links: &mut Vec<String>) {
    println!("\n--- PASTE MODE ---");
    println!("Paste video links (one per line). Press ENTER on an empty line when done:");

    loop {
        let line = read_line("> ");
        if line.is_empty() || line.eq_ignore_ascii_case("done") {
            break;
        }
        if !links.contains(&line) {
            links.push(line);
        } else {
            println!("  (Skipped duplicate link)");
        }
    }

    println!("Queue now has {} link(s).", links.len());
}
/// ### Download mode
/// - Takes the links vector built earlier (hopefully)
/// The output directory is specified.
fn download_mode(links: &mut Vec<String>, output_dir: &PathBuf) {
    if links.is_empty() {
        println!("\nQueue is empty. Switch to Paste Mode first.");
        return;
    }

    let total = links.len();
    println!(
        "\n--- DOWNLOAD MODE ---\nStarting {} concurrent download(s) into: {}\n",
        total,
        output_dir.display()
    );

    let mut handles = Vec::with_capacity(total);

    for (index, url) in links.drain(..).enumerate() {
        let folder = output_dir.clone();
        let num = index + 1;

        let handle = thread::spawn(move || {
            println!("[{}/{}] ⬇️  Starting: {}", num, total, url);

            let result = Command::new("yt-dlp")
                .args(["--js-runtimes", "node"])
                .arg("-P")
                .arg(&folder)
                .arg(&url)
                .output();

            match result {
                Ok(output) if output.status.success() => {
                    println!("[{}/{}] ✅ Finished: {}", num, total, url);
                }
                Ok(output) => {
                    let err = String::from_utf8_lossy(&output.stderr);
                    eprintln!(
                        "[{}/{}] ❌ Failed: {}\n    Reason: {}",
                        num,
                        total,
                        url,
                        err.trim()
                    );
                }
                Err(e) => {
                    eprintln!(
                        "[{}/{}] ❌ Could not launch yt-dlp (is it in your PATH?): {}",
                        num, total, e
                    );
                }
            }
        });

        handles.push(handle);
    }

    // Wait for every download thread to finish before returning to the menu
    for handle in handles {
        let _ = handle.join();
    }

    println!("\nAll downloads finished!");
}

fn main() {
    let mut links: Vec<String> = Vec::new();
    let mut output_dir: PathBuf = load_output_dir();

    loop {
        println!("\n========================================");
        println!("yt-dlp Concurrent Downloader");
        println!("Output Folder: {}", output_dir.display());
        println!("Queued Links:  {}", links.len());
        println!("========================================");
        println!("[1] Paste Mode (Add links)");
        println!("[2] Download Mode (Start concurrent downloads)");
        println!("[3] Choose Output Folder");
        println!("[4] Clear Queue");
        println!("[5] Quit");

        match read_line("\nSelect an option: ").as_str() {
            "1" => paste_mode(&mut links),
            "2" => download_mode(&mut links, &output_dir),
            "3" => choose_output_dir(&mut output_dir),
            "4" => {
                links.clear();
                println!("Queue cleared.");
            }
            "5" | "q" | "quit" => break,
            _ => println!("Invalid option. Please enter 1–5."),
        }
    }
}
