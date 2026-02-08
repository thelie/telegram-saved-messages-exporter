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
                md.push_str(&format!("\n[![photo]({path})]({path})\n"));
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn make_msg(text: &str) -> ExportedMessage {
        ExportedMessage {
            id: 42,
            date: Utc.with_ymd_and_hms(2024, 3, 15, 14, 30, 0).unwrap(),
            text: text.to_string(),
            forward_info: None,
            media_path: None,
            media_placeholder: None,
        }
    }

    #[test]
    fn text_only_message() {
        let md = make_msg("Hello world").to_markdown();
        assert!(md.starts_with("**14:30** | Message ID: 42\n"));
        assert!(md.contains("\nHello world\n"));
    }

    #[test]
    fn empty_text_message() {
        let md = make_msg("").to_markdown();
        assert!(md.contains("Message ID: 42"));
        assert!(!md.contains("\n\n\n")); // no empty text block
    }

    #[test]
    fn message_with_forward() {
        let mut msg = make_msg("Check this out");
        msg.forward_info = Some("Forwarded from **Alice** on 2024-01-10".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("> Forwarded from **Alice** on 2024-01-10"));
        assert!(md.contains("Check this out"));
    }

    #[test]
    fn message_with_image() {
        let mut msg = make_msg("");
        msg.media_path = Some("media/msg_42.jpg".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("[![photo](media/msg_42.jpg)](media/msg_42.jpg)"));
    }

    #[test]
    fn message_with_png() {
        let mut msg = make_msg("");
        msg.media_path = Some("media/msg_42.png".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("[![photo](media/msg_42.png)](media/msg_42.png)"));
    }

    #[test]
    fn message_with_non_image_attachment() {
        let mut msg = make_msg("");
        msg.media_path = Some("media/msg_42.pdf".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("[Attachment](media/msg_42.pdf)"));
        assert!(!md.contains("[![photo]"));
    }

    #[test]
    fn message_with_video_attachment() {
        let mut msg = make_msg("");
        msg.media_path = Some("media/msg_42.mp4".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("[Attachment](media/msg_42.mp4)"));
    }

    #[test]
    fn message_with_placeholder() {
        let mut msg = make_msg("");
        msg.media_placeholder = Some("[Location: 51.5074, -0.1278]".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("[Location: 51.5074, -0.1278]"));
    }

    #[test]
    fn full_message_all_fields() {
        let mut msg = make_msg("Look at this!");
        msg.forward_info = Some("Forwarded from **Bob**".to_string());
        msg.media_path = Some("media/msg_42.jpg".to_string());
        let md = msg.to_markdown();
        assert!(md.contains("**14:30** | Message ID: 42"));
        assert!(md.contains("> Forwarded from **Bob**"));
        assert!(md.contains("Look at this!"));
        assert!(md.contains("[![photo](media/msg_42.jpg)](media/msg_42.jpg)"));
    }

    #[test]
    fn month_names() {
        assert_eq!(month_to_name(1), "January");
        assert_eq!(month_to_name(6), "June");
        assert_eq!(month_to_name(12), "December");
        assert_eq!(month_to_name(0), "Unknown");
        assert_eq!(month_to_name(13), "Unknown");
    }

    #[test]
    fn create_and_append_day_file() {
        let dir = "output/test_day_file";
        std::fs::create_dir_all(dir).unwrap();

        let date = Utc.with_ymd_and_hms(2024, 1, 15, 10, 0, 0).unwrap();
        let date_key = "test_day_file/test_2024-01-15";
        let mut file = create_day_file(&date, date_key).unwrap();

        let msg = make_msg("First message");
        append_message(&mut file, &msg).unwrap();

        let mut msg2 = make_msg("Second message");
        msg2.id = 43;
        append_message(&mut file, &msg2).unwrap();

        // Write trailing separator like main.rs does
        file.write_all(b"\n---\n").unwrap();
        drop(file);

        let content = std::fs::read_to_string(format!("output/{date_key}.md")).unwrap();
        assert!(content.starts_with("# Saved Messages - January 15, 2024\n"));
        assert!(content.contains("\n---\n\n**14:30** | Message ID: 42"));
        assert!(content.contains("First message"));
        assert!(content.contains("Message ID: 43"));
        assert!(content.contains("Second message"));
        assert!(content.ends_with("\n---\n"));

        // Cleanup
        std::fs::remove_dir_all(dir).unwrap();
    }
}
