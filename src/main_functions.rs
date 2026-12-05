use crate::{AppMsg, helpers::parse_progress};
use eframe::egui;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;
// ///##### Paste mode
// /// - Input: Links: Strings that you, the user, paste into the bar.
// /// - To exit: Press the enter key on an empty line.
// /// - This function builds the links list for you.
// pub fn paste_mode(links: &mut Vec<String>) {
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
// pub fn download_mode(links: &mut Vec<String>, config: &AppConfig) {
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

pub fn run_yt_dlp_streaming(
    id: usize,
    url: &str,
    folder: &PathBuf,
    browserchoice: &str,
    use_cookies: bool,
    tx: &Sender<AppMsg>,
    ctx: &egui::Context,
) -> Result<(), String> {
    let mut cmd = Command::new("yt-dlp");
    cmd.args([
        "--newline",
        "--js-runtimes",
        "node",
        "--remote-components",
        "ejs:github",
    ])
    .arg("-P")
    .arg(folder);

    if use_cookies && !browserchoice.is_empty() {
        if Path::new(browserchoice).is_file() {
            cmd.args(["--cookies", browserchoice]);
        } else {
            cmd.args(["--cookies-from-browser", browserchoice]);
        }
    }

    let mut child = cmd
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not launch yt-dlp: {}", e))?;

    // Drain stderr on a tiny helper thread so the OS pipe buffer never deadlocks
    let stderr_handle = child.stderr.take().map(|mut err_pipe| {
        thread::spawn(move || {
            let mut buf = String::new();
            let _ = err_pipe.read_to_string(&mut buf);
            buf
        })
    });

    // Stream stdout line by line to update the progress bar in real time
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(pct) = parse_progress(&line) {
                let _ = tx.send(AppMsg::Progress(id, pct));
                ctx.request_repaint();
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("Failed waiting for yt-dlp: {}", e))?;

    let stderr_text = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    if status.success() {
        Ok(())
    } else {
        Err(stderr_text.trim().to_string())
    }
}
