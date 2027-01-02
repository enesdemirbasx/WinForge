//! Video editing as a pure ffmpeg argument builder: trim, crop, scale, rotate/flip, speed, audio, filters.
use crate::formats::{self, Backend, Kind};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VideoOps {
    /// Start of the kept range in seconds.
    pub trim_start: Option<f64>,
    /// End of the kept range in seconds.
    pub trim_end: Option<f64>,
    /// `(width, height, x, y)` crop window in source pixels.
    pub crop: Option<(u32, u32, u32, u32)>,
    pub scale_w: Option<u32>,
    pub scale_h: Option<u32>,
    /// 0.25..=4.0; 1.0 leaves the speed alone.
    pub speed: Option<f64>,
    /// Clockwise rotation in degrees: 0, 90, 180 or 270.
    pub rotate: Option<i32>,
    pub hflip: bool,
    pub vflip: bool,
    pub mute: bool,
    /// 0..=4.0 linear volume gain (1.0 = unchanged).
    pub volume: Option<f64>,
    /// Use this audio file instead of the source's audio track.
    pub replace_audio: Option<PathBuf>,
    /// Extra video filter chain (ffmpeg syntax) appended after the built-in filters.
    pub filter: Option<String>,
    /// Output format id from `formats::FORMATS` (empty = `mp4`).
    pub format: String,
}

impl VideoOps {
    pub fn format(&self) -> Result<&'static formats::Format, String> {
        let id = if self.format.trim().is_empty() { "mp4" } else { self.format.trim() };
        let f = formats::find(id).ok_or_else(|| format!("unknown output format: {id}"))?;
        if f.backend != Backend::Ffmpeg || f.kind == Kind::Text {
            return Err(format!("{} cannot be used as a video/audio output", f.label));
        }
        Ok(f)
    }
}

pub fn num(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" { "0".into() } else { s.to_string() }
}

/// `atempo` only accepts 0.5..=2.0 per instance, so larger/smaller factors are chained.
pub fn atempo_chain(speed: f64) -> Vec<String> {
    let mut out = Vec::new();
    let mut s = speed;
    while s > 2.0 {
        out.push("atempo=2".into());
        s /= 2.0;
    }
    while s < 0.5 {
        out.push("atempo=0.5".into());
        s /= 0.5;
    }
    if (s - 1.0).abs() > 1e-9 || out.is_empty() {
        out.push(format!("atempo={}", num(s)));
    }
    out
}

fn validate(ops: &VideoOps) -> Result<(), String> {
    if let (Some(a), Some(b)) = (ops.trim_start, ops.trim_end) {
        if !(a.is_finite() && b.is_finite() && a >= 0.0 && b > a) {
            return Err("trim end must be after the trim start".into());
        }
    }
    if let Some(a) = ops.trim_start
        && !(a.is_finite() && a >= 0.0)
    {
        return Err("trim start cannot be negative".into());
    }
    if let Some(b) = ops.trim_end
        && !(b.is_finite() && b > 0.0)
    {
        return Err("trim end must be above zero".into());
    }
    if let Some((w, h, _, _)) = ops.crop
        && (w == 0 || h == 0)
    {
        return Err("crop width and height must be above zero".into());
    }
    if ops.scale_w == Some(0) || ops.scale_h == Some(0) {
        return Err("scale must be above zero".into());
    }
    if ops.scale_w.is_some_and(|w| w > 16384) || ops.scale_h.is_some_and(|h| h > 16384) {
        return Err("scale is limited to 16384 pixels".into());
    }
    if let Some(s) = ops.speed
        && !(s.is_finite() && (0.25..=4.0).contains(&s))
    {
        return Err("speed must be between 0.25x and 4x".into());
    }
    if let Some(r) = ops.rotate
        && !matches!(r, 0 | 90 | 180 | 270)
    {
        return Err("rotation must be 0, 90, 180 or 270 degrees".into());
    }
    if let Some(v) = ops.volume
        && !(v.is_finite() && (0.0..=4.0).contains(&v))
    {
        return Err("volume must be between 0 and 4".into());
    }
    if let Some(f) = &ops.filter
        && f.trim().is_empty()
    {
        return Err("the extra filter is empty".into());
    }
    if let Some(p) = &ops.replace_audio
        && p.as_os_str().is_empty()
    {
        return Err("the replacement audio path is empty".into());
    }
    Ok(())
}

