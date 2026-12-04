//the main fucntions here.
use crate::{AppConfig, helpers};
use std::thread;

///##### Paste mode
/// - Input: Links: Strings that you, the user, paste into the bar.
/// - To exit: Press the enter key on an empty line.
/// - This function builds the links list for you.
pub fn paste_mode(links: &mut Vec<String>) {
    println!("\n--- PASTE MODE ---");
    println!("Paste video links (one per line). Press ENTER on an empty line when done:");

    loop {
        let line = helpers::read_line("> ");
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
pub fn download_mode(links: &mut Vec<String>, config: &AppConfig) {
    if links.is_empty() {
        println!("\nQueue is empty. Switch to Paste Mode first.");
        return;
    }

    let total = links.len();
    println!(
        "\n--- DOWNLOAD MODE ---\nStarting {} concurrent download(s) into: {}\n",
        total,
        config.output_dir.display()
    );

    let mut handles = Vec::with_capacity(total);

    for (index, url) in links.drain(..).enumerate() {
        let folder = config.output_dir.clone();
        let browser = config.browser.clone();
        let num = index + 1;

        let handle = thread::spawn(move || -> Option<String> {
            println!("[{}/{}] ⬇️  Starting: {}", num, total, url);

            let mut result = helpers::run_yt_dlp(&url, &folder, &browser, false);

            if let Ok(ref output) = result {
                if !output.status.success() {
                    let err = String::from_utf8_lossy(&output.stderr);
                    if helpers::needs_cookies(&err) {
                        println!(
                            "[{}/{}] 🍪 Auth required, retrying with {} cookies: {}",
                            num, total, browser, url
                        );
                        result = helpers::run_yt_dlp(&url, &folder, &browser, true);
                    }
                }
            }

            match result {
                Ok(output) if output.status.success() => {
                    println!("[{}/{}] ✅ Finished: {}", num, total, url);
                    None // Success: remove from queue
                }
                Ok(output) => {
                    let out = String::from_utf8_lossy(&output.stdout);
                    let err = String::from_utf8_lossy(&output.stderr);
                    eprintln!(
                        "[{}/{}] ❌ Failed: {}\n    Stdout: {}\n    Reason: {}",
                        num,
                        total,
                        url,
                        out.trim(),
                        err.trim()
                    );
                    Some(url)
                }
                Err(e) => {
                    eprintln!("[{}/{}] ❌ Could not launch yt-dlp: {}", num, total, e);
                    Some(url) // Failed: return to queue
                }
            }
        });

        handles.push(handle);
    }

    // Re-queue any links that failed so you don't have to re-paste them
    for handle in handles {
        if let Ok(Some(failed_url)) = handle.join() {
            links.push(failed_url);
        }
    }

    if links.is_empty() {
        println!("\nAll downloads finished!");
    } else {
        println!(
            "\nFinished with {} failed link(s). They have been kept in your queue to retry.",
            links.len()
        );
    }
}
