//! Строки раздела «Удаление приложений» в центре производительности.
use super::meta::{Risk, risk_text};
use super::purge::{self, Item, Kind, State};
use crate::data::Data;
use crate::model::Row;

fn mk(key: String, cells: [String; 5], tip: &str) -> Row {
    Row { key, cells: cells.to_vec(), sortv: vec![f64::NAN; 5], heat: vec![None; 5], tip: tip.to_string(), ..Default::default() }
}

fn clip(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

fn kind_desc(k: Kind) -> &'static str {
    match k {
        Kind::Installed => t!("Установленное приложение Магазина", "Installed Store app", ar: "تطبيق متجر مثبَّت", ja: "インストール済みのストア アプリ", pt: "Aplicativo da Store instalado", zh: "已安装的应用商店应用", es: "Aplicación de la Tienda instalada", de: "Installierte Store-App", fr: "Application Store installée", tr: "Yüklü Mağaza uygulaması", tw: "已安裝的商店應用程式", uk: "Встановлений застосунок Магазину", pl: "Zainstalowana aplikacja ze Sklepu"),
        Kind::Provisioned => t!("Подготовленное приложение Магазина (для всех пользователей)", "Provisioned Store app (all users)", ar: "تطبيق متجر مُهيَّأ (لكل المستخدمين)", ja: "プロビジョニング済みストア アプリ (全ユーザー)", pt: "Aplicativo da Store provisionado (todos os usuários)", zh: "预置的应用商店应用（所有用户）", es: "Aplicación de la Tienda aprovisionada (todos los usuarios)", de: "Bereitgestellte Store-App (alle Benutzer)", fr: "Application Store provisionnée (tous les utilisateurs)", tr: "Sağlanan Mağaza uygulaması (tüm kullanıcılar)", tw: "預置的商店應用程式（所有使用者）", uk: "Підготовлений застосунок Магазину (усі користувачі)", pl: "Udostępniona aplikacja ze Sklepu (wszyscy użytkownicy)"),
        Kind::Both => t!("Установленное и подготовленное приложение Магазина", "Installed and provisioned Store app", ar: "تطبيق متجر مثبَّت ومُهيَّأ", ja: "インストール済みかつプロビジョニング済みのストア アプリ", pt: "Aplicativo da Store instalado e provisionado", zh: "已安装且预置的应用商店应用", es: "Aplicación de la Tienda instalada y aprovisionada", de: "Installierte und bereitgestellte Store-App", fr: "Application Store installée et provisionnée", tr: "Yüklü ve sağlanan Mağaza uygulaması", tw: "已安裝且預置的商店應用程式", uk: "Встановлений і підготовлений застосунок Магазину", pl: "Zainstalowana i udostępniona aplikacja ze Sklepu"),
        Kind::Task => t!("Задача планировщика телеметрии", "Telemetry scheduled task", ar: "مهمة مجدولة للقياس", ja: "テレメトリのスケジュール タスク", pt: "Tarefa agendada de telemetria", zh: "遥测计划任务", es: "Tarea programada de telemetría", de: "Geplante Telemetrie-Aufgabe", fr: "Tâche planifiée de télémétrie", tr: "Telemetri zamanlanmış görevi", tw: "遙測排程工作", uk: "Заплановане завдання телеметрії", pl: "Zaplanowane zadanie telemetrii"),
        Kind::OneDrive => t!("Программа установки OneDrive", "OneDrive setup", ar: "برنامج تثبيت OneDrive", ja: "OneDrive セットアップ", pt: "Instalador do OneDrive", zh: "OneDrive 安装程序", es: "Instalador de OneDrive", de: "OneDrive-Setup", fr: "Programme d’installation de OneDrive", tr: "OneDrive kurulum programı", tw: "OneDrive 安裝程式", uk: "Програма встановлення OneDrive", pl: "Instalator OneDrive"),
        Kind::Edge => t!("Программа установки Microsoft Edge", "Microsoft Edge setup", ar: "برنامج تثبيت Microsoft Edge", ja: "Microsoft Edge セットアップ", pt: "Instalador do Microsoft Edge", zh: "Microsoft Edge 安装程序", es: "Instalador de Microsoft Edge", de: "Microsoft-Edge-Setup", fr: "Programme d’installation de Microsoft Edge", tr: "Microsoft Edge kurulum programı", tw: "Microsoft Edge 安裝程式", uk: "Програма встановлення Microsoft Edge", pl: "Instalator Microsoft Edge"),
    }
}

