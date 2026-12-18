//! The mime tables: guess a mime from a filename, and an extension from a mime.

/// Guess a file's mime type from its extension (case-insensitive). Unknown
/// extensions map to `application/octet-stream`.
pub fn mime_guess_from_name(name: &str) -> String {
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "heic" => "image/heic",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
    .to_string()
}

/// Filename extension for a known image mime (empty when unknown).
pub fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        "image/heic" => "heic",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_mime_case_insensitively() {
        assert_eq!(mime_guess_from_name("Shot.PNG"), "image/png");
        assert_eq!(mime_guess_from_name("a.jpeg"), "image/jpeg");
        assert_eq!(mime_guess_from_name("doc.pdf"), "application/pdf");
        assert_eq!(mime_guess_from_name("noext"), "application/octet-stream");
    }

    #[test]
    fn ext_for_unknown_mime_is_empty() {
        assert_eq!(ext_for_mime("image/png"), "png");
        assert_eq!(ext_for_mime("text/plain"), "");
    }
}
