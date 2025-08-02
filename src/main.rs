use teloxide::prelude::*;
use tempfile::NamedTempFile;

fn yt_dlp_path() -> &'static String {
    use std::env;

    const KEY: &str = "YT_DLP_PATH";
    let default_path = String::from(if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    });

    use std::sync::OnceLock;
    static YT_DLP_PATH: OnceLock<String> = OnceLock::new();
    YT_DLP_PATH.get_or_init(|| match env::var(KEY) {
        Ok(path) => {
            log::info!("Using {KEY} = {path}");
            path
        }
        Err(env::VarError::NotPresent) => default_path,
        Err(env::VarError::NotUnicode(_)) => {
            log::warn!("Couldn't interpret {KEY}. Defaulting to {default_path}");
            default_path
        }
    })
}

#[tokio::main]
async fn main() {
    pretty_env_logger::init();

    // Call for potential log statements
    let _ = yt_dlp_path();

    log::info!("Starting yt-dlp-telegram-bot...");
    teloxide::repl(Bot::from_env(), |bot: Bot, msg: Message| async move {
        let id = msg.chat.id;
        if let Some(url) = extract_url(&msg) {
            match get_username(&msg) {
                Some(username) => log::info!("{username}: {url}"),
                None => log::info!("{url}"),
            }

            if let Some(tempfile) = download_video(&url).await {
                use teloxide::types::InputFile;
                let _ = bot.send_video(id, InputFile::file(tempfile.path())).await?;
            }
        }
        Ok(())
    })
    .await;
}

fn extract_url(msg: &Message) -> Option<String> {
    use regex::Regex;
    use teloxide::types::{MediaKind, MessageKind};
    if let MessageKind::Common(msg) = &msg.kind {
        if let MediaKind::Text(msg) = &msg.media_kind {
            let re = Regex::new(r"^(http(s)?:\/\/)?(www.)?instagram.com\/reel\/([A-Za-z0-9]{11})")
                .unwrap();

            if let Some(caps) = re.captures(&msg.text) {
                let reel_id = caps.get(4).unwrap().as_str();
                return Some(format!("https://www.instagram.com/reel/{reel_id}"));
            }
        }
    }
    None
}

fn get_username(msg: &Message) -> &Option<String> {
    match &msg.from {
        None => &None,
        Some(user) => &user.username,
    }
}

async fn download_video(url: &str) -> Option<NamedTempFile> {
    match tempfile::Builder::new().suffix(".mp4").tempfile() {
        Err(err) => {
            log::error!("Error creating temporary file: {err}");
            None
        }
        Ok(file) => {
            use tokio::process::Command;
            let result = Command::new(yt_dlp_path())
                .arg("--force-overwrites")
                .arg("--ignore-config")
                .arg("--output")
                .arg(file.path())
                .arg("--preset-alias")
                .arg("mp4")
                .arg(url)
                .output()
                .await;

            match result {
                Err(err) => {
                    log::error!("failed to execute yt-dlp: {err}");
                    None
                }
                Ok(output) => {
                    if output.status.success() {
                        Some(file)
                    } else {
                        log::error!(
                            "yt-dlp error: {}",
                            String::from_utf8(output.stderr).unwrap()
                        );
                        None
                    }
                }
            }
        }
    }
}
