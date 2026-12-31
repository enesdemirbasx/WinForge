//! The cleaner's own window: one checkbox per item (safe and rebuild items ticked, "your choice" items unticked), the
//! note of the last clicked item, a live summary and two buttons. Nothing is deleted until the confirmation box is
//! answered with Yes, and then the very same `apply_items` runs as on the command line (quarantine, log, DISM/powercfg).
use super::*;
use std::{cmp::Reverse, collections::HashMap, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{COLOR_BTNFACE, DEFAULT_GUI_FONT, GetStockObject, UpdateWindow},
    System::{Console::FreeConsole, LibraryLoader::GetModuleHandleW, SystemServices::SS_NOPREFIX},
    UI::{Controls::BST_CHECKED, HiDpi::GetDpiForSystem, WindowsAndMessaging::*},
};

const ID_CLEAN: usize = 1;
const ID_CLOSE: usize = 2;
const ID_FIRST_ITEM: usize = 100;

struct State {
    items: Vec<Item>,
    drive: char,
    checks: Vec<HWND>,
    summary: HWND,
    note: HWND,
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

fn px(v: i32) -> i32 { v * unsafe { GetDpiForSystem() } as i32 / 96 }

/// Text of a checkbox row: label cut to a sensible length, then its size ("?" for the component store).
fn row_text(i: &Item) -> String {
    let size = if i.how == How::Components { "?".to_string() } else { human(i.bytes) };
    format!("{}  —  {size}", clip(&i.label, 72))
}

/// `s` cut to at most `max` characters, the cut marked with an ellipsis.
fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max { return s.to_string(); }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Safe and rebuild items start ticked; "your choice only" items never do.
fn default_selection(items: &[Item]) -> Vec<bool> { items.iter().map(|i| i.risk != Risk::Ask).collect() }

fn checked(items: &[Item], sel: &[bool]) -> (usize, u64) {
    let (mut n, mut bytes) = (0, 0u64);
    for (i, &s) in items.iter().zip(sel) { if s { n += 1; bytes += i.bytes; } }
    (n, bytes)
}

fn summary_text(items: &[Item], sel: &[bool]) -> String {
    let (n, bytes) = checked(items, sel);
    tf!("Выбрано: {} из {} ({})", "Selected: {} of {} ({})", ar: "المحدد: {} من {} ({})", ja: "選択: {} / {} ({})", pt: "Selecionados: {} de {} ({})", zh: "已选择：{} / {}（{}）", es: "Seleccionados: {} de {} ({})", de: "Ausgewählt: {} von {} ({})", fr: "Sélectionnés : {} sur {} ({})", tr: "Seçilen: {} / {} ({})", tw: "已選取：{} / {}（{}）", uk: "Вибрано: {} з {} ({})", pl: "Wybrano: {} z {} ({})", n, items.len(), human(bytes))
}

fn note_text(i: &Item) -> String { format!("{}: {}", clip(&i.label, 60), i.note) }

fn box_msg(owner: HWND, s: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(owner, wide(s).as_ptr(), wide(t!("Очистка диска WinForge", "WinForge Disk Cleaner", ar: "منظّف القرص WinForge", ja: "WinForge ディスク クリーンアップ", pt: "Limpeza de disco WinForge", zh: "WinForge 磁盘清理", es: "Limpiador de disco WinForge", de: "WinForge Datenträgerbereinigung", fr: "Nettoyage de disque WinForge", tr: "WinForge Disk Temizleyici", tw: "WinForge 磁碟清理", uk: "Очищення диска WinForge", pl: "WinForge Czyszczenie dysku")).as_ptr(), flags) }
}

fn set(h: HWND, s: &str) { unsafe { SetWindowTextW(h, wide(s).as_ptr()) }; }

unsafe fn state<'a>(hwnd: HWND) -> Option<&'a mut State> {
    let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    (p != 0).then(|| unsafe { &mut *(p as *mut State) })
}

fn refresh(st: &State) {
    let sel: Vec<bool> = st.checks.iter().map(|h| unsafe { SendMessageW(*h, BM_GETCHECK, 0, 0) } == BST_CHECKED as isize).collect();
    set(st.summary, &summary_text(&st.items, &sel));
}

