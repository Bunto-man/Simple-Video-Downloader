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

// fn run_yt_dlp(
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

// fn needs_cookies(stderr: &str) -> bool {
//     let lower = stderr.to_lowercase();
//     lower.contains("sign in to confirm")
//         || lower.contains("cookies")
//         || lower.contains("age-restricted")
//         || lower.contains("private video")
//         || lower.contains("members-only")
// }

// fn save_config(config: &AppConfig) {
//     let ini_content = format!(
//         "[Settings]\noutput_dir = {}\nbrowser = {}\n",
//         config.output_dir.display(),
//         config.browser
//     );

//     if let Err(e) = fs::write(CONFIG_FILE, ini_content) {
//         eprintln!("Warning: Could not save {}: {}", CONFIG_FILE, e);
//     } else {
//         println!("Saved settings to {}.", CONFIG_FILE);
//     }
// }

// fn load_config() -> AppConfig {
//     let mut config = AppConfig {
//         output_dir: env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
//         browser: String::new(), // Empty means not chosen yet
//     };

//     if let Ok(content) = fs::read_to_string(CONFIG_FILE) {
//         for line in content.lines() {
//             let trimmed = line.trim();
//             if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
//                 continue;
//             }

//             if let Some((key, val)) = trimmed.split_once('=') {
//                 match key.trim().to_lowercase().as_str() {
//                     "output_dir" => {
//                         let saved_path = PathBuf::from(val.trim());
//                         if saved_path.is_dir() {
//                             config.output_dir = saved_path;
//                         }
//                     }
//                     "browser" => {
//                         config.browser = val.trim().to_string();
//                     }
//                     _ => {}
//                 }
//             }
//         }
//     }

//     config
// }

// fn choose_browser(config: &mut AppConfig) {
//     let prompt = "\nWhat browser do you use for cookies?\n\
//         [1] Chrome\n[2] Firefox\n[3] Brave\n[4] Chromium\n[5] Edge\n\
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

// fn choose_output_dir(config: &mut AppConfig) {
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
// fn read_line(prompt: &str) -> String {
//     print!("{}", prompt);
//     io::stdout().flush().unwrap();
//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     input.trim().to_string()
// }
// ///##### Paste mode
// /// - Input: Links: Strings that you, the user, paste into the bar.
// /// - To exit: Press the enter key on an empty line.
// /// - This function builds the links list for you.
// fn paste_mode(links: &mut Vec<String>) {
//     println!("\n--- PASTE MODE ---");
//     println!("Paste video links (one per line). Press ENTER on an empty line when done:");

//     loop {
//         let line = helpers::read_line("> ");
//         if line.is_empty() || line.eq_ignore_ascii_case("done") {
//             break;
//         }
//         if !links.contains(&line) {
//             links.push(line);
//         } else {
//             println!("  (Skipped duplicate link)");
//         }
//     }

//     println!("Queue now has {} link(s).", links.len());
// }
// /// ### Download mode
// /// - Takes the links vector built earlier (hopefully)
// /// The output directory is specified.
// fn download_mode(links: &mut Vec<String>, config: &AppConfig) {
//     if links.is_empty() {
//         println!("\nQueue is empty. Switch to Paste Mode first.");
//         return;
//     }

//     let total = links.len();
//     println!(
//         "\n--- DOWNLOAD MODE ---\nStarting {} concurrent download(s) into: {}\n",
//         total,
//         config.output_dir.display()
//     );

//     let mut handles = Vec::with_capacity(total);

//     for (index, url) in links.drain(..).enumerate() {
//         let folder = config.output_dir.clone();
//         let browser = config.browser.clone();
//         let num = index + 1;

//         let handle = thread::spawn(move || -> Option<String> {
//             println!("[{}/{}] ⬇️  Starting: {}", num, total, url);

//             let mut result = helpers::run_yt_dlp(&url, &folder, &browser, false);

//             if let Ok(ref output) = result {
//                 if !output.status.success() {
//                     let err = String::from_utf8_lossy(&output.stderr);
//                     if helpers::needs_cookies(&err) {
//                         println!(
//                             "[{}/{}] 🍪 Auth required, retrying with {} cookies: {}",
//                             num, total, browser, url
//                         );
//                         result = helpers::run_yt_dlp(&url, &folder, &browser, true);
//                     }
//                 }
//             }

//             match result {
//                 Ok(output) if output.status.success() => {
//                     println!("[{}/{}] ✅ Finished: {}", num, total, url);
//                     None // Success: remove from queue
//                 }
//                 Ok(output) => {
//                     let out = String::from_utf8_lossy(&output.stdout);
//                     let err = String::from_utf8_lossy(&output.stderr);
//                     eprintln!(
//                         "[{}/{}] ❌ Failed: {}\n    Stdout: {}\n    Reason: {}",
//                         num,
//                         total,
//                         url,
//                         out.trim(),
//                         err.trim()
//                     );
//                     Some(url)
//                 }
//                 Err(e) => {
//                     eprintln!("[{}/{}] ❌ Could not launch yt-dlp: {}", num, total, e);
//                     Some(url) // Failed: return to queue
//                 }
//             }
//         });

//         handles.push(handle);
//     }

//     // Re-queue any links that failed so you don't have to re-paste them
//     for handle in handles {
//         if let Ok(Some(failed_url)) = handle.join() {
//             links.push(failed_url);
//         }
//     }

//     if links.is_empty() {
//         println!("\nAll downloads finished!");
//     } else {
//         println!(
//             "\nFinished with {} failed link(s). They have been kept in your queue to retry.",
//             links.len()
//         );
//     }
// }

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
