//! The list of output formats MediaForge can write. Each row is either handled inside Rust (`image` crate or the
//! built-in text converters) or handed to ffmpeg with the output arguments listed here.
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Image,
    Audio,
    Video,
    Text,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Image => "Image",
            Kind::Audio => "Audio",
            Kind::Video => "Video",
            Kind::Text => "Text",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Backend {
    RustImage,
    Ffmpeg,
    Text,
}

#[derive(Clone, Copy)]
pub struct Format {
    pub id: &'static str,
    pub ext: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub backend: Backend,
    /// ffmpeg output arguments (only for `Backend::Ffmpeg`).
    pub args: &'static [&'static str],
}

const fn f(id: &'static str, ext: &'static str, label: &'static str, kind: Kind, backend: Backend, args: &'static [&'static str]) -> Format {
    Format { id, ext, label, kind, backend, args }
}

pub const FORMATS: &[Format] = &[
    // --- images written by the `image` crate ---
    f("png", "png", "PNG image", Kind::Image, Backend::RustImage, &[]),
    f("jpg", "jpg", "JPEG image", Kind::Image, Backend::RustImage, &[]),
    f("jpeg", "jpg", "JPEG image (alias)", Kind::Image, Backend::RustImage, &[]),
    f("bmp", "bmp", "Windows bitmap", Kind::Image, Backend::RustImage, &[]),
    f("webp", "webp", "WebP image (lossless)", Kind::Image, Backend::RustImage, &[]),
    f("ico", "ico", "Windows icon", Kind::Image, Backend::RustImage, &[]),
    f("tga", "tga", "TGA image", Kind::Image, Backend::RustImage, &[]),
    f("pbm", "pbm", "Portable bitmap (B/W)", Kind::Image, Backend::RustImage, &[]),
    f("pgm", "pgm", "Portable graymap", Kind::Image, Backend::RustImage, &[]),
    f("ppm", "ppm", "Portable pixmap", Kind::Image, Backend::RustImage, &[]),
    f("hdr", "hdr", "Radiance HDR", Kind::Image, Backend::RustImage, &[]),
    f("ff", "ff", "Farbfeld", Kind::Image, Backend::RustImage, &[]),
    // --- images and animations written by ffmpeg ---
    f("gif", "gif", "GIF image / animation", Kind::Image, Backend::Ffmpeg, &["-f", "gif"]),
    f("tiff", "tiff", "TIFF image", Kind::Image, Backend::Ffmpeg, &["-c:v", "tiff", "-update", "1", "-f", "image2"]),
    f("tif", "tif", "TIFF image (alias)", Kind::Image, Backend::Ffmpeg, &["-c:v", "tiff", "-update", "1", "-f", "image2"]),
    f("apng", "apng", "Animated PNG", Kind::Image, Backend::Ffmpeg, &["-c:v", "apng", "-plays", "0", "-f", "apng"]),
    f("avif", "avif", "AVIF image", Kind::Image, Backend::Ffmpeg, &["-c:v", "libaom-av1", "-still-picture", "1", "-crf", "30", "-f", "avif"]),
    f("webpl", "webp", "WebP image (lossy, ffmpeg)", Kind::Image, Backend::Ffmpeg, &["-c:v", "libwebp", "-lossless", "0", "-f", "webp"]),
    f("qoi", "qoi", "Quite OK Image", Kind::Image, Backend::Ffmpeg, &["-c:v", "qoi", "-update", "1", "-f", "image2"]),
    f("exr", "exr", "OpenEXR image", Kind::Image, Backend::Ffmpeg, &["-c:v", "exr", "-update", "1", "-f", "image2"]),
    // --- audio ---
    f("mp3", "mp3", "MP3 audio", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "libmp3lame", "-q:a", "2", "-f", "mp3"]),
    f("wav", "wav", "WAV audio (PCM 16-bit)", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "pcm_s16le", "-f", "wav"]),
    f("flac", "flac", "FLAC lossless", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "flac", "-f", "flac"]),
    f("ogg", "ogg", "Ogg Vorbis", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "libvorbis", "-q:a", "5", "-f", "ogg"]),
    f("opus", "opus", "Opus audio", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "libopus", "-b:a", "128k", "-f", "opus"]),
    f("m4a", "m4a", "M4A (AAC)", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "aac", "-b:a", "192k", "-f", "ipod"]),
    f("aac", "aac", "AAC (ADTS)", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "aac", "-b:a", "192k", "-f", "adts"]),
    f("wma", "wma", "Windows Media Audio", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "wmav2", "-b:a", "192k", "-f", "asf"]),
    f("aiff", "aiff", "AIFF audio", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "pcm_s16be", "-f", "aiff"]),
    f("ac3", "ac3", "Dolby AC-3", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "ac3", "-b:a", "192k", "-f", "ac3"]),
    f("alac", "m4a", "ALAC lossless (m4a)", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "alac", "-f", "ipod"]),
    f("mp2", "mp2", "MPEG audio layer 2", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "mp2", "-b:a", "192k", "-f", "mp2"]),
    f("mka", "mka", "Matroska audio (Opus)", Kind::Audio, Backend::Ffmpeg, &["-vn", "-c:a", "libopus", "-b:a", "128k", "-f", "matroska"]),
    // --- video ---
    f("mp4", "mp4", "MP4 (H.264 / AAC)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-preset", "medium", "-crf", "23", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-f", "mp4"]),
    f("hevc", "mp4", "MP4 (H.265 / HEVC / AAC)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx265", "-preset", "medium", "-crf", "28", "-tag:v", "hvc1", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-f", "mp4"]),
    f("mkv", "mkv", "Matroska (H.264 / AAC)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-preset", "medium", "-crf", "23", "-c:a", "aac", "-b:a", "160k", "-f", "matroska"]),
    f("webm", "webm", "WebM (VP9 / Opus)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libvpx-vp9", "-crf", "32", "-b:v", "0", "-c:a", "libopus", "-b:a", "128k", "-f", "webm"]),
    f("mov", "mov", "QuickTime (H.264 / AAC)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-crf", "23", "-c:a", "aac", "-f", "mov"]),
    f("avi", "avi", "AVI (MPEG-4 / MP3)", Kind::Video, Backend::Ffmpeg, &["-c:v", "mpeg4", "-q:v", "3", "-c:a", "libmp3lame", "-f", "avi"]),
    f("m4v", "m4v", "M4V (H.264 / AAC)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-crf", "23", "-c:a", "aac", "-f", "mp4"]),
    f("flv", "flv", "Flash video (H.264)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-crf", "23", "-c:a", "aac", "-f", "flv"]),
    f("wmv", "wmv", "Windows Media Video", Kind::Video, Backend::Ffmpeg, &["-c:v", "wmv2", "-b:v", "2M", "-c:a", "wmav2", "-f", "asf"]),
    f("ogv", "ogv", "Ogg video (VP8 / Vorbis)", Kind::Video, Backend::Ffmpeg, &["-c:v", "libvpx", "-b:v", "2M", "-c:a", "libvorbis", "-f", "ogg"]),
    f("mpg", "mpg", "MPEG-2 program stream", Kind::Video, Backend::Ffmpeg, &["-c:v", "mpeg2video", "-q:v", "3", "-c:a", "mp2", "-f", "mpeg"]),
    f("3gp", "3gp", "3GP mobile video", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-crf", "28", "-c:a", "aac", "-ar", "44100", "-ac", "1", "-f", "3gp"]),
    f("ts", "ts", "MPEG transport stream", Kind::Video, Backend::Ffmpeg, &["-c:v", "libx264", "-crf", "23", "-c:a", "aac", "-f", "mpegts"]),
    // --- text ---
    f("txt", "txt", "Plain text", Kind::Text, Backend::Text, &[]),
    f("md", "md", "Markdown", Kind::Text, Backend::Text, &[]),
    f("html", "html", "HTML page", Kind::Text, Backend::Text, &[]),
    f("json", "json", "JSON", Kind::Text, Backend::Text, &[]),
    f("csv", "csv", "CSV table", Kind::Text, Backend::Text, &[]),
    f("tsv", "tsv", "Tab-separated table", Kind::Text, Backend::Text, &[]),
    f("srt", "srt", "SubRip subtitles", Kind::Text, Backend::Text, &[]),
    f("vtt", "vtt", "WebVTT subtitles", Kind::Text, Backend::Text, &[]),
    f("b64", "b64.txt", "Base64 text", Kind::Text, Backend::Text, &[]),
    f("hex", "hex.txt", "Hexadecimal dump", Kind::Text, Backend::Text, &[]),
];