/// Video filter chain (`-vf`), empty when nothing applies.
pub fn video_filters(ops: &VideoOps) -> Vec<String> {
    let mut v = Vec::new();
    if let Some((w, h, x, y)) = ops.crop {
        v.push(format!("crop={w}:{h}:{x}:{y}"));
    }
    match (ops.scale_w, ops.scale_h) {
        (Some(w), Some(h)) => v.push(format!("scale={w}:{h}")),
        (Some(w), None) => v.push(format!("scale={w}:-2")),
        (None, Some(h)) => v.push(format!("scale=-2:{h}")),
        (None, None) => {}
    }
    match ops.rotate.unwrap_or(0) {
        90 => v.push("transpose=1".into()),
        270 => v.push("transpose=2".into()),
        180 => {
            v.push("hflip".into());
            v.push("vflip".into());
        }
        _ => {}
    }
    if ops.hflip && ops.rotate != Some(180) {
        v.push("hflip".into());
    }
    if ops.vflip && ops.rotate != Some(180) {
        v.push("vflip".into());
    }
    if let Some(s) = ops.speed
        && (s - 1.0).abs() > 1e-9
    {
        v.push(format!("setpts=PTS/{}", num(s)));
    }
    if let Some(extra) = &ops.filter {
        let e = extra.trim();
        if !e.is_empty() {
            v.push(e.to_string());
        }
    }
    v
}

/// Audio filter chain (`-af`), empty when nothing applies.
pub fn audio_filters(ops: &VideoOps) -> Vec<String> {
    if ops.mute || ops.replace_audio.is_some() {
        return Vec::new();
    }
    let mut v = Vec::new();
    if let Some(s) = ops.speed
        && (s - 1.0).abs() > 1e-9
    {
        v.extend(atempo_chain(s));
    }
    if let Some(vol) = ops.volume
        && (vol - 1.0).abs() > 1e-9
    {
        v.push(format!("volume={}", num(vol)));
    }
    v
}

/// Length of the output timeline (used for progress and to show the result).
pub fn duration_after(src_duration: f64, ops: &VideoOps) -> f64 {
    let start = ops.trim_start.unwrap_or(0.0).max(0.0);
    let end = ops.trim_end.map(|e| e.min(src_duration)).unwrap_or(src_duration);
    let len = (end - start).max(0.0);
    let speed = ops.speed.filter(|s| *s > 0.0).unwrap_or(1.0);
    len / speed
}