fn on_clean(hwnd: HWND, st: &State) {
    let sel: Vec<bool> = st.checks.iter().map(|h| unsafe { SendMessageW(*h, BM_GETCHECK, 0, 0) } == BST_CHECKED as isize).collect();
    let (n, bytes) = checked(&st.items, &sel);
    if n == 0 {
        box_msg(hwnd, t!("Ничего не выбрано.", "Nothing is selected.", ar: "لم يُحدَّد شيء.", ja: "何も選択されていません。", pt: "Nada está selecionado.", zh: "未选择任何内容。", es: "No hay nada seleccionado.", de: "Es ist nichts ausgewählt.", fr: "Aucun élément n’est sélectionné.", tr: "Hiçbir öğe seçilmedi.", tw: "未選取任何項目。", uk: "Нічого не вибрано.", pl: "Nic nie zostało wybrane."), MB_OK | MB_ICONINFORMATION);
        return;
    }
    let ask = tf!("Удалить выбранное: {} ({} мест), около {}?\n\nПункты с пометкой о карантине можно вернуть в течение {} дней.", "Delete the selected items: {} ({} places), about {}?\n\nItems marked for quarantine can be restored for {} days.", ar: "حذف العناصر المحددة: {} ({} مواضع)، بنحو {}؟\n\nيمكن استعادة العناصر المعلّمة بالحجر خلال {} يومًا.", ja: "選択した {} 件 ({} か所、約 {}) を削除しますか?\n\n隔離対象の項目は {} 日以内なら復元できます。", pt: "Excluir os itens selecionados: {} ({} locais), cerca de {}?\n\nItens marcados para quarentena podem ser restaurados em {} dias.", zh: "删除所选项目：{} 项（{} 处），约 {}？\n\n标记为隔离的项目可在 {} 天内恢复。", es: "¿Eliminar los elementos seleccionados: {} ({} lugares), unos {}?\n\nLos elementos marcados para cuarentena se pueden restaurar durante {} días.", de: "Ausgewählte Elemente löschen: {} ({} Orte), etwa {}?\n\nZur Quarantäne markierte Elemente können {} Tage lang wiederhergestellt werden.", fr: "Supprimer les éléments sélectionnés : {} ({} emplacements), environ {} ?\n\nLes éléments mis en quarantaine peuvent être restaurés pendant {} jours.", tr: "Seçilen öğeler silinsin mi: {} ({} konum), yaklaşık {}?\n\nKarantinaya işaretli öğeler {} gün içinde geri yüklenebilir.", tw: "刪除所選項目：{}（{} 處），約 {}？\n\n標記為隔離的項目可在 {} 天內還原。", uk: "Видалити вибране: {} ({} місць), близько {}?\n\nПункти, позначені для карантину, можна відновити протягом {} днів.", pl: "Usunąć wybrane elementy: {} ({} miejsc), około {}?\n\nElementy oznaczone do kwarantanny można przywrócić w ciągu {} dni.", n, n, human(bytes), QUAR_DAYS);
    if box_msg(hwnd, &ask, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES { return; }
    let r = apply_items(&st.items, &sel, st.drive);
    let mut out = tf!("Освобождено: {}.\nВ карантине: {} (место вернётся через {} дней или после rs-du --purge).", "Freed: {}.\nIn quarantine: {} (the space returns in {} days or after rs-du --purge).", ar: "حُرّرت: {}.\nفي الحجر: {} (تعود المساحة بعد {} يومًا أو بعد rs-du --purge).", ja: "解放: {}。\n隔離中: {} ({} 日後、または rs-du --purge の後に容量が戻ります)。", pt: "Liberado: {}.\nEm quarentena: {} (o espaço volta em {} dias ou após rs-du --purge).", zh: "已释放：{}。\n隔离区中：{}（这部分空间将在 {} 天后或执行 rs-du --purge 后收回）。", es: "Liberado: {}.\nEn cuarentena: {} (el espacio vuelve en {} días o tras rs-du --purge).", de: "Freigegeben: {}.\nIn Quarantäne: {} (der Platz wird in {} Tagen oder nach rs-du --purge frei).", fr: "Espace libéré : {}.\nEn quarantaine : {} (l’espace sera récupéré dans {} jours ou après rs-du --purge).", tr: "Açılan alan: {}.\nKarantinada: {} (alan {} gün sonra veya rs-du --purge ile geri alınır).", tw: "已釋放：{}。\n隔離區中：{}（空間將於 {} 天後或執行 rs-du --purge 後釋出）。", uk: "Звільнено: {}.\nУ карантині: {} (місце повернеться через {} днів або після rs-du --purge).", pl: "Zwolniono: {}.\nW kwarantannie: {} (miejsce wróci za {} dni lub po rs-du --purge).", human(r.freed), human(r.held), QUAR_DAYS);
    for label in r.failed.iter().take(8) { out.push_str(&format!("\n{}", tf!("Не удалось убрать: {}", "Could not remove: {}", ar: "تعذّرت إزالة: {}", ja: "削除できませんでした: {}", pt: "não foi possível remover: {}", zh: "无法移除：{}", es: "no se pudo eliminar: {}", de: "konnte nicht entfernt werden: {}", fr: "impossible de supprimer : {}", tr: "kaldırılamadı: {}", tw: "無法移除：{}", uk: "не вдалося прибрати: {}", pl: "nie udało się usunąć: {}", label))); }
    for (left, label) in r.partial.iter().take(8) { out.push_str(&format!("\n{}", tf!("Осталось частично {}: {}", "Partly left {}: {}", ar: "بقي جزئيًا {}: {}", ja: "一部が残りました {}: {}", pt: "Restou parcialmente {}: {}", zh: "部分残留 {}：{}", es: "Quedó en parte {}: {}", de: "Teilweise übrig {}: {}", fr: "Partiellement conservé {} : {}", tr: "Kısmen kaldı {}: {}", tw: "部分殘留 {}：{}", uk: "Частково залишилося {}: {}", pl: "Częściowo pozostało {}: {}", left, label))); }
    box_msg(hwnd, &out, MB_OK | MB_ICONINFORMATION);
    unsafe { DestroyWindow(hwnd) };
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = wp & 0xffff;
            let Some(st) = (unsafe { state(hwnd) }) else { return 0 };
            match id {
                ID_CLEAN => on_clean(hwnd, st),
                ID_CLOSE => { unsafe { DestroyWindow(hwnd) }; }
                _ if id >= ID_FIRST_ITEM => {
                    let idx = id - ID_FIRST_ITEM;
                    if (wp >> 16) as u32 == BN_CLICKED && idx < st.items.len() { set(st.note, &note_text(&st.items[idx])); }
                    refresh(st);
                }
                _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
            }
            0
        }
        WM_DESTROY => {
            let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
            if p != 0 { unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0); drop(Box::from_raw(p as *mut State)) }; }
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// Opens the cleaner window for `drive` and returns when it is closed. Items are built exactly as for `--clean`.
pub fn open_gui(recs: &HashMap<u32, winforge_common::mft::Rec>, tot: &HashMap<u32, u64>, drive: char) {
    let mut items = build_items(recs, tot, drive);
    filter_items(&mut items, drive);
    items.sort_by_key(|i| (i.risk as u8, Reverse(i.bytes)));
    unsafe { FreeConsole() };
    let sel = default_selection(&items);
    let st = Box::new(State { checks: vec![], summary: null_mut(), note: null_mut(), drive, items });
    let stp = Box::into_raw(st);
    unsafe {
        let hinst = GetModuleHandleW(null());
        let cls = wide("RsDuCleaner");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc), hInstance: hinst, lpszClassName: cls.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW), hbrBackground: (COLOR_BTNFACE + 1) as usize as _,
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let (pad, n) = (px(12), (*stp).items.len() as i32);
        let fixed = px(28) + px(40) + px(24) + pad * 4 + px(30);
        let max_h = GetSystemMetrics(SM_CYSCREEN) - px(80);
        let row = px(26).min(((max_h - fixed) / n.max(1)).max(px(18)));
        let (w, h) = (px(640), (fixed + row * n).min(max_h + px(30)));
        let p = winforge_common::place::centered(w, h);
        let title = wide(t!("Очистка диска WinForge", "WinForge Disk Cleaner", ar: "منظّف القرص WinForge", ja: "WinForge ディスク クリーンアップ", pt: "Limpeza de disco WinForge", zh: "WinForge 磁盘清理", es: "Limpiador de disco WinForge", de: "WinForge Datenträgerbereinigung", fr: "Nettoyage de disque WinForge", tr: "WinForge Disk Temizleyici", tw: "WinForge 磁碟清理", uk: "Очищення диска WinForge", pl: "WinForge Czyszczenie dysku"));
        let hwnd = CreateWindowExW(WS_EX_APPWINDOW, cls.as_ptr(), title.as_ptr(), WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU, p.x, p.y, w, h, null_mut(), null_mut(), hinst, stp as _);
        if hwnd.is_null() { drop(Box::from_raw(stp)); return; }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, stp as isize);
        winforge_common::rtl::apply(hwnd as isize);
        let st = &mut *stp;
        let font = GetStockObject(DEFAULT_GUI_FONT);
        let add = |class: &str, text: &str, style: u32, x: i32, y: i32, cw: i32, ch: i32, id: usize| -> HWND {
            let h = CreateWindowExW(0, wide(class).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, cw, ch, hwnd, id as _, hinst, null());
            SendMessageW(h, WM_SETFONT, font as usize, 1);
            h
        };
        let head = t!("Отметьте, что удалить. Ничего не удаляется до подтверждения; файлы с пометкой о карантине можно вернуть 30 дней.", "Tick what to delete. Nothing is deleted before you confirm; items marked for quarantine can be restored for 30 days.", ar: "حدّد ما تريد حذفه. لا يُحذف شيء قبل التأكيد؛ يمكن استعادة العناصر المعلّمة بالحجر خلال 30 يومًا.", ja: "削除する項目にチェックを入れてください。確認するまで何も削除されません。隔離対象の項目は 30 日以内なら復元できます。", pt: "Marque o que excluir. Nada é excluído antes da confirmação; itens para quarentena podem ser restaurados por 30 dias.", zh: "勾选要删除的内容。确认之前不会删除任何内容；标记为隔离的项目可在 30 天内恢复。", es: "Marca lo que quieras eliminar. No se elimina nada hasta confirmar; lo marcado para cuarentena se puede restaurar durante 30 días.", de: "Wählen Sie aus, was gelöscht werden soll. Vor der Bestätigung wird nichts gelöscht; zur Quarantäne markierte Elemente sind 30 Tage lang wiederherstellbar.", fr: "Cochez ce qu’il faut supprimer. Rien n’est supprimé avant confirmation ; les éléments en quarantaine peuvent être restaurés pendant 30 jours.", tr: "Silinecekleri işaretle. Onaylamadan hiçbir şey silinmez; karantinaya işaretli öğeler 30 gün içinde geri yüklenebilir.", tw: "勾選要刪除的項目。確認之前不會刪除任何內容；標記為隔離的項目可在 30 天內還原。", uk: "Позначте, що видалити. До підтвердження нічого не видаляється; пункти для карантину можна відновити протягом 30 днів.", pl: "Zaznacz, co usunąć. Nic nie zostanie usunięte przed potwierdzeniem; elementy do kwarantanny można przywrócić przez 30 dni.");
        add("STATIC", head, SS_NOPREFIX, pad, pad, w - pad * 2, px(22), 0);
        let y0 = pad + px(28);
        for (i, it) in st.items.iter().enumerate() {
            let c = add("BUTTON", &row_text(it), WS_TABSTOP | BS_AUTOCHECKBOX as u32, pad + px(6), y0 + row * i as i32, w - pad * 3, row - px(2), ID_FIRST_ITEM + i);
            if sel[i] { SendMessageW(c, BM_SETCHECK, BST_CHECKED as usize, 0); }
            st.checks.push(c);
        }
        let y1 = y0 + row * n + pad / 2;
        st.note = add("STATIC", &st.items.first().map(note_text).unwrap_or_default(), SS_NOPREFIX, pad, y1, w - pad * 2, px(40), 0);
        st.summary = add("STATIC", &summary_text(&st.items, &sel), SS_NOPREFIX, pad, y1 + px(40), w - pad * 2, px(22), 0);
        let (bw, bh) = (px(120), px(28));
        let by = h - pad - bh - px(16);
        add("BUTTON", t!("Очистить", "Clean", ar: "تنظيف", ja: "クリーンアップ", pt: "Limpar", zh: "清理", es: "Limpiar", de: "Bereinigen", fr: "Nettoyer", tr: "Temizle", tw: "清理", uk: "Очистити", pl: "Wyczyść"), WS_TABSTOP | BS_DEFPUSHBUTTON as u32, w - pad - bw * 2 - pad, by, bw, bh, ID_CLEAN);
        add("BUTTON", t!("Закрыть", "Close", ar: "إغلاق", ja: "閉じる", pt: "Fechar", zh: "关闭", es: "Cerrar", de: "Schließen", fr: "Fermer", tr: "Kapat", tw: "關閉", uk: "Закрити", pl: "Zamknij"), WS_TABSTOP | BS_PUSHBUTTON as u32, w - pad - bw, by, bw, bh, ID_CLOSE);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(risk: Risk, how: How, bytes: u64, label: &str) -> Item {
        Item { risk, how, label: label.into(), note: "note", paths: vec![], bytes, min_age: Duration::ZERO }
    }

    #[test]
    fn only_safe_and_rebuild_items_start_ticked() {
        let v = [item(Risk::Safe, How::Wipe, 10, "a"), item(Risk::Rebuild, How::Wipe, 20, "b"), item(Risk::Ask, How::Quarantine, 30, "c")];
        assert_eq!(default_selection(&v), vec![true, true, false]);
        assert_eq!(checked(&v, &[true, true, false]), (2, 30));
    }

    #[test]
    fn the_summary_counts_what_is_ticked_and_skips_the_rest() {
        let v = [item(Risk::Safe, How::Wipe, 1024, "a"), item(Risk::Ask, How::Remove, 2048, "b")];
        assert!(summary_text(&v, &[true, false]).contains("1") && summary_text(&v, &[true, false]).contains("2"));
        assert_eq!(checked(&v, &[false, true]), (1, 2048));
    }

    #[test]
    fn long_labels_are_clipped_on_a_character_boundary() {
        assert_eq!(clip("abc", 3), "abc");
        assert_eq!(clip("abcdef", 4), "abc…");
        let s = clip("Şğüöçıııııııı", 6);
        assert_eq!(s.chars().count(), 6);
        assert!(s.ends_with('…'));
        let r = row_text(&item(Risk::Safe, How::Components, 0, "Обновления"));
        assert!(r.ends_with("—  ?"), "{r}");
    }
}
