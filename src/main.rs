mod export;
mod media;

use grammers_client::Client;
use grammers_client::SignInError;
use grammers_mtsender::SenderPool;
use grammers_session::defs::PeerRef;
use grammers_session::storages::SqliteSession;
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::sync::Arc;

const SESSION_FILE: &str = "telegram.session";

fn prompt(message: &str) -> io::Result<String> {
    print!("{message}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let api_id: i32 = std::env::var("TELEGRAM_API_ID")
        .expect("TELEGRAM_API_ID not set in .env")
        .parse()
        .expect("TELEGRAM_API_ID must be a number");
    let api_hash = std::env::var("TELEGRAM_API_HASH")
        .expect("TELEGRAM_API_HASH not set in .env");

    println!("Connecting to Telegram...");

    let session = Arc::new(SqliteSession::open(SESSION_FILE)?);

    let pool = SenderPool::new(Arc::clone(&session), api_id);
    let client = Client::new(&pool);

    let SenderPool {
        runner,
        updates: _updates,
        handle,
    } = pool;

    let pool_task = tokio::spawn(runner.run());

    // Authenticate if needed
    if !client.is_authorized().await? {
        println!("Not logged in. Starting authentication...");

        let phone = prompt("Enter your phone number (international format): ")?;
        let token = client.request_login_code(&phone, &api_hash).await?;
        let code = prompt("Enter the code you received: ")?;

        match client.sign_in(&token, &code).await {
            Ok(_) => println!("Signed in successfully!"),
            Err(SignInError::PasswordRequired(password_token)) => {
                if let Some(hint) = password_token.hint() {
                    println!("2FA password required (hint: {hint})");
                } else {
                    println!("2FA password required");
                }
                let password = prompt("Enter your 2FA password: ")?;
                client
                    .check_password(password_token, password.trim())
                    .await?;
                println!("Signed in with 2FA successfully!");
            }
            Err(e) => return Err(e.into()),
        }
    }

    let me = client.get_me().await?;
    println!("Logged in as: {} (ID: {})", me.full_name(), me.bare_id());

    // Create output directories
    std::fs::create_dir_all("output/media")?;

    // Fetch all saved messages (saved messages = messages with yourself)
    let me_peer = PeerRef::from(me.raw.clone());
    println!("Fetching saved messages...");
    let mut iter = client.iter_messages(me_peer);
    let total = iter.total().await?;
    println!("Total saved messages: {total}");

    let mut day_files: BTreeMap<String, std::fs::File> = BTreeMap::new();
    let mut count = 0usize;

    while let Some(msg) = iter.next().await? {
        count += 1;

        let date = msg.date();
        let text = msg.text().to_string();

        let preview: String = text.chars().take(50).collect();
        let preview = preview.replace('\n', " ");
        println!("Processing message {count}/{total} | ID: {} | {preview}", msg.id());

        // Forward info
        let forward_info = extract_forward_info(&msg);

        // Media handling
        let mut media_path = None;
        let mut media_placeholder = None;

        if let Some(ref m) = msg.media() {
            if media::is_downloadable(m) {
                match media::download_message_media(&client, m, msg.id()).await {
                    Ok(path) => media_path = path,
                    Err(e) => {
                        eprintln!(
                            "  Warning: failed to download media for msg {}: {e}",
                            msg.id()
                        );
                        media_placeholder = Some(format!("[Media download failed: {e}]"));
                    }
                }
            } else {
                media_placeholder = Some(media::media_text_placeholder(m));
            }
        }

        let exported_msg = export::ExportedMessage {
            id: msg.id(),
            date,
            text,
            forward_info,
            media_path,
            media_placeholder,
        };

        // Write markdown to day file immediately
        let date_key = date.format("%Y-%m-%d").to_string();
        if !day_files.contains_key(&date_key) {
            day_files.insert(date_key.clone(), export::create_day_file(&date, &date_key)?);
        }
        let file = day_files.get_mut(&date_key).unwrap();
        export::append_message(file, &exported_msg)?;
    }

    // Finalize each day file with a trailing separator
    for (_, mut file) in day_files {
        file.write_all(b"\n---\n")?;
    }

    println!("Exported {count} messages. Check the output/ directory.");

    // Graceful shutdown
    drop(client);
    handle.quit();
    pool_task.await?;

    Ok(())
}

fn extract_forward_info(msg: &grammers_client::types::Message) -> Option<String> {
    use grammers_tl_types as tl;

    let fwd = msg.forward_header()?;
    let tl::enums::MessageFwdHeader::Header(header) = fwd;

    let sender_name = header
        .from_name
        .as_deref()
        .unwrap_or("Unknown")
        .to_string();

    let fwd_date = chrono::DateTime::from_timestamp(header.date as i64, 0)
        .map(|dt: chrono::DateTime<chrono::Utc>| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_default();

    if fwd_date.is_empty() {
        Some(format!("Forwarded from **{sender_name}**"))
    } else {
        Some(format!("Forwarded from **{sender_name}** on {fwd_date}"))
    }
}
