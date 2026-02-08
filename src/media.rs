use grammers_client::types::Media;
use grammers_client::Client;
use std::path::Path;

/// Derive a file extension from the media type.
pub fn get_file_extension(media: &Media) -> &'static str {
    match media {
        Media::Photo(_) => ".jpg",
        Media::Sticker(s) => mime_to_ext(s.document.mime_type().unwrap_or("")),
        Media::Document(d) => mime_to_ext(d.mime_type().unwrap_or("")),
        Media::Contact(_) => ".vcf",
        _ => "",
    }
}

fn mime_to_ext(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" => ".jpg",
        "image/png" => ".png",
        "image/gif" => ".gif",
        "image/webp" => ".webp",
        "video/mp4" => ".mp4",
        "video/quicktime" => ".mov",
        "audio/mpeg" => ".mp3",
        "audio/ogg" => ".ogg",
        "audio/mp4" => ".m4a",
        "application/pdf" => ".pdf",
        "application/zip" => ".zip",
        "application/x-tgsticker" => ".tgs",
        "image/webm" | "video/webm" => ".webm",
        _ => ".bin",
    }
}

/// Returns true if the media type is downloadable (Photo, Document, Sticker).
pub fn is_downloadable(media: &Media) -> bool {
    matches!(
        media,
        Media::Photo(_) | Media::Document(_) | Media::Sticker(_)
    )
}

/// Download media to `output/media/msg_{id}.{ext}`. Returns the relative path on success.
pub async fn download_message_media(
    client: &Client,
    media: &Media,
    msg_id: i32,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    if !is_downloadable(media) {
        return Ok(None);
    }

    let ext = get_file_extension(media);
    let filename = format!("msg_{msg_id}{ext}");
    let rel_path = format!("media/{filename}");
    let full_path = format!("output/{rel_path}");

    if Path::new(&full_path).exists() {
        return Ok(Some(rel_path));
    }

    client.download_media(media, Path::new(&full_path)).await?;
    Ok(Some(rel_path))
}

/// Produce a text description for non-downloadable media types.
pub fn media_text_placeholder(media: &Media) -> String {
    match media {
        Media::Contact(c) => {
            format!("[Contact: {} {}]", c.first_name(), c.last_name())
        }
        Media::Poll(_) => "[Poll]".to_string(),
        Media::Geo(g) => {
            format!("[Location: {}, {}]", g.latitue(), g.longitude())
        }
        Media::Dice(d) => {
            format!("[Dice: {} = {}]", d.emoji(), d.value())
        }
        Media::Venue(v) => {
            format!("[Venue: {}]", v.title())
        }
        Media::GeoLive(gl) => {
            if let Some(ref g) = gl.geo {
                format!("[Live Location: {}, {}]", g.latitue(), g.longitude())
            } else {
                "[Live Location]".to_string()
            }
        }
        Media::WebPage(_) => "[Web Page]".to_string(),
        _ => "[Unsupported media]".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_to_ext_images() {
        assert_eq!(mime_to_ext("image/jpeg"), ".jpg");
        assert_eq!(mime_to_ext("image/png"), ".png");
        assert_eq!(mime_to_ext("image/gif"), ".gif");
        assert_eq!(mime_to_ext("image/webp"), ".webp");
    }

    #[test]
    fn mime_to_ext_video() {
        assert_eq!(mime_to_ext("video/mp4"), ".mp4");
        assert_eq!(mime_to_ext("video/quicktime"), ".mov");
        assert_eq!(mime_to_ext("video/webm"), ".webm");
    }

    #[test]
    fn mime_to_ext_audio() {
        assert_eq!(mime_to_ext("audio/mpeg"), ".mp3");
        assert_eq!(mime_to_ext("audio/ogg"), ".ogg");
        assert_eq!(mime_to_ext("audio/mp4"), ".m4a");
    }

    #[test]
    fn mime_to_ext_documents() {
        assert_eq!(mime_to_ext("application/pdf"), ".pdf");
        assert_eq!(mime_to_ext("application/zip"), ".zip");
        assert_eq!(mime_to_ext("application/x-tgsticker"), ".tgs");
    }

    #[test]
    fn mime_to_ext_unknown_falls_back_to_bin() {
        assert_eq!(mime_to_ext("application/octet-stream"), ".bin");
        assert_eq!(mime_to_ext("text/plain"), ".bin");
        assert_eq!(mime_to_ext(""), ".bin");
    }
}