fn in_use_note() -> &'static str {
    t!(
        " · используется ежедневно — удаляется только при явной отметке",
        " · used every day — removed only if ticked",
        ar: " · يُستخدم يوميًا — يُزال فقط عند تعليمه صراحةً",
        ja: " · 日常的に使用中 — 明示的にチェックした場合のみ削除",
        pt: " · usado todos os dias — removido apenas se marcado",
        zh: " · 日常使用 — 仅在明确勾选时移除",
        es: " · se usa a diario: se quita solo si se marca",
        de: " · täglich in Gebrauch – wird nur bei ausdrücklicher Markierung entfernt",
        fr: " · utilisé tous les jours — supprimé uniquement s’il est coché",
        tr: " · her gün kullanılıyor — yalnızca açıkça işaretlenirse kaldırılır",
        tw: " · 日常使用 — 僅在明確勾選時移除",
        uk: " · використовується щодня — видаляється лише за явної позначки",
        pl: " · używane codziennie — usuwane tylko po wyraźnym zaznaczeniu"
    )
}

fn item_row(it: &Item, st: &State) -> Row {
    let sel = if st.sel.contains(&it.key) {
        t!("Выбрано", "Selected", ar: "محدَّد", ja: "選択済み", pt: "Selecionado", zh: "已选择", es: "Seleccionado", de: "Ausgewählt", fr: "Sélectionné", tr: "Seçildi", tw: "已選取", uk: "Вибрано", pl: "Wybrano")
    } else {
        t!("Не выбрано", "Not selected", ar: "غير محدَّد", ja: "未選択", pt: "Não selecionado", zh: "未选择", es: "No seleccionado", de: "Nicht ausgewählt", fr: "Non sélectionné", tr: "Seçilmedi", tw: "未選取", uk: "Не вибрано", pl: "Nie wybrano")
    };
    let mut desc = kind_desc(it.kind).to_string();
    if it.in_use {
        desc.push_str(in_use_note());
    }
    let risk = risk_text(Risk::High);
    let irrev = t!("Удаление необратимо · отмены нет (журнал removed.txt)", "Removal is irreversible · no undo (log: removed.txt)", ar: "الإزالة غير قابلة للتراجع · لا يمكن التراجع (السجل: removed.txt)", ja: "削除は元に戻せません · 取り消し不可 (記録: removed.txt)", pt: "A remoção é irreversível · não há como desfazer (registro: removed.txt)", zh: "移除不可逆 · 无法撤销（日志：removed.txt）", es: "La eliminación es irreversible · no se puede deshacer (registro: removed.txt)", de: "Entfernen ist nicht umkehrbar · kein Rückgängigmachen (Protokoll: removed.txt)", fr: "La suppression est irréversible · aucune annulation (journal : removed.txt)", tr: "Kaldırma geri alınamaz · geri alma yok (günlük: removed.txt)", tw: "移除不可逆 · 無法復原（記錄：removed.txt）", uk: "Видалення незворотне · скасування немає (журнал: removed.txt)", pl: "Usunięcie jest nieodwracalne · brak cofnięcia (dziennik: removed.txt)").to_string();
    let tip = if it.path.is_empty() { desc.clone() } else { format!("{} — {}", it.name, it.path) };
    mk(format!("purge:{}", it.key), [it.name.clone(), sel.to_string(), desc, irrev, risk.to_string()], &tip)
}

