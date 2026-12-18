//! Plain file I/O at user-chosen paths (backup export/import, folder-cover
//! images) and the `data:` URL encoding the webview UI exchanges images in.

use base64::Engine as _;

use crate::mime::mime_guess_from_name;

/// Encode `bytes` as a `data:<mime>;base64,…` URL.
pub fn to_data_url(mime: &str, bytes: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{b64}")
}

/// Split a `data:` URL into its mime (empty when absent) and decoded bytes.
pub fn parse_data_url(data_url: &str) -> Result<(&str, Vec<u8>), String> {
    let comma = data_url
        .find(',')
        .ok_or_else(|| "bad data url".to_string())?;
    let header = &data_url[..comma];
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&data_url.as_bytes()[comma + 1..])
        .map_err(|e| e.to_string())?;
    let mime = header
        .strip_prefix("data:")
        .and_then(|h| h.split(';').next())
        .unwrap_or("");
    Ok((mime, bytes))
}

/// Read any image file the user picked (folder cover) into a `data:` URL.
pub fn read_image_as_data_url(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let mime = mime_guess_from_name(path);
    Ok(to_data_url(&mime, &bytes))
}

/// Write a UTF-8 text file to a user-chosen path (backup export).
pub fn save_text_file(path: &str, contents: &str) -> Result<(), String> {
    std::fs::write(path, contents).map_err(|e| e.to_string())
}

/// Read a UTF-8 text file from a user-chosen path (backup import).
pub fn read_text_file(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "qb-files-test-{tag}-{}",
            crate::staging::now_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn save_and_read_text_file_round_trip() {
        let root = scratch("txtfile");
        let p = root.join("quickboard-backup.json");
        let path = p.to_string_lossy().to_string();
        let contents = "{\"version\":1,\"items\":[]}";
        save_text_file(&path, contents).unwrap();
        assert_eq!(read_text_file(&path).unwrap(), contents);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn data_url_round_trip() {
        let url = to_data_url("image/png", b"PNGDATA");
        assert!(url.starts_with("data:image/png;base64,"));
        let (mime, bytes) = parse_data_url(&url).unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, b"PNGDATA");
    }

    #[test]
    fn parse_data_url_rejects_missing_comma() {
        assert_eq!(
            parse_data_url("data:image/png;base64").unwrap_err(),
            "bad data url"
        );
    }

    #[test]
    fn read_image_as_data_url_guesses_mime_from_path() {
        let root = scratch("img");
        let p = root.join("cover.JPG");
        std::fs::write(&p, b"JPEG").unwrap();
        let url = read_image_as_data_url(&p.to_string_lossy()).unwrap();
        assert_eq!(url, to_data_url("image/jpeg", b"JPEG"));
        std::fs::remove_dir_all(&root).ok();
    }
}
