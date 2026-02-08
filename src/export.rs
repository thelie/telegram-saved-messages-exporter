use chrono::{DateTime, Datelike, Utc};
use std::io::Write;

/// A single processed message ready for markdown export.
pub struct ExportedMessage {
    pub id: i32,
    pub date: DateTime<Utc>,
    pub text: String,
    pub forward_info: Option<String>,
    pub media_path: Option<String>,
    pub media_placeholder: Option<String>,
}

impl ExportedMessage {
    /// Render this message as a markdown block.
    pub fn to_markdown(&self) -> String {
        let time = self.date.format("%H:%M");
        let mut md = format!("**{time}** | Message ID: {}\n", self.id);

        if let Some(ref fwd) = self.forward_info {
            md.push_str(&format!("\n> {fwd}\n"));
        }

        if !self.text.is_empty() {
            md.push('\n');
            md.push_str(&self.text);
            md.push('\n');
        }

        if let Some(ref path) = self.media_path {
            let ext = path.rsplit('.').next().unwrap_or("");
            let is_image = matches!(ext, "jpg" | "jpeg" | "png" | "gif" | "webp");
            if is_image {
                md.push_str(&format!("\n![photo]({path})\n"));
            } else {
                md.push_str(&format!("\n[Attachment]({path})\n"));
            }
        }

        if let Some(ref placeholder) = self.media_placeholder {
            md.push('\n');
            md.push_str(placeholder);
            md.push('\n');
        }

        md
    }
}

/// Create a new day file with the date header.
pub fn create_day_file(
    date: &DateTime<Utc>,
    date_key: &str,
) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let month_name = month_to_name(date.month());
    let header = format!(
        "# Saved Messages - {} {}, {}\n",
        month_name,
        date.day(),
        date.year()
    );

    let path = format!("output/{date_key}.md");
    let mut file = std::fs::File::create(&path)?;
    file.write_all(header.as_bytes())?;
    Ok(file)
}

/// Append a single message's markdown to an open day file.
pub fn append_message(
    file: &mut std::fs::File,
    msg: &ExportedMessage,
) -> Result<(), Box<dyn std::error::Error>> {
    file.write_all(b"\n---\n\n")?;
    file.write_all(msg.to_markdown().as_bytes())?;
    Ok(())
}

fn month_to_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Unknown",
    }
}