pub fn rows(d: &Data) -> Vec<Row> {
    let _ = d;
    let st = purge::snapshot();
    let mut out = Vec::new();
    let busy_txt = t!("Выполняется…", "Running…", ar: "جارٍ التنفيذ…", ja: "実行中…", pt: "Em execução…", zh: "正在执行…", es: "En curso…", de: "Läuft…", fr: "En cours…", tr: "Çalışıyor…", tw: "執行中…", uk: "Виконується…", pl: "Trwa…");
    let low = risk_text(Risk::Low);
    let dash = "—".to_string();

    // 1. скан
    let scan_status = if st.busy {
        t!("Сканирование…", "Scanning…", ar: "جارٍ الفحص…", ja: "スキャン中…", pt: "Verificando…", zh: "正在扫描…", es: "Analizando…", de: "Wird durchsucht…", fr: "Analyse…", tr: "Taranıyor…", tw: "掃描中…", uk: "Сканування…", pl: "Skanowanie…").to_string()
    } else if let Some(e) = &st.error {
        clip(e, 80)
    } else if !st.scanned {
        t!("Не сканировано", "Not scanned", ar: "لم يُفحص", ja: "未スキャン", pt: "Não verificado", zh: "未扫描", es: "Sin analizar", de: "Nicht durchsucht", fr: "Non analysé", tr: "Taranmadı", tw: "未掃描", uk: "Не проскановано", pl: "Nie przeskanowano").to_string()
    } else {
        let n = st.items.len();
        tf!("Найдено элементов: {}", "Items found: {}", ar: "العناصر التي عُثر عليها: {}", ja: "見つかった項目: {}", pt: "Itens encontrados: {}", zh: "找到的项目：{}", es: "Elementos encontrados: {}", de: "Gefundene Einträge: {}", fr: "Éléments trouvés : {}", tr: "Bulunan öğeler: {}", tw: "找到的項目：{}", uk: "Знайдено елементів: {}", pl: "Znalezione elementy: {}", n)
    };
    let scan_desc = t!("Показывает установленные и подготовленные приложения Магазина, задачи телеметрии и установщики OneDrive и Edge. Только чтение — ничего не меняется. OneDrive, Edge и повседневные приложения удаляются только при явной отметке.", "Lists installed and provisioned Store apps, telemetry tasks and the OneDrive and Edge setup programs. Read-only — nothing changes. OneDrive, Edge and everyday apps are removed only when ticked explicitly.", ar: "يعرض تطبيقات المتجر المثبَّتة والمُهيَّأة ومهام القياس وبرامج تثبيت OneDrive وEdge. للقراءة فقط — لا يتغير شيء. لا يُزال OneDrive أو Edge أو التطبيقات اليومية إلا بعلامة صريحة.", ja: "インストール済み・プロビジョニング済みのストア アプリ、テレメトリのタスク、OneDrive と Edge のセットアップ プログラムを一覧します。読み取り専用で何も変更しません。OneDrive、Edge、日常的に使うアプリは明示的にチェックした場合のみ削除されます。", pt: "Lista aplicativos da Store instalados e provisionados, tarefas de telemetria e os instaladores do OneDrive e do Edge. Somente leitura — nada muda. OneDrive, Edge e aplicativos do dia a dia só são removidos se marcados explicitamente.", zh: "列出已安装和预置的应用商店应用、遥测任务以及 OneDrive 和 Edge 安装程序。只读——不会更改任何内容。只有明确勾选时才会移除 OneDrive、Edge 和日常应用。", es: "Muestra las aplicaciones de la Tienda instaladas y aprovisionadas, las tareas de telemetría y los instaladores de OneDrive y Edge. Solo lectura: no cambia nada. OneDrive, Edge y las aplicaciones de uso diario solo se quitan si se marcan explícitamente.", de: "Zeigt installierte und bereitgestellte Store-Apps, Telemetrie-Aufgaben sowie die Setups von OneDrive und Edge. Nur lesend – nichts wird geändert. OneDrive, Edge und Alltags-Apps werden nur bei ausdrücklicher Markierung entfernt.", fr: "Liste les applications Store installées et provisionnées, les tâches de télémétrie et les programmes d’installation de OneDrive et Edge. Lecture seule — rien ne change. OneDrive, Edge et les applications du quotidien ne sont supprimés que s’ils sont cochés explicitement.", tr: "Yüklü ve sağlanan Mağaza uygulamalarını, telemetri görevlerini ve OneDrive ile Edge kurulum programlarını listeler. Salt okunur — hiçbir şey değişmez. OneDrive, Edge ve günlük uygulamalar yalnızca açıkça işaretlenirse kaldırılır.", tw: "列出已安裝與預置的商店應用程式、遙測工作以及 OneDrive 和 Edge 安裝程式。唯讀——不會變更任何內容。OneDrive、Edge 與日常應用程式僅在明確勾選時移除。", uk: "Показує встановлені та підготовлені застосунки Магазину, завдання телеметрії й програми встановлення OneDrive і Edge. Лише читання — нічого не змінюється. OneDrive, Edge та щоденні застосунки видаляються лише за явної позначки.", pl: "Wyświetla zainstalowane i udostępnione aplikacje ze Sklepu, zadania telemetrii oraz instalatory OneDrive i Edge. Tylko do odczytu — nic się nie zmienia. OneDrive, Edge i aplikacje codzienne są usuwane tylko po wyraźnym zaznaczeniu.");
    let scan_comp = t!("Плагин purge.exe · только сканирование, отменять нечего", "purge.exe plugin · scan only, nothing to undo", ar: "الإضافة purge.exe · فحص فقط، لا شيء للتراجع عنه", ja: "purge.exe プラグイン · スキャンのみ、取り消す操作なし", pt: "Plugin purge.exe · apenas verificação, nada a desfazer", zh: "purge.exe 插件 · 仅扫描，无需撤销", es: "Complemento purge.exe · solo análisis, nada que deshacer", de: "Plugin purge.exe · nur durchsuchen, nichts rückgängig zu machen", fr: "Plugin purge.exe · analyse seule, rien à annuler", tr: "purge.exe eklentisi · yalnızca tarama, geri alınacak bir şey yok", tw: "purge.exe 外掛程式 · 僅掃描，無需復原", uk: "Плагін purge.exe · лише сканування, скасовувати нічого", pl: "Wtyczka purge.exe · tylko skanowanie, nic do cofnięcia");
    out.push(mk("purge:scan".into(), [scan_desc.to_string(), scan_status, scan_comp.to_string(), t!("Только чтение", "Read-only", ar: "للقراءة فقط", ja: "読み取り専用", pt: "Somente leitura", zh: "只读", es: "Solo lectura", de: "Nur lesend", fr: "Lecture seule", tr: "Salt okunur", tw: "唯讀", uk: "Лише читання", pl: "Tylko do odczytu").to_string(), low.to_string()], scan_desc));

    // 2. элементы
    if st.scanned {
        for it in &st.items {
            out.push(item_row(it, &st));
        }
    }

    // 3. пробный запуск
    let dry_status = if st.busy {
        busy_txt.to_string()
    } else if st.dry.is_some() {
        t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "已完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Tamamlandı", tw: "完成", uk: "Готово", pl: "Gotowe").to_string()
    } else {
        dash
    };
    let dry_desc = match &st.dry {
        Some(text) => clip(&text.split_whitespace().collect::<Vec<_>>().join(" "), 300),
        None => t!("Показывает, что именно будет удалено, и ничего не удаляет.", "Shows exactly what would be removed and removes nothing.", ar: "يعرض بالضبط ما سيُزال ولا يزيل شيئًا.", ja: "正確に何が削除されるかを示し、何も削除しません。", pt: "Mostra exatamente o que será removido e não remove nada.", zh: "显示将移除哪些内容，且不移除任何内容。", es: "Muestra exactamente qué se quitaría y no quita nada.", de: "Zeigt genau, was entfernt würde, und entfernt nichts.", fr: "Montre exactement ce qui serait supprimé et ne supprime rien.", tr: "Tam olarak neyin kaldırılacağını gösterir ve hiçbir şeyi kaldırmaz.", tw: "顯示將移除哪些內容，且不移除任何內容。", uk: "Показує, що саме буде видалено, і нічого не видаляє.", pl: "Pokazuje dokładnie, co zostałoby usunięte, i niczego nie usuwa.").to_string(),
    };
    let dry_comp = t!("purge.exe --only … (план) · отменять нечего", "purge.exe --only … (plan) · nothing to undo", ar: "purge.exe --only … (خطة) · لا شيء للتراجع عنه", ja: "purge.exe --only … (計画) · 取り消す操作なし", pt: "purge.exe --only … (plano) · nada a desfazer", zh: "purge.exe --only …（计划）· 无需撤销", es: "purge.exe --only … (plan) · nada que deshacer", de: "purge.exe --only … (Plan) · nichts rückgängig zu machen", fr: "purge.exe --only … (plan) · rien à annuler", tr: "purge.exe --only … (plan) · geri alınacak bir şey yok", tw: "purge.exe --only …（計畫）· 無需復原", uk: "purge.exe --only … (план) · скасовувати нічого", pl: "purge.exe --only … (plan) · nic do cofnięcia");
    out.push(mk("purge:dry".into(), [dry_desc.clone(), dry_status, dry_comp.to_string(), t!("Только чтение", "Read-only", ar: "للقراءة فقط", ja: "読み取り専用", pt: "Somente leitura", zh: "只读", es: "Solo lectura", de: "Nur lesend", fr: "Lecture seule", tr: "Salt okunur", tw: "唯讀", uk: "Лише читання", pl: "Tylko do odczytu").to_string(), low.to_string()], &dry_desc));

    // 4. удаление
    let n = st.sel.len();
    let apply_status = if st.busy {
        busy_txt.to_string()
    } else if n == 0 {
        t!("Ничего не выбрано", "Nothing selected", ar: "لم يُحدَّد شيء", ja: "何も選択されていません", pt: "Nada selecionado", zh: "未选择任何项目", es: "No hay nada seleccionado", de: "Nichts ausgewählt", fr: "Rien n’est sélectionné", tr: "Hiçbir şey seçilmedi", tw: "未選取任何項目", uk: "Нічого не вибрано", pl: "Nic nie wybrano").to_string()
    } else {
        tf!("Выбрано: {}", "Selected: {}", ar: "المحدَّد: {}", ja: "選択済み: {}", pt: "Selecionados: {}", zh: "已选择：{}", es: "Seleccionados: {}", de: "Ausgewählt: {}", fr: "Sélectionnés : {}", tr: "Seçilen: {}", tw: "已選取：{}", uk: "Вибрано: {}", pl: "Wybrano: {}", n)
    };
    let apply_title = t!("Удалить выбранное…", "Remove selected…", ar: "إزالة المحدَّد…", ja: "選択した項目を削除…", pt: "Remover selecionados…", zh: "移除所选项目…", es: "Quitar lo seleccionado…", de: "Ausgewähltes entfernen…", fr: "Supprimer la sélection…", tr: "Seçilenleri kaldır…", tw: "移除所選項目…", uk: "Видалити вибране…", pl: "Usuń wybrane…");
    let apply_desc = match &st.notice {
        Some(msg) => msg.clone(),
        None => t!("Удаляет только отмеченные элементы после явного подтверждения. Отменить нельзя; журнал — removed.txt в папке данных программы.", "Removes only the ticked items after an explicit confirmation. No undo; the log is removed.txt in the program data folder.", ar: "يزيل العناصر المعلَّمة فقط بعد تأكيد صريح. لا يمكن التراجع؛ السجل removed.txt في مجلد بيانات البرنامج.", ja: "明示的な確認の後、チェックした項目だけを削除します。取り消し不可。記録はプログラム データ フォルダーの removed.txt です。", pt: "Remove apenas os itens marcados após confirmação explícita. Não há como desfazer; o registro é removed.txt na pasta de dados do programa.", zh: "仅在明确确认后移除已勾选的项目。无法撤销；日志位于程序数据文件夹中的 removed.txt。", es: "Quita solo los elementos marcados tras una confirmación explícita. No se puede deshacer; el registro es removed.txt en la carpeta de datos del programa.", de: "Entfernt nur die markierten Einträge nach ausdrücklicher Bestätigung. Kein Rückgängigmachen; das Protokoll ist removed.txt im Datenordner des Programms.", fr: "Supprime uniquement les éléments cochés après une confirmation explicite. Aucune annulation ; le journal est removed.txt dans le dossier de données du programme.", tr: "Yalnızca açık bir onaydan sonra işaretli öğeleri kaldırır. Geri alınamaz; günlük, program veri klasöründeki removed.txt dosyasıdır.", tw: "僅在明確確認後移除已勾選的項目。無法復原；記錄位於程式資料夾中的 removed.txt。", uk: "Видаляє лише позначені елементи після явного підтвердження. Скасування немає; журнал — removed.txt у папці даних програми.", pl: "Usuwa tylko zaznaczone elementy po wyraźnym potwierdzeniu. Brak cofnięcia; dziennik to removed.txt w folderze danych programu.").to_string(),
    };
    let apply_comp = t!("purge.exe --apply --only … · необратимо", "purge.exe --apply --only … · irreversible", ar: "purge.exe --apply --only … · غير قابل للتراجع", ja: "purge.exe --apply --only … · 元に戻せません", pt: "purge.exe --apply --only … · irreversível", zh: "purge.exe --apply --only … · 不可逆", es: "purge.exe --apply --only … · irreversible", de: "purge.exe --apply --only … · unumkehrbar", fr: "purge.exe --apply --only … · irréversible", tr: "purge.exe --apply --only … · geri alınamaz", tw: "purge.exe --apply --only … · 不可逆", uk: "purge.exe --apply --only … · незворотне", pl: "purge.exe --apply --only … · nieodwracalne");
    out.push(mk("purge:apply".into(), [apply_title.to_string(), apply_status, apply_comp.to_string(), risk_text(Risk::High).to_string(), risk_text(Risk::High).to_string()], &apply_desc));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::center::purge;

    #[test]
    fn rows_have_five_cells_and_ticked_item_says_selected() {
        {
            let mut g = purge::test_lock();
            *g = Some(purge::State {
                items: purge::parse_items("app\tinstalled\tA\tjunk\ntask\t\\Microsoft\\Windows\\X\nonedrive\tC:\\od.exe\n"),
                scanned: true,
                ..Default::default()
            });
            g.as_mut().unwrap().sel.insert("app:A".into());
        }
        let d = Data::new(crate::store::Settings::default());
        let rs = rows(&d);
        assert_eq!(rs.len(), 1 + 3 + 2);
        for r in &rs {
            assert_eq!(r.cells.len(), 5, "{}", r.key);
            assert_eq!(r.sortv.len(), 5, "{}", r.key);
            assert_eq!(r.heat.len(), 5, "{}", r.key);
        }
        let a = rs.iter().find(|r| r.key == "purge:app:A").unwrap();
        assert_eq!(a.cells[1], "Выбрано");
        assert!(rs.iter().any(|r| r.key == "purge:scan"));
        assert!(rs.iter().any(|r| r.key == "purge:dry"));
        assert!(rs.iter().any(|r| r.key == "purge:apply"));
        *purge::test_lock() = None;
    }
}
