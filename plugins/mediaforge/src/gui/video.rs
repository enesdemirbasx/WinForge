//! Video editor tab: open/probe, trim, crop/scale, rotate/flip, speed, audio, filters and export.
use super::controls::*;
use super::*;
use crate::formats::{self, Backend, Kind};
use crate::m;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub(super) const V_OPEN: usize = 1300;
pub(super) const V_SAVE: usize = 1301;
pub(super) const V_CANCEL: usize = 1302;
const V_BAR: usize = 1303;
const V_INFO: usize = 1305;
pub(super) const V_START: usize = 1310;
pub(super) const V_END: usize = 1311;
pub(super) const V_CROP: usize = 1312;
pub(super) const V_SPEED: usize = 1313;
pub(super) const V_W: usize = 1314;
pub(super) const V_H: usize = 1315;
pub(super) const V_ROT: usize = 1316;
pub(super) const V_VOL: usize = 1317;
pub(super) const V_AUDIO: usize = 1318;
pub(super) const V_BROWSE: usize = 1319;
pub(super) const V_FMT: usize = 1320;
pub(super) const V_HF: usize = 1321;
pub(super) const V_VF: usize = 1322;
pub(super) const V_MUTE: usize = 1323;
pub(super) const V_FILTER: usize = 1324;
const S_START: usize = 1330;
const S_END: usize = 1331;
const S_CROP: usize = 1332;
const S_SPEED: usize = 1333;
const S_W: usize = 1334;
const S_H: usize = 1335;
const S_ROT: usize = 1336;
const S_VOL: usize = 1337;
const S_AUDIO: usize = 1338;
const S_FMT: usize = 1339;
const S_FILTER: usize = 1340;

fn nil() -> HWND {
    std::ptr::null_mut()
}

pub(super) fn out_fmts() -> Vec<&'static formats::Format> {
    formats::FORMATS.iter().filter(|f| f.backend == Backend::Ffmpeg && matches!(f.kind, Kind::Video | Kind::Audio)).collect()
}

pub struct VideoPage {
    pub(super) hwnd: HWND,
    pub(super) bar: HWND,
    pub(super) status: HWND,
    pub(super) info: HWND,
    pub(super) path: Option<PathBuf>,
    pub(super) busy: bool,
    pub(super) cancel: Arc<AtomicBool>,
}

impl VideoPage {
    pub fn new() -> Self {
        let n = nil;
        Self { hwnd: n(), bar: n(), status: n(), info: n(), path: None, busy: false, cancel: Arc::new(AtomicBool::new(false)) }
    }
}

impl Page for VideoPage {
    fn create(&mut self, h: HWND) {
        self.hwnd = h;
        let m0 = px(12);
        let mut x = m0;
        let mut tb = |text: &str, id: usize, def: bool| {
            let b = button(h, text, def, id);
            place(b, x, m0, px(96), px(28));
            x += px(102);
            b
        };
        tb(m!("Открыть...", "Open...", tr: "Aç...", tw: "開啟…"), V_OPEN, false);
        tb(m!("Сохранить", "Save", tr: "Kaydet", tw: "儲存"), V_SAVE, true);
        tb(m!("Отмена", "Cancel", tr: "İptal", tw: "取消"), V_CANCEL, false);
        self.info = ctl(h, "STATIC", "", 0, 0, V_INFO);
        ctl(h, "STATIC", m!("Начало (с)", "Start (s)", tr: "Başlangıç (sn)", tw: "開始（秒）"), 0, 0, S_START);
        edit(h, "0", V_START);
        ctl(h, "STATIC", m!("Конец (с)", "End (s)", tr: "Bitiş (sn)", tw: "結束（秒）"), 0, 0, S_END);
        edit(h, "", V_END);
        ctl(h, "STATIC", m!("Скорость", "Speed", tr: "Hız", tw: "速度"), 0, 0, S_SPEED);
        edit(h, "1", V_SPEED);
        ctl(h, "STATIC", m!("Ширина (px)", "Width (px)", tr: "Genişlik (px)", tw: "寬度（px）"), 0, 0, S_W);
        edit(h, "", V_W);
        ctl(h, "STATIC", m!("Высота (px)", "Height (px)", tr: "Yükseklik (px)", tw: "高度（px）"), 0, 0, S_H);
        edit(h, "", V_H);
        ctl(h, "STATIC", m!("Поворот", "Rotate", tr: "Döndür", tw: "旋轉"), 0, 0, S_ROT);
        combo(h, V_ROT, &["0°", "90°", "180°", "270°"]);
        ctl(h, "STATIC", m!("Обрезка w:h:x:y", "Crop w:h:x:y", tr: "Kırpma w:h:x:y", tw: "裁切 w:h:x:y"), 0, 0, S_CROP);
        edit(h, "", V_CROP);
        ctl(h, "STATIC", m!("Громкость", "Volume", tr: "Ses seviyesi", tw: "音量"), 0, 0, S_VOL);
        edit(h, "1", V_VOL);
        ctl(h, "STATIC", m!("Формат", "Format", tr: "Biçim", tw: "格式"), 0, 0, S_FMT);
        let fmts = out_fmts();
        let items: Vec<String> = fmts.iter().map(|f| format!("{} — {}", f.id, f.label)).collect();
        let refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
        let c = combo(h, V_FMT, &refs);
        if let Some(i) = fmts.iter().position(|x| x.id == "mp4") {
            combo_set(c, i);
        }
        ctl(h, "STATIC", m!("Звуковая дорожка", "Audio file", tr: "Ses dosyası", tw: "音訊檔案"), 0, 0, S_AUDIO);
        edit(h, "", V_AUDIO);
        button(h, m!("Обзор...", "Browse...", tr: "Gözat...", tw: "瀏覽…"), false, V_BROWSE);
        checkbox(h, m!("Отразить Г", "Flip H", tr: "Ayna Y", tw: "水平翻轉"), V_HF);
        checkbox(h, m!("Отразить В", "Flip V", tr: "Ayna X", tw: "垂直翻轉"), V_VF);
        checkbox(h, m!("Без звука", "Mute", tr: "Sessiz", tw: "靜音"), V_MUTE);
        ctl(h, "STATIC", m!("Доп. фильтр (ffmpeg)", "Extra filter (ffmpeg)", tr: "Ekstra filtre (ffmpeg)", tw: "額外濾鏡（ffmpeg）"), 0, 0, S_FILTER);
        edit(h, "", V_FILTER);
        self.bar = progress(h, V_BAR);
        self.status = label(h, "");
    }