/// Full ffmpeg argument list for the edit, including `-progress pipe:1` for `ffmpeg::exec_progress`.
pub fn build_args(input: &Path, output: &Path, ops: &VideoOps) -> Result<Vec<OsString>, String> {
    validate(ops)?;
    let fmt = ops.format()?;
    let mut a: Vec<OsString> = Vec::new();
    macro_rules! push {
        ($s:expr) => {
            a.push(OsString::from($s))
        };
    }
    for s in ["-y", "-hide_banner", "-nostdin", "-nostats", "-progress", "pipe:1"] {
        push!(s);
    }
    if let Some(start) = ops.trim_start.filter(|v| *v > 0.0) {
        push!("-ss");
        push!(&num(start));
    }
    push!("-i");
    a.push(input.as_os_str().to_os_string());
    if let (Some(start), Some(end)) = (ops.trim_start.map(|v| v.max(0.0)), ops.trim_end) {
        if end > start {
            push!("-t");
            push!(&num(end - start));
        }
    } else if let Some(end) = ops.trim_end {
        push!("-t");
        push!(&num(end));
    }
    if let Some(audio) = &ops.replace_audio {
        push!("-i");
        a.push(audio.as_os_str().to_os_string());
        push!("-map");
        push!("0:v:0");
        push!("-map");
        push!("1:a:0");
        push!("-shortest");
    }
    let vf = video_filters(ops);
    if !vf.is_empty() {
        push!("-vf");
        push!(&vf.join(","));
    }
    if ops.mute {
        push!("-an");
    } else {
        let af = audio_filters(ops);
        if !af.is_empty() {
            push!("-af");
            push!(&af.join(","));
        }
    }
    for arg in fmt.args {
        push!(arg);
    }
    a.push(output.as_os_str().to_os_string());
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args_of(ops: &VideoOps) -> Vec<String> {
        build_args(Path::new("in.mp4"), Path::new("out.part"), ops).unwrap().into_iter().map(|s| s.to_string_lossy().into_owned()).collect()
    }

    fn opt_after(args: &[String], key: &str) -> Option<String> {
        args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).cloned()
    }

    #[test]
    fn plain_conversion_just_sets_the_muxer_and_progress() {
        let a = args_of(&VideoOps::default());
        assert_eq!(opt_after(&a, "-progress").as_deref(), Some("pipe:1"));
        assert_eq!(opt_after(&a, "-f").as_deref(), Some("mp4"));
        assert!(opt_after(&a, "-vf").is_none());
        assert!(a.contains(&"in.mp4".to_string()));
        assert_eq!(a.last().unwrap(), "out.part");
        let gif = args_of(&VideoOps { format: "gif".into(), ..Default::default() });
        assert_eq!(opt_after(&gif, "-f").as_deref(), Some("gif"));
    }

    #[test]
    fn trim_crop_scale_rotate_and_flip_build_filters() {
        let ops = VideoOps { trim_start: Some(2.5), trim_end: Some(7.0), crop: Some((640, 480, 10, 20)), scale_w: Some(320), scale_h: Some(240), rotate: Some(90), hflip: true, format: "mkv".into(), ..Default::default() };
        let a = args_of(&ops);
        let ss = a.iter().position(|x| x == "-ss").unwrap();
        let i = a.iter().position(|x| x == "-i").unwrap();
        assert!(ss < i, "-ss must come before -i for a fast input seek");
        assert_eq!(opt_after(&a, "-ss").as_deref(), Some("2.5"));
        assert_eq!(opt_after(&a, "-t").as_deref(), Some("4.5"));
        let vf = opt_after(&a, "-vf").unwrap();
        assert_eq!(vf, "crop=640:480:10:20,scale=320:240,transpose=1,hflip");
        assert_eq!(opt_after(&a, "-f").as_deref(), Some("matroska"));
        assert_eq!(duration_after(10.0, &ops), 4.5);

        let one_side = VideoOps { scale_h: Some(720), ..Default::default() };
        assert_eq!(opt_after(&args_of(&one_side), "-vf").as_deref(), Some("scale=-2:720"));
        let rot180 = VideoOps { rotate: Some(180), vflip: true, ..Default::default() };
        assert_eq!(opt_after(&args_of(&rot180), "-vf").as_deref(), Some("hflip,vflip"), "180 already flips both");
        let rot270 = VideoOps { rotate: Some(270), ..Default::default() };
        assert_eq!(opt_after(&args_of(&rot270), "-vf").as_deref(), Some("transpose=2"));
        let end_only = VideoOps { trim_end: Some(3.0), ..Default::default() };
        assert_eq!(opt_after(&args_of(&end_only), "-t").as_deref(), Some("3"));
        assert!(opt_after(&args_of(&end_only), "-ss").is_none());
    }

    #[test]
    fn speed_volume_mute_replace_and_extra_filter() {
        let fast = VideoOps { speed: Some(2.5), volume: Some(0.5), ..Default::default() };
        let a = args_of(&fast);
        assert_eq!(opt_after(&a, "-vf").as_deref(), Some("setpts=PTS/2.5"));
        assert_eq!(opt_after(&a, "-af").as_deref(), Some("atempo=2,atempo=1.25,volume=0.5"));
        assert_eq!(duration_after(10.0, &fast), 4.0);

        let slow = VideoOps { speed: Some(0.25), ..Default::default() };
        assert_eq!(opt_after(&args_of(&slow), "-vf").as_deref(), Some("setpts=PTS/0.25"));
        assert_eq!(opt_after(&args_of(&slow), "-af").as_deref(), Some("atempo=0.5,atempo=0.5"));
        assert_eq!(atempo_chain(1.0), vec!["atempo=1"]);

        let muted = VideoOps { mute: true, volume: Some(2.0), speed: Some(2.0), ..Default::default() };
        let a = args_of(&muted);
        assert!(a.contains(&"-an".to_string()));
        assert!(opt_after(&a, "-af").is_none());

        let rep = VideoOps { replace_audio: Some(PathBuf::from("music.mp3")), speed: Some(2.0), volume: Some(2.0), ..Default::default() };
        let a = args_of(&rep);
        let maps: Vec<(String, String)> = a.windows(2).filter(|w| w[0] == "-map").map(|w| (w[0].clone(), w[1].clone())).collect();
        assert_eq!(maps.len(), 2);
        assert!(a.contains(&"music.mp3".to_string()) && a.contains(&"-shortest".to_string()));
        assert!(opt_after(&a, "-af").is_none(), "replacement audio is not sped up or volume-adjusted");

        let extra = VideoOps { filter: Some(" eq=contrast=1.2 ".into()), speed: Some(1.5), ..Default::default() };
        assert_eq!(opt_after(&args_of(&extra), "-vf").as_deref(), Some("setpts=PTS/1.5,eq=contrast=1.2"));
    }

    #[test]
    fn bad_values_are_rejected() {
        let base = VideoOps::default;
        let bad = [
            VideoOps { trim_start: Some(5.0), trim_end: Some(3.0), ..base() },
            VideoOps { trim_start: Some(-1.0), ..base() },
            VideoOps { crop: Some((0, 10, 0, 0)), ..base() },
            VideoOps { scale_w: Some(0), ..base() },
            VideoOps { speed: Some(0.1), ..base() },
            VideoOps { speed: Some(10.0), ..base() },
            VideoOps { rotate: Some(45), ..base() },
            VideoOps { volume: Some(9.0), ..base() },
            VideoOps { filter: Some("  ".into()), ..base() },
            VideoOps { format: "txt".into(), ..base() },
            VideoOps { format: "png".into(), ..base() },
            VideoOps { format: "nope".into(), ..base() },
        ];
        for (i, ops) in bad.iter().enumerate() {
            assert!(build_args(Path::new("a"), Path::new("b"), ops).is_err(), "case {i} should fail");
        }
        assert!(VideoOps { format: "mp3".into(), ..base() }.format().is_ok(), "audio outputs are allowed for audio-only edits");
    }
}
