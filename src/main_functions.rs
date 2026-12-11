#[cfg(windows)]
use crate::CREATE_NO_WINDOW;
use crate::{AppMsg, helpers::parse_progress};
use eframe::egui;
use std::io::{BufRead, BufReader, Read};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

pub fn run_yt_dlp_streaming(
    id: usize,
    url: &str,
    folder: &PathBuf,
    browserchoice: &str,
    use_cookies: bool,
    extra_args: &[&str],
    tx: &Sender<AppMsg>,
    ctx: &egui::Context,
) -> Result<(), String> {
    let mut cmd = Command::new("yt-dlp");
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "--newline",
        "--trim-filenames",
        "100",
        "--js-runtimes",
        "node",
        "--remote-components",
        "ejs:github",
    ])
    .args(extra_args) //the args that determine the cloudflare thing.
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

    // Read stderr as raw bytes so non-UTF-8 Windows characters never wipe the buffer
    let stderr_handle = child.stderr.take().map(|mut err_pipe| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = err_pipe.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).into_owned()
        })
    });

    // Read stdout line-by-line as raw bytes so non-UTF-8 titles never stop progress updates
    let mut stdout_log = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        let mut raw_line = Vec::new();
        while reader.read_until(b'\n', &mut raw_line).unwrap_or(0) > 0 {
            let line = String::from_utf8_lossy(&raw_line).trim().to_string();
            if let Some(pct) = parse_progress(&line) {
                let _ = tx.send(AppMsg::Progress(id, pct));
                ctx.request_repaint();
            } else if !line.is_empty() {
                stdout_log.push(line);
            }
            raw_line.clear();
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
        let mut details = stderr_text.trim().to_string();
        if details.is_empty() {
            let recent_out = stdout_log
                .iter()
                .rev()
                .take(8)
                .rev()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n");
            details = format!("Exit status: {}\n{}", status, recent_out);
        }

        // Also print to the console when running with `cargo run`
        eprintln!("[Download #{} failed]\n{}\n", id, details);
        Err(details)
    }
}
