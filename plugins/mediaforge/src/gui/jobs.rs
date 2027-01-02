//! Job history tab: lists past conversions/edits from the persistent history file.
use super::controls::*;
use super::*;
use crate::jobs;
use crate::m;

const J_LIST: usize = 1400;
const J_REFRESH: usize = 1401;
const J_CLEAR: usize = 1402;

fn nil() -> HWND {
    std::ptr::null_mut()
}

pub struct JobsPage {
    hwnd: HWND,
    list: HWND,
    status: HWND,
}

impl JobsPage {
    pub fn new() -> Self {
        let n = nil;
        Self { hwnd: n(), list: n(), status: n() }
    }

    fn reload(&self) {
        list_clear(self.list);
        let entries = jobs::load();
        for e in &entries {
            list_add(self.list, &jobs::format_entry(e));
        }
        let n = entries.len();
        let s = format!("{n} {}", m!("записей", "entries", tr: "kayıt", tw: "筆記錄"));
        set_text(self.status, &s);
    }
}

impl Page for JobsPage {
    fn create(&mut self, h: HWND) {
        self.hwnd = h;
        let m0 = px(12);
        place(button(h, m!("Обновить", "Refresh", tr: "Yenile", tw: "重新整理"), false, J_REFRESH), m0, m0, px(110), px(28));
        place(button(h, m!("Очистить историю", "Clear history", tr: "Geçmişi temizle", tw: "清除記錄"), false, J_CLEAR), m0 + px(118), m0, px(150), px(28));
        self.list = listbox(h, J_LIST, LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32 | WS_HSCROLL);
        self.status = label(h, "");
    }

    fn layout(&mut self, w: i32, h: i32) {
        let m = px(12);
        let top = m + px(28) + px(8);
        let status_y = h - m - px(20);
        place(self.list, m, top, (w - 2 * m).max(px(80)), (status_y - px(6) - top).max(px(60)));
        place(self.status, m, status_y, w - 2 * m, px(20));
    }

    fn command(&mut self, id: usize, code: u16) {
        if code != BN_CLICKED as u16 {
            return;
        }
        match id {
            J_REFRESH => self.reload(),
            J_CLEAR => {
                jobs::clear();
                self.reload();
            }
            _ => {}
        }
    }

    fn activate(&mut self) {
        self.reload();
    }
}
