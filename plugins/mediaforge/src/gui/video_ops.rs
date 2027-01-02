//! Video editor logic: form reset, probing files, building VideoOps from controls and export.
use super::video::*;
use super::video_job;
use super::*;
use crate::m;
use crate::video::VideoOps;
use crate::{cli, ffmpeg};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::thread;

fn parse_f(s: &str, what: &str) -> Result<f64, String> {
    s.parse::<f64>().map_err(|_| format!("{what}: \"{s}\" is not a number"))
}

impl VideoPage {
    pub(super) fn h(&self, id: usize) -> HWND {
        at(self.hwnd, id)
    }

    pub(super) fn reset_form(&self) {
        set_text(self.h(V_START), "0");
        set_text(self.h(V_END), "");
        set_text(self.h(V_CROP), "");
        set_text(self.h(V_SPEED), "1");
        set_text(self.h(V_W), "");
        set_text(self.h(V_H), "");
        combo_set(self.h(V_ROT), 0);
        set_text(self.h(V_VOL), "1");
        set_text(self.h(V_AUDIO), "");
        set_checked(self.h(V_HF), false);
        set_checked(self.h(V_VF), false);
        set_checked(self.h(V_MUTE), false);
        set_text(self.h(V_FILTER), "");
        let fmts = out_fmts();
        let idx = fmts.iter().position(|x| x.id == "mp4").unwrap_or(0);
        combo_set(self.h(V_FMT), idx);
    }

    pub(super) fn open_path(&mut self, p: &Path) {
        if !ffmpeg::has_ffmpeg() {
            let msg = m!(
                "ffmpeg не найден. Установите ffmpeg и добавьте его в PATH.",
                "ffmpeg was not found. Install ffmpeg and add it to PATH.",
                tr: "ffmpeg bulunamadı. ffmpeg'i kurup PATH'e ekleyin.",
                tw: "找不到 ffmpeg。請安裝 ffmpeg 並將其加入 PATH。"
            );
            set_text(self.status, msg);
            error(self.hwnd, msg);
            return;
        }
        match ffmpeg::probe(p) {
            Ok(i) => {
                self.path = Some(p.to_path_buf());
                self.reset_form();
                let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let info = format!(
                    "{name} — {}×{}  {}  {:.1} fps  {}/{}",
                    i.width,
                    i.height,
                    ffmpeg::fmt_duration(i.duration),
                    i.fps,
                    if i.video.is_empty() { "-" } else { &i.video },
                    if i.audio.is_empty() { "-" } else { &i.audio }
                );
                set_text(self.info, &info);
                set_text(self.status, m!("Готово к редактированию", "Ready to edit", tr: "Düzenlemeye hazır", tw: "可以開始編輯"));
            }
            Err(e) => {
                set_text(self.status, m!("Ошибка", "Failed", tr: "Başarısız", tw: "失敗"));
                error(self.hwnd, &e);
            }
        }
    }

    pub(super) fn open_dialog(&mut self) {
        let filter = m!(
            "Медиа|*.mp4;*.mkv;*.mov;*.avi;*.webm;*.flv;*.wmv;*.m4v;*.mpg;*.mpeg;*.ts;*.3gp;*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma|Все файлы|*.*",
            "Media|*.mp4;*.mkv;*.mov;*.avi;*.webm;*.flv;*.wmv;*.m4v;*.mpg;*.mpeg;*.ts;*.3gp;*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma|All files|*.*",
            tr: "Medya|*.mp4;*.mkv;*.mov;*.avi;*.webm;*.flv;*.wmv;*.m4v;*.mpg;*.mpeg;*.ts;*.3gp;*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma|Tüm dosyalar|*.*",
            tw: "媒體|*.mp4;*.mkv;*.mov;*.avi;*.webm;*.flv;*.wmv;*.m4v;*.mpg;*.mpeg;*.ts;*.3gp;*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma|所有檔案|*.*"
        );
        let title = m!("Открыть видео или аудио", "Open video or audio", tr: "Video veya ses aç", tw: "開啟影片或音訊");
        if let Some(p) = open_file(self.hwnd, title, filter) {
            self.open_path(&p);
        }
    }

    pub(super) fn browse_audio(&mut self) {
        let filter = m!(
            "Аудио|*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma;*.opus|Все файлы|*.*",
            "Audio|*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma;*.opus|All files|*.*",
            tr: "Ses|*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma;*.opus|Tüm dosyalar|*.*",
            tw: "音訊|*.mp3;*.wav;*.flac;*.ogg;*.aac;*.m4a;*.wma;*.opus|所有檔案|*.*"
        );
        let title = m!("Выбрать аудиофайл", "Pick an audio file", tr: "Ses dosyası seç", tw: "選擇音訊檔案");
        if let Some(p) = open_file(self.hwnd, title, filter) {
            set_text(self.h(V_AUDIO), &p.to_string_lossy());
        }
    }

