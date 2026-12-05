//! Media-file classification used by the import pipeline.

/// The audio families Readarr distinguishes when importing a book file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    Flac,
    Mp3,
    M4b,
}

/// Return the audio format for a file extension.
///
/// The extension is matched case-insensitively and may be supplied with or
/// without the leading dot. Matroska audio (`.mka`) and Opus (`.opus`) are
/// recognized alongside the existing containers.
pub fn audio_format(extension: &str) -> Option<AudioFormat> {
    let extension = extension.trim_start_matches('.').to_ascii_lowercase();

    match extension.as_str() {
        "flac" | "ape" | "wavpack" | "wav" | "alac" => Some(AudioFormat::Flac),
        "m4b" | "mka" => Some(AudioFormat::M4b),
        "mp2" | "mp3" | "wma" | "m4a" | "m4p" | "aac" | "mp4a" | "ogg" | "oga" | "opus"
        | "vorbis" => Some(AudioFormat::Mp3),
        _ => None,
    }
}

/// Whether the extension belongs to a supported audio file.
pub fn is_audio_extension(extension: &str) -> bool {
    audio_format(extension).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_audiobook_containers() {
        assert_eq!(audio_format(".m4b"), Some(AudioFormat::M4b));
        assert_eq!(audio_format("MKA"), Some(AudioFormat::M4b));
        assert_eq!(audio_format(".opus"), Some(AudioFormat::Mp3));
        assert_eq!(audio_format("flac"), Some(AudioFormat::Flac));
    }

    #[test]
    fn rejects_ebook_and_unknown_extensions() {
        assert_eq!(audio_format(".epub"), None);
        assert_eq!(audio_format(""), None);
        assert!(!is_audio_extension("pdf"));
    }
}