/// Case-insensitive lookup; a leading dot and surrounding spaces are ignored.
pub fn find(id: &str) -> Option<&'static Format> {
    let want = id.trim().trim_start_matches('.').to_ascii_lowercase();
    FORMATS.iter().find(|x| x.id == want || x.ext == want)
}

pub fn is_image_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "jpe" | "jfif" | "bmp" | "webp" | "gif" | "tiff" | "tif" | "tga" | "ico" | "pnm" | "pbm" | "pgm" | "ppm" | "hdr" | "ff" | "dds" | "avif" | "heic" | "heif" | "exr" | "qoi" | "svgz")
}

pub fn is_video_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" | "flv" | "wmv" | "ogv" | "mpg" | "mpeg" | "3gp" | "ts" | "mts" | "m2ts" | "vob" | "asf" | "gif")
}

pub fn is_audio_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "mp3" | "wav" | "flac" | "ogg" | "oga" | "opus" | "m4a" | "aac" | "wma" | "aiff" | "aif" | "ac3" | "alac" | "amr" | "mka" | "mp2" | "mid" | "midi")
}

/// Lower-case extension of a path without the dot (empty when there is none).
pub fn ext_of(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

/// The kind of an input file guessed from its extension.
pub fn kind_of(path: &Path) -> Kind {
    let ext = ext_of(path);
    if is_image_ext(&ext) {
        Kind::Image
    } else if is_video_ext(&ext) {
        Kind::Video
    } else if is_audio_ext(&ext) {
        Kind::Audio
    } else {
        Kind::Text
    }
}

/// Output extension without the dot; composite extensions like `b64.txt` stay whole.
pub fn file_ext(format: &Format) -> &'static str {
    format.ext
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_has_many_formats_and_unique_ids_and_extensions() {
        assert!(FORMATS.len() >= 45, "only {} formats", FORMATS.len());
        let mut seen = std::collections::HashSet::new();
        for x in FORMATS {
            assert!(seen.insert(x.id), "duplicate id {}", x.id);
            let e = x.ext.to_ascii_lowercase();
            assert!(!e.is_empty() && !e.starts_with('.'));
        }
        for kind in [Kind::Image, Kind::Audio, Kind::Video, Kind::Text] {
            assert!(FORMATS.iter().filter(|x| x.kind == kind).count() >= 6, "{kind:?} is thin");
        }
    }

    #[test]
    fn ffmpeg_rows_carry_an_output_muxer() {
        for x in FORMATS.iter().filter(|x| x.backend == Backend::Ffmpeg) {
            assert!(x.args.windows(2).any(|w| w[0] == "-f"), "{} has no -f muxer", x.id);
        }
    }

    #[test]
    fn lookup_ignores_case_dots_and_whitespace() {
        assert_eq!(find(" .PNG ").unwrap().id, "png");
        assert_eq!(find("mp3").unwrap().kind, Kind::Audio);
        assert_eq!(find("srt").unwrap().kind, Kind::Text);
        assert!(find("nope").is_none());
        assert_eq!(kind_of(Path::new("C:/x/a.mp4")), Kind::Video);
        assert_eq!(kind_of(Path::new("a.b.MP3")), Kind::Audio);
        assert_eq!(kind_of(Path::new("a.unknownext")), Kind::Text);
    }
}