    fn layout(&mut self, w: i32, h: i32) {
        let m = px(12);
        let status_y = h - m - px(20);
        let bar_y = status_y - px(6) - px(16);
        let top = m + px(28) + px(8);
        let pw = px(286);
        let rx = w - m - pw;
        let cw = px(90);
        let gap = px(8);
        let c1 = rx + cw + gap;
        let c2 = c1 + cw + gap;
        place(self.info, px(12) + px(308), px(12) + px(6), (w - 2 * px(12) - px(308)).max(px(80)), px(20));
        place(self.bar, m, bar_y, (w - 2 * m).max(px(80)), px(16));
        place(self.status, m, status_y, w - 2 * m, px(20));
        let mut y = top;
        place(at(self.hwnd, S_START), rx, y, cw, px(16));
        place(at(self.hwnd, S_END), c1, y, cw, px(16));
        place(at(self.hwnd, S_SPEED), c2, y, cw, px(16));
        place(at(self.hwnd, V_START), rx, y + px(17), cw, px(22));
        place(at(self.hwnd, V_END), c1, y + px(17), cw, px(22));
        place(at(self.hwnd, V_SPEED), c2, y + px(17), cw, px(22));
        y += px(44);
        place(at(self.hwnd, S_W), rx, y, cw, px(16));
        place(at(self.hwnd, S_H), c1, y, cw, px(16));
        place(at(self.hwnd, S_ROT), c2, y, cw, px(16));
        place(at(self.hwnd, V_W), rx, y + px(17), cw, px(22));
        place(at(self.hwnd, V_H), c1, y + px(17), cw, px(22));
        place(at(self.hwnd, V_ROT), c2, y + px(17), cw, px(140));
        y += px(44);
        place(at(self.hwnd, S_CROP), rx, y, pw, px(16));
        place(at(self.hwnd, V_CROP), rx, y + px(17), pw, px(22));
        y += px(44);
        place(at(self.hwnd, S_VOL), rx, y, cw, px(16));
        place(at(self.hwnd, V_VOL), rx, y + px(17), cw, px(22));
        place(at(self.hwnd, S_FMT), c1, y, pw - cw - gap, px(16));
        place(at(self.hwnd, V_FMT), c1, y + px(17), pw - cw - gap, px(140));
        y += px(44);
        place(at(self.hwnd, S_AUDIO), rx, y, pw, px(16));
        place(at(self.hwnd, V_AUDIO), rx, y + px(17), pw - px(88), px(22));
        place(at(self.hwnd, V_BROWSE), rx + pw - px(82), y + px(17), px(82), px(22));
        y += px(44);
        place(at(self.hwnd, V_HF), rx, y + px(4), px(96), px(20));
        place(at(self.hwnd, V_VF), rx + px(104), y + px(4), px(96), px(20));
        place(at(self.hwnd, V_MUTE), rx + px(208), y + px(4), pw - px(208), px(20));
        y += px(28);
        place(at(self.hwnd, S_FILTER), rx, y, pw, px(16));
        place(at(self.hwnd, V_FILTER), rx, y + px(17), pw, px(22));
    }

    fn command(&mut self, id: usize, code: u16) {
        if code != BN_CLICKED as u16 {
            return;
        }
        match id {
            V_OPEN => self.open_dialog(),
            V_SAVE => self.save_now(),
            V_CANCEL => self.cancel_now(),
            V_BROWSE => self.browse_audio(),
            _ => {}
        }
    }

    fn thread_msg(&mut self, msg: u32, wp: usize, lp: isize) {
        if msg == WM_JOB_PROGRESS {
            progress_set(self.bar, wp);
        } else if msg == WM_JOB_DONE {
            self.finish(lp);
        }
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(p) = files.first() {
            self.open_path(p);
        }
    }
}
