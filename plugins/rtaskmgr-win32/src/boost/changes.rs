//! Строки файла отмены группы debloat: что именно изменилось (службы, значения реестра, задачи).
//! Показываются в подсказке строки; отмена — выключить тот же переключатель.
use super::Id;
use std::fs;

fn label(line: &str) -> Option<String> {
    if line.contains('\0') {
        return None;
    }
    let f: Vec<&str> = line.split('|').collect();
    Some(match f.as_slice() {
        ["svc", name, mode] if !name.trim().is_empty() => tf!("служба {0} (прежний запуск: {1})", "service {0} (was {1})", ar: "الخدمة {0} (كان {1})", ja: "サービス {0}（以前: {1}）", pt: "serviço {0} (era {1})", zh: "服务 {0}（原为 {1}）", es: "servicio {0} (era {1})", de: "Dienst {0} (war {1})", fr: "service {0} (était {1})", tr: "hizmet {0} (önceki: {1})", tw: "服務 {0}（原為 {1}）", uk: "служба {0} (було {1})", pl: "usługa {0} (było {1})", name, mode),
        ["reg", key, value, prev] if !value.trim().is_empty() => tf!("реестр {0}\\{1} = {2}", "registry {0}\\{1} = {2}", ar: "السجل {0}\\{1} = {2}", ja: "レジストリ {0}\\{1} = {2}", pt: "registro {0}\\{1} = {2}", zh: "注册表 {0}\\{1} = {2}", es: "registro {0}\\{1} = {2}", de: "Registry {0}\\{1} = {2}", fr: "registre {0}\\{1} = {2}", tr: "kayıt defteri {0}\\{1} = {2}", tw: "登錄 {0}\\{1} = {2}", uk: "реєстр {0}\\{1} = {2}", pl: "rejestr {0}\\{1} = {2}", key, value, prev),
        ["task", name] | ["newtask", name] if !name.trim().is_empty() => tf!("задача {0}", "task {0}", ar: "المهمة {0}", ja: "タスク {0}", pt: "tarefa {0}", zh: "任务 {0}", es: "tarea {0}", de: "Aufgabe {0}", fr: "tâche {0}", tr: "görev {0}", tw: "工作 {0}", uk: "завдання {0}", pl: "zadanie {0}", name),
        ["mpx", kind, value] if !value.trim().is_empty() => tf!("исключение Defender {0}: {1}", "Defender exclusion {0}: {1}", ar: "استثناء Defender {0}: {1}", ja: "Defender 除外 {0}: {1}", pt: "exclusão do Defender {0}: {1}", zh: "Defender 排除项 {0}：{1}", es: "exclusión de Defender {0}: {1}", de: "Defender-Ausnahme {0}: {1}", fr: "exclusion Defender {0} : {1}", tr: "Defender istisnası {0}: {1}", tw: "Defender 排除項目 {0}：{1}", uk: "виключення Defender {0}: {1}", pl: "wyjątek Defendera {0}: {1}", kind, value),
        ["hosts", "block"] => t!("файл hosts: блокировка рекламных доменов", "hosts file: ad domains blocked", ar: "ملف hosts: حظر نطاقات الإعلانات", ja: "hosts ファイル: 広告ドメインをブロック", pt: "arquivo hosts: domínios de anúncios bloqueados", zh: "hosts 文件：拦截广告域名", es: "archivo hosts: dominios de anuncios bloqueados", de: "hosts-Datei: Werbe-Domains gesperrt", fr: "fichier hosts : domaines publicitaires bloqués", tr: "hosts dosyası: reklam alan adları engellendi", tw: "hosts 檔案：封鎖廣告網域", uk: "файл hosts: заблоковано рекламні домени", pl: "plik hosts: zablokowane domeny reklamowe").to_string(),
        _ => return None,
    })
}

/// Разобранные записи файла отмены группы (не больше 60 строк).
pub(super) fn entries_for(group: &str) -> Vec<String> {
    let path = super::program_data().join("winforge-debloat").join(format!("undo-{group}.txt"));
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    text.lines().filter_map(label).take(60).collect()
}

pub(super) fn heading() -> &'static str {
    t!("Изменено (выключение вернёт прежние значения):", "Changed (switching off restores the previous values):", ar: "تم التغيير (الإيقاف يستعيد القيم السابقة):", ja: "変更内容 (オフにすると元に戻ります):", pt: "Alterado (desligar restaura os valores anteriores):", zh: "已更改（关闭后将恢复原值）：", es: "Cambiado (desactivar restaura los valores anteriores):", de: "Geändert (Ausschalten stellt die früheren Werte wieder her):", fr: "Modifié (désactiver rétablit les valeurs précédentes) :", tr: "Değiştirilenler (kapatmak önceki değerleri geri yükler):", tw: "已變更（關閉後將恢復原值）：", uk: "Змінено (вимкнення поверне попередні значення):", pl: "Zmieniono (wyłączenie przywróci poprzednie wartości):")
}

/// Подсказка строки: описание; если группа debloat включена — что именно она изменила.
pub fn tip(id: Id) -> String {
    let desc = id.desc();
    let Some(entries) = id.debloat_group().map(entries_for).filter(|e| !e.is_empty()) else { return desc.to_string() };
    format!("{desc}

{}
• {}", heading(), entries.join("
• "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_undo_entries_of_each_kind() {
        let svc = label("svc|DiagTrack|demand").unwrap();
        assert!(svc.contains("DiagTrack") && svc.contains("demand"));
        let reg = label("reg|HKLM\\SOFTWARE\\X|Value|1").unwrap();
        assert!(reg.contains("HKLM\\SOFTWARE\\X\\Value") && reg.contains("= 1"));
        assert!(label("task|\\Microsoft\\Windows\\X").unwrap().contains("\\Microsoft\\Windows\\X"));
        assert!(label("newtask|\\WinForge\\Upd").unwrap().contains("\\WinForge\\Upd"));
        assert!(label("mpx|path|C:\\cargo").unwrap().contains("C:\\cargo"));
        assert!(!label("hosts|block").unwrap().is_empty());
        assert!(label("garbage").is_none());
        assert!(label("svc|DiagTrack|demand\0").is_none());
    }
}