    pub(super) fn build_ops(&self) -> Result<VideoOps, String> {
        let txt = |id: usize| text(self.h(id)).trim().to_string();
        let mut ops = VideoOps::default();
        let s = txt(V_START);
        if !s.is_empty() {
            let v = parse_f(&s, "start")?;
            if v < 0.0 {
                return Err("start must be 0 or greater".into());
            }
            ops.trim_start = Some(v);
        }
        let e = txt(V_END);
        if !e.is_empty() {
            let v = parse_f(&e, "end")?;
            if let Some(st) = ops.trim_start {
                if v <= st {
                    return Err("end must be greater than start".into());
                }
            }
            if v <= 0.0 {
                return Err("end must be greater than 0".into());
            }
            ops.trim_end = Some(v);
        }
        let crop = txt(V_CROP);
        if !crop.is_empty() {
            let [cw, ch, cx, cy] = cli::parse_nums::<4>(&crop, "crop w:h:x:y")?;
            if cw == 0 || ch == 0 {
                return Err("crop width and height must be greater than 0".into());
            }
            ops.crop = Some((cw, ch, cx, cy));
        }
        let ws = txt(V_W);
        if !ws.is_empty() {
            let v = ws.parse::<u32>().map_err(|_| format!("width: \"{ws}\" is not a whole number"))?;
            if v == 0 {
                return Err("width must be greater than 0".into());
            }
            ops.scale_w = Some(v);
        }
        let hs = txt(V_H);
        if !hs.is_empty() {
            let v = hs.parse::<u32>().map_err(|_| format!("height: \"{hs}\" is not a whole number"))?;
            if v == 0 {
                return Err("height must be greater than 0".into());
            }
            ops.scale_h = Some(v);
        }
        let sps = txt(V_SPEED);
        let sp = if sps.is_empty() { 1.0 } else { parse_f(&sps, "speed")? };
        if (sp - 1.0).abs() > 1e-9 {
            if !(0.25..=4.0).contains(&sp) {
                return Err("speed must be between 0.25 and 4.0".into());
            }
            ops.speed = Some(sp);
        }
        ops.rotate = match combo_sel(self.h(V_ROT)).unwrap_or(0) {
            1 => Some(90),
            2 => Some(180),
            3 => Some(270),
            _ => None,
        };
        let vols = txt(V_VOL);
        let vol = if vols.is_empty() { 1.0 } else { parse_f(&vols, "volume")? };
        if (vol - 1.0).abs() > 1e-9 {
            if !(0.0..=4.0).contains(&vol) {
                return Err("volume must be between 0 and 4.0".into());
            }
            ops.volume = Some(vol);
        }
        let a = txt(V_AUDIO);
        if !a.is_empty() {
            let p = PathBuf::from(&a);
            if !p.is_file() {
                return Err(format!("audio file not found: {a}"));
            }
            ops.replace_audio = Some(p);
        }
        let fmts = out_fmts();
        ops.format = combo_sel(self.h(V_FMT)).and_then(|i| fmts.get(i)).map(|f| f.id.to_string()).unwrap_or_else(|| "mp4".into());
        let flt = txt(V_FILTER);
        if !flt.is_empty() {
            ops.filter = Some(flt);
        }
        ops.hflip = is_checked(self.h(V_HF));
        ops.vflip = is_checked(self.h(V_VF));
        ops.mute = is_checked(self.h(V_MUTE));
        Ok(ops)
    }

    pub(super) fn save_now(&mut self) {
        if self.busy {
            return;
        }
        let Some(path) = self.path.clone() else {
            error(self.hwnd, m!("Сначала откройте видео.", "Open a video first.", tr: "Önce bir video açın.", tw: "請先開啟影片。"));
            return;
        };
        let ops = match self.build_ops() {
            Ok(o) => o,
            Err(e) => {
                set_text(self.status, &e);
                error(self.hwnd, &e);
                return;
            }
        };
        self.busy = true;
        enable(self.h(V_SAVE), false);
        self.cancel.store(false, Ordering::SeqCst);
        set_text(self.status, m!("Обработка…", "Processing...", tr: "İşleniyor...", tw: "處理中…"));
        let hwnd_i = self.hwnd as isize;
        let cancel = self.cancel.clone();
        thread::spawn(move || video_job::run(hwnd_i as HWND, path, ops, cancel));
    }

    pub(super) fn cancel_now(&mut self) {
        if self.busy {
            self.cancel.store(true, Ordering::SeqCst);
            set_text(self.status, m!("Отмена…", "Cancelling...", tr: "İptal ediliyor...", tw: "正在取消…"));
        }
    }

    pub(super) fn finish(&mut self, lp: isize) {
        self.busy = false;
        enable(self.h(V_SAVE), true);
        progress_set(self.bar, 0);
        match take_done(lp) {
            Ok(s) => set_text(self.status, &s),
            Err(e) if e == "cancelled" => set_text(self.status, m!("Отменено", "Cancelled", tr: "İptal edildi", tw: "已取消")),
            Err(e) => {
                set_text(self.status, m!("Ошибка", "Failed", tr: "Başarısız", tw: "失敗"));
                error(self.hwnd, &e);
            }
        }
    }
}
