//! Painting of the updates panel (M4); state and clicks live in update_panel.rs.
use super::*;
use super::manage_words::word;
use super::update_panel::*;

pub(crate) unsafe fn paint_update_panel(ui: &Ui, w: f32, hover: Option<usize>) {
    let (d, sel, all) = update_boxes(w);
    let hot = |id: usize| hover == Some(id);
    let left = DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    let busy = BUSY.load(Relaxed);
    ui.round(d, 4.0, PANEL, BORDER);
    ui.shape([d[0], d[1], d[2], d[1] + 3.0], 0.0, argb(ACCENT, 255));
    let title = t!("Обновления WinForge", "WinForge Updates", ar: "تحديثات WinForge", ja: "WinForge の更新", pt: "Atualizações da WinForge", zh: "WinForge 更新", es: "Actualizaciones de WinForge", de: "WinForge-Updates", fr: "Mises à jour WinForge", tr: "WinForge Güncellemeleri", tw: "WinForge 更新", uk: "Оновлення WinForge", pl: "Aktualizacje WinForge");
    ui.text(title, [d[0] + 24.0, d[1] + 20.0, d[2] - 24.0, d[1] + 46.0], 16.0, 600, TEXT, left);
    let hint = t!("Обновляются только установленные компоненты. Выберите нужные или обновите всё.", "Only installed components are updated. Tick the ones you want or update all.", ar: "تُحدَّث المكونات المثبّتة فقط. حدّد ما تريد أو حدّث الكل.", ja: "更新されるのはインストール済みのコンポーネントだけです。対象を選ぶか、すべてを更新してください。", pt: "Só os componentes instalados são atualizados. Marque os desejados ou atualize tudo.", zh: "仅更新已安装的组件。勾选所需项或全部更新。", es: "Solo se actualizan los componentes instalados. Marca los que quieras o actualiza todo.", de: "Nur installierte Komponenten werden aktualisiert. Wähle die gewünschten aus oder aktualisiere alle.", fr: "Seuls les composants installés sont mis à jour. Cochez ceux que vous voulez ou tout mettre à jour.", tr: "Yalnızca yüklü bileşenler güncellenir. İstediklerinizi işaretleyin ya da tümünü güncelleyin.", tw: "僅更新已安裝的元件。勾選所需項目或全部更新。", uk: "Оновлюються лише встановлені компоненти. Позначте потрібні або оновіть усе.", pl: "Aktualizowane są tylko zainstalowane komponenty. Zaznacz wybrane lub zaktualizuj wszystko.");
    let (msg, ok) = MSG.lock().unwrap().clone();
    let (sub, fg) = if msg.is_empty() { (hint.to_string(), DIM) } else { (msg, if ok { LIT } else { rgb(255, 138, 128) }) };
    ui.text(&sub, [d[0] + 24.0, d[1] + 46.0, d[2] - 24.0, d[1] + 68.0], 12.0, 400, fg, left);
    if update::metered_connection() {
        let warn = t!("Лимитное подключение: загрузка обновлений расходует трафик", "Metered connection: downloading updates uses your data", ar: "اتصال محدود: تنزيل التحديثات يستهلك البيانات", ja: "従量制接続: 更新のダウンロードで通信量を使用します", pt: "Conexão limitada: baixar atualizações consome dados", zh: "按流量计费的连接：下载更新会消耗流量", es: "Conexión medida: descargar actualizaciones consume datos", de: "Getaktete Verbindung: Herunterladen verbraucht Datenvolumen", fr: "Connexion limitée : le téléchargement consomme des données", tr: "Ölçümlü bağlantı: güncelleme indirmek veri harcar", tw: "計量連線：下載更新會消耗流量", uk: "Лімітоване підключення: завантаження витрачає трафік", pl: "Połączenie z limitem: pobieranie zużywa dane");
        ui.text(warn, [d[0] + 24.0, d[1] + 70.0, d[2] - 24.0, d[1] + 88.0], 11.5, 500, rgb(255, 193, 7), left);
    }
    let check = t!("Проверить", "Check now", ar: "تحقق الآن", ja: "今すぐ確認", pt: "Verificar agora", zh: "立即检查", es: "Buscar ahora", de: "Jetzt prüfen", fr: "Vérifier", tr: "Şimdi denetle", tw: "立即檢查", uk: "Перевірити", pl: "Sprawdź teraz");
    chip(ui, check_box(w), check, hot(ID_MU_CHECK), false, busy);
    let latest = LATEST.lock().unwrap().clone();
    let (lt, lfg) = match &latest {
        Some(v) => (tf!("Последняя версия: {v}", "Latest version: {v}", ar: "أحدث إصدار: {v}", ja: "最新バージョン: {v}", pt: "Versão mais recente: {v}", zh: "最新版本：{v}", es: "Última versión: {v}", de: "Neueste Version: {v}", fr: "Dernière version : {v}", tr: "En son sürüm: {v}", tw: "最新版本：{v}", uk: "Остання версія: {v}", pl: "Najnowsza wersja: {v}"), LIT),
        None => (t!("Нажмите «Проверить», чтобы узнать о новой версии", "Press Check now to look for a newer version", ar: "اضغط «تحقق الآن» لمعرفة إن كان هناك إصدار أحدث", ja: "「今すぐ確認」を押して新しいバージョンを調べてください", pt: "Clique em Verificar agora para procurar uma versão mais recente", zh: "点击“立即检查”查找新版本", es: "Pulsa Buscar ahora para ver si hay una versión más reciente", de: "Klicke auf „Jetzt prüfen“, um nach einer neueren Version zu suchen", fr: "Cliquez sur Vérifier pour chercher une version plus récente", tr: "Yeni bir sürüm olup olmadığını görmek için Şimdi denetle'ye basın", tw: "按一下「立即檢查」以尋找新版本", uk: "Натисніть «Перевірити», щоб дізнатися про новішу версію", pl: "Kliknij Sprawdź teraz, aby sprawdzić nowszą wersję").to_string(), DIM),
    };
    ui.text(&lt, [d[0] + 156.0, d[1] + 92.0, d[2] - 24.0, d[1] + 118.0], 12.0, 500, lfg, left);
    let auto_on = i18n::install::autoupdate_enabled();
    let auto_lbl = if auto_on {
        t!("Автообновление: вкл", "Auto-update: on", ar: "التحديث التلقائي: مفعّل", ja: "自動更新: オン", pt: "Atualização automática: ativada", zh: "自动更新：开", es: "Actualización automática: activada", de: "Automatische Updates: an", fr: "Mise à jour auto : activée", tr: "Otomatik güncelleme: açık", tw: "自動更新：開啟", uk: "Автооновлення: увімк.", pl: "Automatyczne aktualizacje: wł.")
    } else {
        t!("Автообновление: выкл", "Auto-update: off", ar: "التحديث التلقائي: معطّل", ja: "自動更新: オフ", pt: "Atualização automática: desativada", zh: "自动更新：关", es: "Actualización automática: desactivada", de: "Automatische Updates: aus", fr: "Mise à jour auto : désactivée", tr: "Otomatik güncelleme: kapalı", tw: "自動更新：關閉", uk: "Автооновлення: вимк.", pl: "Automatyczne aktualizacje: wył.")
    };
    chip(ui, auto_box(w), auto_lbl, hot(ID_MU_AUTO), auto_on, busy);
    let notify_on = i18n::install::notify_only_enabled();
    let notify_lbl = if notify_on {
        t!("Только уведомлять: вкл", "Notify only: on", ar: "الإعلام فقط: مفعّل", ja: "通知のみ: オン", pt: "Só notificar: ativado", zh: "仅通知：开", es: "Solo avisar: activado", de: "Nur benachrichtigen: an", fr: "Notifier seulement : activé", tr: "Yalnız bildir: açık", tw: "僅通知：開啟", uk: "Лише сповіщати: увімк.", pl: "Tylko powiadamiaj: wł.")
    } else {
        t!("Только уведомлять: выкл", "Notify only: off", ar: "الإعلام فقط: معطّل", ja: "通知のみ: オフ", pt: "Só notificar: desativado", zh: "仅通知：关", es: "Solo avisar: desactivado", de: "Nur benachrichtigen: aus", fr: "Notifier seulement : désactivé", tr: "Yalnız bildir: kapalı", tw: "僅通知：關閉", uk: "Лише сповіщати: вимк.", pl: "Tylko powiadamiaj: wył.")
    };
    chip(ui, notify_box(w), notify_lbl, hot(ID_MU_NOTIFY), notify_on, busy);
    let dev = update::update_channel() == "developer";
    let chan_lbl = if dev {
        t!("Канал: разработчика", "Channel: developer", ar: "القناة: المطوّر", ja: "チャネル: 開発者", pt: "Canal: desenvolvedor", zh: "通道：开发人员", es: "Canal: desarrollador", de: "Kanal: Entwickler", fr: "Canal : développeur", tr: "Kanal: geliştirici", tw: "通道：開發人員", uk: "Канал: розробника", pl: "Kanał: deweloperski")
    } else {
        t!("Канал: стабильный", "Channel: stable", ar: "القناة: المستقرة", ja: "チャネル: 安定版", pt: "Canal: estável", zh: "通道：稳定版", es: "Canal: estable", de: "Kanal: stabil", fr: "Canal : stable", tr: "Kanal: kararlı", tw: "通道：穩定版", uk: "Канал: стабільний", pl: "Kanał: stabilny")
    };
    chip(ui, channel_box(w), chan_lbl, hot(ID_MU_CHANNEL), dev, busy);
    let inst_h = t!("Установленные компоненты", "Installed components", ar: "المكونات المثبّتة", ja: "インストール済みコンポーネント", pt: "Componentes instalados", zh: "已安装的组件", es: "Componentes instalados", de: "Installierte Komponenten", fr: "Composants installés", tr: "Yüklü bileşenler", tw: "已安裝的元件", uk: "Встановлені компоненти", pl: "Zainstalowane komponenty");
    let hist_h = t!("История обновлений", "Update history", ar: "سجل التحديثات", ja: "更新履歴", pt: "Histórico de atualizações", zh: "更新历史", es: "Historial de actualizaciones", de: "Update-Verlauf", fr: "Historique des mises à jour", tr: "Güncelleme geçmişi", tw: "更新紀錄", uk: "Історія оновлень", pl: "Historia aktualizacji");
    ui.text(inst_h, [d[0] + 24.0, d[1] + 162.0, d[0] + 320.0, d[1] + 182.0], 12.0, 600, LIT, left);
    ui.text(hist_h, [d[0] + 340.0, d[1] + 162.0, d[2] - 24.0, d[1] + 182.0], 12.0, 600, LIT, left);
    let inst = installed_rows();
    if inst.is_empty() {
        ui.text(t!("Компоненты не установлены", "No components are installed", ar: "لا توجد مكونات مثبّتة", ja: "インストール済みのコンポーネントはありません", pt: "Nenhum componente instalado", zh: "未安装任何组件", es: "No hay componentes instalados", de: "Keine Komponenten installiert", fr: "Aucun composant installé", tr: "Yüklü bileşen yok", tw: "尚未安裝任何元件", uk: "Компоненти не встановлено", pl: "Brak zainstalowanych komponentów"), [d[0] + 24.0, d[1] + 186.0, d[0] + 320.0, d[1] + 205.0], 12.0, 400, DIM, left);
    }
    let row_flags = DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    for (n, i) in &inst {
        let b = pick_row(w, *n);
        let on = UPD_PICK[*i].load(Relaxed);
        let cb = [b[0], b[1] + 1.0, b[0] + 17.0, b[1] + 18.0];
        ui.round(cb, 3.0, if on { ACCENT } else { rgb(48, 48, 50) }, if on { ACCENT } else { BORDER });
        if on {
            ui.text("\u{2713}", cb, 11.0, 700, rgb(16, 16, 16), DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        ui.text(PLUGINS[*i].title.get(), [b[0] + 26.0, b[1], b[2] - 90.0, b[3]], 12.0, 500, TEXT, left);
        ui.text(if enabled(*i) { word("installed") } else { word("disabled") }, [b[2] - 90.0, b[1], b[2], b[3]], 11.0, 400, DIM, row_flags);
    }
    let hist = UPD_HIST.lock().unwrap().clone();
    if hist.is_empty() {
        ui.text(t!("Обновлений ещё не было", "No updates yet", ar: "لم تُجرَ تحديثات بعد", ja: "まだ更新はありません", pt: "Nenhuma atualização ainda", zh: "尚无更新记录", es: "Todavía no hay actualizaciones", de: "Noch keine Updates", fr: "Aucune mise à jour pour l’instant", tr: "Henüz güncelleme yok", tw: "尚無更新紀錄", uk: "Оновлень ще не було", pl: "Jeszcze nie było aktualizacji"), [d[0] + 340.0, d[1] + 186.0, d[2] - 24.0, d[1] + 205.0], 12.0, 400, DIM, left);
    }
    for (k, e) in hist.iter().rev().take(H_SLOTS).enumerate() {
        let (x, y) = (d[0] + 340.0, hist_y(w, k));
        let state = if e.ok {
            t!("успешно", "ok", ar: "ناجح", ja: "成功", pt: "ok", zh: "成功", es: "correcto", de: "ok", fr: "réussi", tr: "başarılı", tw: "成功", uk: "успішно", pl: "ok")
        } else {
            t!("ошибка", "failed", ar: "فشل", ja: "失敗", pt: "falhou", zh: "失败", es: "falló", de: "fehlgeschlagen", fr: "échec", tr: "başarısız", tw: "失敗", uk: "помилка", pl: "błąd")
        };
        let ch = if e.channel == "developer" { "dev" } else { "stable" };
        let line = format!("{} · {} · {} · {}", update::format_time_local(e.ts), e.version, ch, state);
        ui.text(&line, [x, y, d[2] - 24.0, y + 18.0], 11.5, 600, if e.ok { TEXT } else { rgb(255, 138, 128) }, left);
        ui.text(&e.note, [x, y + 18.0, d[2] - 24.0, y + 36.0], 11.0, 400, DIM, left);
    }
    let done = t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Tamamlandı", tw: "完成", uk: "Готово", pl: "Gotowe");
    let sel_lbl = t!("Обновить выбранные", "Update selected", ar: "تحديث المحددة", ja: "選択を更新", pt: "Atualizar selecionados", zh: "更新所选", es: "Actualizar seleccionados", de: "Auswahl aktualisieren", fr: "Mettre à jour la sélection", tr: "Seçilenleri güncelle", tw: "更新所選項目", uk: "Оновити вибрані", pl: "Zaktualizuj wybrane");
    let all_lbl = t!("Обновить всё", "Update all", ar: "تحديث الكل", ja: "すべて更新", pt: "Atualizar tudo", zh: "全部更新", es: "Actualizar todo", de: "Alle aktualisieren", fr: "Tout mettre à jour", tr: "Tümünü güncelle", tw: "全部更新", uk: "Оновити все", pl: "Zaktualizuj wszystko");
    button(ui, done_box(w), done, 1, hot(ID_MU_BACK) && !busy);
    button(ui, sel, sel_lbl, if inst.iter().any(|&(_, i)| UPD_PICK[i].load(Relaxed)) && latest.is_some() && !busy { 1 } else { 3 }, hot(ID_MU_SEL) && !busy);
    button(ui, all, all_lbl, if latest.is_some() && !busy { 0 } else { 3 }, hot(ID_MU_ALL) && !busy);
}
