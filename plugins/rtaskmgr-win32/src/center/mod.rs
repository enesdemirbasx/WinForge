//! Строки страницы «Центр производительности»: система, оптимизации, профили и измерение «до/после».
pub mod act;
pub mod meta;
pub mod purge;
pub mod purge_act;
pub mod purge_rows;

use crate::boost;
use crate::data::Data;
use crate::model::{Row, dec, fmt_cpu, section};
use crate::ui::fmt_mem;
use meta::{Risk, metric_title, opt_meta, risk_text, verdict_text};
use winforge_common::perf::{
    metric::Metric,
    profile::{self, ProfileId},
};

fn mk(key: String, cells: [String; 5], tip: &str) -> Row {
    Row { key, cells: cells.to_vec(), sortv: vec![f64::NAN; 5], heat: vec![None; 5], tip: tip.into(), ..Default::default() }
}

fn dash() -> String {
    "—".into()
}

pub fn rows(d: &Data) -> Vec<Row> {
    let mut out = vec![];
    let sys = sys_rows(d);
    let n = sys.len();
    out.extend(section(t!("Система", "System", ar: "النظام", ja: "システム", pt: "Sistema", zh: "系统", es: "Sistema", de: "System", fr: "Système", tr: "Sistem", tw: "系統", uk: "Система", pl: "System"), "section:sys", n, sys));
    let opt = opt_rows(d);
    let n = opt.len();
    out.extend(section(t!("Оптимизации", "Optimizations", ar: "التحسينات", ja: "最適化", pt: "Otimizações", zh: "优化", es: "Optimizaciones", de: "Optimierungen", fr: "Optimisations", tr: "Optimizasyonlar", tw: "最佳化", uk: "Оптимізації", pl: "Optymalizacje"), "section:opt", n, opt));
    let prof = prof_rows();
    let n = prof.len();
    out.extend(section(t!("Профили", "Profiles", ar: "الملفات الشخصية", ja: "プロファイル", pt: "Perfis", zh: "配置文件", es: "Perfiles", de: "Profile", fr: "Profils", tr: "Profiller", tw: "設定檔", uk: "Профілі", pl: "Profile"), "section:prof", n, prof));
    let meas = meas_rows();
    let n = meas.len();
    out.extend(section(t!("Измерение", "Measurement", ar: "القياس", ja: "測定", pt: "Medição", zh: "测量", es: "Medición", de: "Messung", fr: "Mesure", tr: "Ölçüm", tw: "測量", uk: "Вимірювання", pl: "Pomiar"), "section:meas", n, meas));
    let pur = purge_rows::rows(d);
    let n = pur.len();
    out.extend(section(t!("Удаление приложений", "Remove apps", ar: "إزالة التطبيقات", ja: "アプリの削除", pt: "Remover aplicativos", zh: "移除应用", es: "Quitar aplicaciones", de: "Apps entfernen", fr: "Supprimer des applications", tr: "Uygulamaları kaldır", tw: "移除應用程式", uk: "Видалення застосунків", pl: "Usuwanie aplikacji"), "section:purge", n, pur));
    let rec = rec_rows();
    let n = rec.len();
    out.extend(section(t!("Восстановление", "Recovery", ar: "الاستعادة", ja: "復元", pt: "Recuperação", zh: "恢复", es: "Recuperación", de: "Wiederherstellung", fr: "Rétablissement", tr: "Kurtarma", tw: "復原", uk: "Відновлення", pl: "Przywracanie"), "section:rec", n, rec));
    out
}

/// The last recovery report written by `recover --yes`, if any.
fn last_report() -> Option<String> {
    let base = std::env::var("ProgramData").ok()?;
    let s = std::fs::read_to_string(format!(r"{base}\WinForge\recover-report.txt")).ok()?;
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

fn rec_rows() -> Vec<Row> {
    let title = t!("Вернуть систему как было", "Restore the system", ar: "إعادة النظام كما كان", ja: "システムを元に戻す", pt: "Restaurar o sistema", zh: "将系统恢复到原状", es: "Restaurar el sistema", de: "System wiederherstellen", fr: "Rétablir le système", tr: "Sistemi eski hâline getir", tw: "將系統還原為原狀", uk: "Повернути систему як була", pl: "Przywróć system");
    let mut desc = t!("Снимает установленные плагины, возвращает Проводник с панелью задач и сообщает о выключенных переключателях безопасности. Безопасность не меняется. Запускается от администратора (UAC).", "Removes the installed plugins, brings Explorer and its taskbar back and reports security switches that are off. Security is not changed. Runs as administrator (UAC).", ar: "يزيل الإضافات المثبّتة، يعيد المستكشف وشريط المهام، ويبلّغ عن مفاتيح الأمان المعطّلة. لا يغيّر الأمان. يعمل كمسؤول (UAC).", ja: "インストール済みプラグインを削除し、エクスプローラーとタスクバーを戻し、無効なセキュリティ スイッチを報告します。セキュリティは変更しません。管理者 (UAC) として実行されます。", pt: "Remove os plugins instalados, traz o Explorer e a barra de tarefas de volta e informa as opções de segurança desativadas. A segurança não é alterada. Executa como administrador (UAC).", zh: "移除已安装的插件，恢复资源管理器和任务栏，并报告已关闭的安全开关。不会更改安全设置。以管理员身份运行（UAC）。", es: "Quita los plugins instalados, devuelve el Explorador y la barra de tareas e informa de los interruptores de seguridad desactivados. La seguridad no se modifica. Se ejecuta como administrador (UAC).", de: "Entfernt die installierten Plugins, bringt Explorer und Taskleiste zurück und meldet ausgeschaltete Sicherheitsschalter. Die Sicherheit wird nicht geändert. Läuft als Administrator (UAC).", fr: "Retire les plugins installés, rétablit l’Explorateur et sa barre des tâches et signale les interrupteurs de sécurité désactivés. La sécurité n’est pas modifiée. S’exécute en tant qu’administrateur (UAC).", tr: "Kurulu pluginleri kaldırır, Explorer'ı ve görev çubuğunu geri getirir, kapatılmış güvenlik anahtarlarını bildirir. Güvenlik değiştirilmez. Yönetici olarak çalışır (UAC).", tw: "移除已安裝的外掛程式，還原檔案總管與工作列，並回報已關閉的安全性開關。不會變更安全性設定。以系統管理員身分執行（UAC）。", uk: "Знімає встановлені плагіни, повертає Провідник із панеллю завдань і повідомляє про вимкнені перемикачі безпеки. Безпека не змінюється. Запускається від адміністратора (UAC).", pl: "Usuwa zainstalowane wtyczki, przywraca Eksplorator i pasek zadań oraz zgłasza wyłączone przełączniki zabezpieczeń. Zabezpieczenia nie są zmieniane. Uruchamia się jako administrator (UAC).").to_string();
    if let Some(r) = last_report() {
        desc.push('\n');
        desc.push_str(&r);
    }
    vec![mk("rec:run".into(), [title.into(), desc.clone(), format!("{}: {}", t!("Запуск", "Action", ar: "الإجراء", ja: "操作", pt: "Ação", zh: "操作", es: "Acción", de: "Aktion", fr: "Action", tr: "Eylem", tw: "動作", uk: "Дія", pl: "Akcja"), t!("Вернуть", "Restore", ar: "استعادة", ja: "元に戻す", pt: "Restaurar", zh: "恢复", es: "Restaurar", de: "Wiederherstellen", fr: "Rétablir", tr: "Geri getir", tw: "還原", uk: "Повернути", pl: "Przywróć")), risk_text(Risk::Low).into(), dash()], &desc)]
}

fn sys_rows(d: &Data) -> Vec<Row> {
    let na = t!("Не измеряется", "Not measured", ar: "لم يُقس", ja: "測定なし", pt: "Não medido", zh: "未测量", es: "No medido", de: "Nicht gemessen", fr: "Non mesuré", tr: "Ölçülemedi", tw: "未測量", uk: "Не вимірюється", pl: "Nie mierzono").to_string();
    let mut out = vec![];
    // 1. ЦП
    out.push(mk(
        "sys:cpu".into(),
        [t!("ЦП", "CPU", ar: "المعالج", ja: "CPU", pt: "CPU", zh: "CPU", es: "CPU", de: "CPU", fr: "Processeur", tr: "CPU", tw: "CPU", uk: "ЦП", pl: "CPU").into(), fmt_cpu(d.cpu_total), t!("Общая загрузка процессора", "Total CPU load", ar: "إجمالي حِمل المعالج", ja: "プロセッサ全体の使用率", pt: "Carga total da CPU", zh: "处理器总负载", es: "Carga total de la CPU", de: "Gesamtauslastung des Prozessors", fr: "Charge totale du processeur", tr: "Toplam işlemci yükü", tw: "處理器總負載", uk: "Загальне завантаження процесора", pl: "Całkowite obciążenie procesora").into(), dash(), dash()],
        "",
    ));
    // 2. Память
    out.push(mk(
        "sys:ram".into(),
        [t!("Память", "Memory", ar: "الذاكرة", ja: "メモリ", pt: "Memória", zh: "内存", es: "Memoria", de: "Arbeitsspeicher", fr: "Mémoire", tr: "Bellek", tw: "記憶體", uk: "Пам'ять", pl: "Pamięć").into(), format!("{:.0}% · {} / {}", d.mem_pct, fmt_mem(d.mem_used), fmt_mem(d.mem_total)), t!("Занято физической памяти", "Physical memory in use", ar: "الذاكرة الفعلية المستخدمة", ja: "使用中の物理メモリ", pt: "Memória física em uso", zh: "已用物理内存", es: "Memoria física en uso", de: "Belegter physischer Speicher", fr: "Mémoire physique utilisée", tr: "Kullanılan fiziksel bellek", tw: "已用實體記憶體", uk: "Зайнято фізичної пам'яті", pl: "Zajęta pamięć fizyczna").into(), dash(), dash()],
        "",
    ));
    // 3. Диск
    out.push(mk(
        "sys:disk".into(),
        [t!("Диск", "Disk", ar: "القرص", ja: "ディスク", pt: "Disco", zh: "磁盘", es: "Disco", de: "Datenträger", fr: "Disque", tr: "Disk", tw: "磁碟", uk: "Диск", pl: "Dysk").into(), format!("{:.0}%", d.sample.disk_active), t!("Занятость самого активного диска", "Busy share of the busiest disk", ar: "نسبة انشغال أكثر الأقراص نشاطًا", ja: "最も使用中のディスクの占有率", pt: "Uso do disco mais ativo", zh: "最繁忙磁盘的忙碌度", es: "Uso del disco más activo", de: "Auslastung des aktivsten Datenträgers", fr: "Occupation du disque le plus actif", tr: "En yoğun diskin meşguliyeti", tw: "最忙碌磁碟的忙碌度", uk: "Завантаженість найактивнішого диска", pl: "Obciążenie najbardziej zajętego dysku").into(), dash(), dash()],
        "",
    ));
    // 4. Графика
    let gpu = if d.gpus.is_empty() { na.clone() } else { format!("{:.0}%", d.sample.gpu_total) };
    out.push(mk(
        "sys:gpu".into(),
        [t!("Графика", "Graphics", ar: "الرسوميات", ja: "グラフィックス", pt: "Gráficos", zh: "图形", es: "Gráficos", de: "Grafik", fr: "Graphique", tr: "Grafik", tw: "圖形", uk: "Графіка", pl: "Grafika").into(), gpu, t!("Загрузка графического адаптера", "Graphics adapter load", ar: "حمل محوّل الرسوميات", ja: "グラフィック アダプターの負荷", pt: "Carga do adaptador de vídeo", zh: "图形适配器负载", es: "Carga del adaptador gráfico", de: "Auslastung des Grafikadapters", fr: "Charge de la carte graphique", tr: "Grafik bağdaştırıcısı yükü", tw: "圖形介面卡負載", uk: "Завантаження графічного адаптера", pl: "Obciążenie karty graficznej").into(), dash(), dash()],
        "",
    ));
    // 5. Температура
    let temp = d.gpus.iter().find_map(|g| g.temp).map(|t| format!("{:.0} °C", t)).unwrap_or_else(|| na.clone());
    out.push(mk(
        "sys:temp".into(),
        [t!("Температура", "Temperature", ar: "درجة الحرارة", ja: "温度", pt: "Temperatura", zh: "温度", es: "Temperatura", de: "Temperatur", fr: "Température", tr: "Sıcaklık", tw: "溫度", uk: "Температура", pl: "Temperatura").into(), temp, t!("Только с датчика видеодрайвера; «не измеряется» — датчика нет", "Only from the graphics driver sensor; “not measured” means no sensor", ar: "من حسّاس مشغل الرسوميات فقط؛ «لم يُقس» تعني عدم وجود حسّاس", ja: "グラフィックス ドライバーのセンサーのみ。「未測定」はセンサーがないことを示します", pt: "Apenas do sensor do driver de vídeo; “não medido” significa que não há sensor", zh: "仅来自显卡驱动传感器；“未测量”表示没有传感器", es: "Solo del sensor del controlador de vídeo; «no medido» significa que no hay sensor", de: "Nur vom Sensor des Grafiktreibers; „nicht gemessen“ heißt: kein Sensor", fr: "Uniquement depuis le capteur du pilote graphique ; « non mesuré » signifie pas de capteur", tr: "Yalnızca görüntü sürücüsü sensöründen; “ölçülmedi” sensör yok demektir", tw: "僅來自圖形驅動程式感應器；「未測量」代表沒有感應器", uk: "Лише з датчика відеодрайвера; «не вимірюється» — датчика немає", pl: "Tylko z czujnika sterownika grafiki; „nie mierzono” oznacza brak czujnika").into(), dash(), dash()],
        "",
    ));
    // 6. Фоновые процессы
    let bg = d.procs.iter().filter(|p| p.title.is_none() && p.pid != 0 && p.pid != 4).count();
    out.push(mk(
        "sys:bg".into(),
        [metric_title(Metric::BackgroundProcs).into(), bg.to_string(), t!("Процессы без видимого окна", "Processes without a visible window", ar: "عمليات بلا نافذة مرئية", ja: "表示可能なウィンドウのないプロセス", pt: "Processos sem janela visível", zh: "没有可见窗口的进程", es: "Procesos sin ventana visible", de: "Prozesse ohne sichtbares Fenster", fr: "Processus sans fenêtre visible", tr: "Görünür penceresi olmayan işlemler", tw: "沒有可見視窗的處理程序", uk: "Процеси без видимого вікна", pl: "Procesy bez widocznego okna").into(), dash(), dash()],
        "",
    ));
    // 7. Автозагрузка
    let startup = d.startup.as_ref().map(|v| v.len().to_string()).unwrap_or_else(dash);
    out.push(mk(
        "sys:startup".into(),
        [t!("Автозагрузка", "Startup", ar: "بدء التشغيل", ja: "スタートアップ", pt: "Inicialização", zh: "启动项", es: "Inicio", de: "Autostart", fr: "Démarrage", tr: "Başlangıç", tw: "開機啟動", uk: "Автозапуск", pl: "Autostart").into(), startup, t!("Записи автозапуска, найденные на этой машине", "Startup entries found on this machine", ar: "إدخالات بدء التشغيل الموجودة على هذا الجهاز", ja: "この PC で見つかったスタートアップ項目", pt: "Entradas de inicialização encontradas nesta máquina", zh: "在此计算机上找到的启动项", es: "Entradas de inicio encontradas en este equipo", de: "Auf diesem PC gefundene Autostart-Einträge", fr: "Entrées de démarrage trouvées sur cet ordinateur", tr: "Bu makinede bulunan başlangıç öğeleri", tw: "在此電腦上找到的開機啟動項目", uk: "Записи автозапуску, знайдені на цьому комп'ютері", pl: "Wpisy autostartu znalezione na tym komputerze").into(), dash(), dash()],
        "",
    ));
    // 8. Загрузка
    let boot = crate::startup::boot_log().boots.first().map(|b| format!("{} s", dec(b.1 as f64 / 1000.0, 1))).unwrap_or_else(dash);
    out.push(mk(
        "sys:boot".into(),
        [t!("Загрузка Windows", "Windows boot", ar: "إقلاع Windows", ja: "Windows 起動", pt: "Inicialização do Windows", zh: "Windows 启动", es: "Inicio de Windows", de: "Windows-Start", fr: "Démarrage de Windows", tr: "Windows açılışı", tw: "Windows 開機", uk: "Завантаження Windows", pl: "Rozruch Windows").into(), boot, t!("Последняя загрузка Windows по журналу событий", "Last Windows boot from the event log", ar: "آخر إقلاع لـ Windows من سجل الأحداث", ja: "イベント ログによる前回の Windows 起動", pt: "Última inicialização do Windows pelo log de eventos", zh: "事件日志中的上次 Windows 启动", es: "Último inicio de Windows según el registro de eventos", de: "Letzter Windows-Start laut Ereignisprotokoll", fr: "Dernier démarrage de Windows d’après le journal d’événements", tr: "Olay günlüğüne göre son Windows açılışı", tw: "事件記錄中的上次 Windows 開機", uk: "Останнє завантаження Windows за журналом подій", pl: "Ostatni rozruch Windows z dziennika zdarzeń").into(), dash(), dash()],
        "",
    ));
    // 9. Профиль
    let prof = profile::load().active.title();
    out.push(mk(
        "sys:profile".into(),
        [t!("Профиль", "Profile", ar: "الملف الشخصي", ja: "プロファイル", pt: "Perfil", zh: "配置文件", es: "Perfil", de: "Profil", fr: "Profil", tr: "Profil", tw: "設定檔", uk: "Профіль", pl: "Profil").into(), prof.into(), t!("Текущий профиль производительности", "Current performance profile", ar: "ملف الأداء الحالي", ja: "現在のパフォーマンス プロファイル", pt: "Perfil de desempenho atual", zh: "当前性能配置文件", es: "Perfil de rendimiento actual", de: "Aktuelles Leistungsprofil", fr: "Profil de performances actuel", tr: "Geçerli performans profili", tw: "目前的效能設定檔", uk: "Поточний профіль продуктивності", pl: "Bieżący profil wydajności").into(), dash(), dash()],
        "",
    ));
    out
}

fn opt_rows(d: &Data) -> Vec<Row> {
    boost::ALL
        .iter()
        .map(|&id| {
            let st = crate::boost::state(id, d.is_admin);
            let text = crate::boost::state_text(&st);
            let (comp, undo, risk) = opt_meta(id);
            mk(id.key().into(), [id.title().into(), text, id.desc().into(), format!("{comp} · {undo}"), risk_text(risk).into()], &crate::boost::row_tip(id))
        })
        .collect()
}

fn prof_rows() -> Vec<Row> {
    let settings = profile::load();
    let undo = t!("Кнопка «Вернуть как было» отключает все действия и выбирает профиль «По умолчанию»", "Revert turns every action off and selects the Default profile", ar: "زر «التراجع» يوقف كل الإجراءات ويختار ملف «افتراضي»", ja: "「元に戻す」はすべての操作を無効にし、既定のプロファイルを選びます", pt: "Reverter desativa todas as ações e seleciona o perfil Padrão", zh: "“还原”会关闭所有操作并选择“默认”配置文件", es: "Revertir desactiva todas las acciones y selecciona el perfil Predeterminado", de: "Zurücksetzen schaltet alle Aktionen aus und wählt das Profil Standard", fr: "Annuler désactive toutes les actions et sélectionne le profil Par défaut", tr: "Geri al tüm eylemleri kapatır ve Varsayılan profilini seçer", tw: "「還原」會關閉所有動作並選擇「預設」設定檔", uk: "Скасування вимикає всі дії та вибирає профіль «За замовчуванням»", pl: "Cofnięcie wyłącza wszystkie działania i wybiera profil Domyślny");
    let active = t!("Активен", "Active", ar: "نشط", ja: "有効", pt: "Ativo", zh: "已激活", es: "Activo", de: "Aktiv", fr: "Actif", tr: "Etkin", tw: "使用中", uk: "Активний", pl: "Aktywny");
    let mut out: Vec<Row> = profile::ALL
        .iter()
        .map(|&p| {
            let acts: Vec<&str> = profile::actions_of(&settings, p).iter().filter_map(|k| boost::Id::from_key(k)).map(|i| i.title()).collect();
            let comp = if acts.is_empty() { dash() } else { format!("{} · {undo}", acts.join(", ")) };
            let risk = match p {
                ProfileId::Gaming | ProfileId::CompetitiveGaming | ProfileId::Development | ProfileId::Custom => Risk::Medium,
                _ => Risk::Low,
            };
            let status = if settings.active == p { active.to_string() } else { String::new() };
            mk(format!("prof:{}", p.key()), [p.title().into(), status, p.desc().into(), comp, risk_text(risk).into()], p.desc())
        })
        .collect();
    let tr = &settings.triggers;
    let on = t!("Включено", "On", ar: "مفعّل", ja: "オン", pt: "Ligado", zh: "已开启", es: "Activado", de: "Ein", fr: "Activé", tr: "Açık", tw: "已開啟", uk: "Увімкнено", pl: "Włączone");
    let off = t!("Выключено", "Off", ar: "متوقف", ja: "オフ", pt: "Desligado", zh: "已关闭", es: "Desactivado", de: "Aus", fr: "Désactivé", tr: "Kapalı", tw: "已關閉", uk: "Вимкнено", pl: "Wyłączone");
    let title = t!("Автопрофили", "Auto profiles", ar: "ملفات تلقائية", ja: "自動プロファイル", pt: "Perfis automáticos", zh: "自动配置文件", es: "Perfiles automáticos", de: "Automatische Profile", fr: "Profils automatiques", tr: "Otomatik profiller", tw: "自動設定檔", uk: "Автопрофілі", pl: "Automatyczne profile");
    let desc = tf!("Известная игра из списка → профиль «{}»; работа от батареи → «{}». По умолчанию выключено. Незнакомые игры не учитываются.", "A listed game is running → “{}”; on battery → “{}”. Off by default. Unlisted games are ignored.", ar: "لعبة معروفة من القائمة → «{}»؛ العمل على البطارية → «{}». متوقف افتراضيًا. الألعاب غير المدرجة تُتجاهل.", ja: "リストにあるゲームの実行 →「{}」、バッテリー駆動 →「{}」。既定では無効。リストにないゲームは無視されます。", pt: "Jogo da lista em execução → “{}”; na bateria → “{}”. Desligado por padrão. Jogos fora da lista são ignorados.", zh: "运行列表中的游戏 →“{}”；使用电池 →“{}”。默认关闭。未列出的游戏会被忽略。", es: "Juego de la lista en ejecución → «{}»; con batería → «{}». Desactivado por defecto. Los juegos no listados se ignoran.", de: "Spiel aus der Liste läuft → „{}“; im Akkubetrieb → „{}“. Standardmäßig aus. Nicht gelistete Spiele werden ignoriert.", fr: "Un jeu de la liste est lancé → « {} » ; sur batterie → « {} ». Désactivé par défaut. Les jeux non listés sont ignorés.", tr: "Listedeki bir oyun çalışıyor → “{}”; pille çalışma → “{}”. Varsayılan olarak kapalı. Listede olmayan oyunlar dikkate alınmaz.", tw: "清單中的遊戲執行中 →「{}」；使用電池 →「{}」。預設關閉。未列入清單的遊戲會被忽略。", uk: "Гра зі списку запущена → «{}»; робота від батареї → «{}». Типово вимкнено. Ігри поза списком не враховуються.", pl: "Gra z listy uruchomiona → „{}”; praca z baterii → „{}”. Domyślnie wyłączone. Gry spoza listy są pomijane.", tr.game.title(), tr.battery.title());
    out.push(mk("trig:auto".into(), [title.into(), if tr.enabled { on } else { off }.into(), desc.clone(), format!("{} · {undo}", tr.game.title()), risk_text(Risk::Medium).into()], &desc));
    out
}

fn fmt_val(m: Metric, v: f64) -> String {
    match m.unit() {
        "%" => format!("{:.1}%", v),
        "B" => fmt_mem(v.max(0.0) as u64),
        "ms" => format!("{:.0} ms", v),
        "°C" => format!("{:.1} °C", v),
        _ => format!("{:.0}", v),
    }
}

fn meas_rows() -> Vec<Row> {
    let m_state = act::measured();
    let changes = act::changes();
    let measuring = t!("Идёт измерение…", "Measuring…", ar: "جارٍ القياس…", ja: "測定中…", pt: "Medindo…", zh: "正在测量…", es: "Midiendo…", de: "Messung läuft…", fr: "Mesure en cours…", tr: "Ölçülüyor…", tw: "測量中…", uk: "Триває вимірювання…", pl: "Trwa pomiar…");
    let hint = t!("Нет данных — нажмите «Измерить»", "No data — press Measure", ar: "لا بيانات — اضغط «قياس»", ja: "データがありません — [測定] を押してください", pt: "Sem dados — pressione Medir", zh: "没有数据——请按“测量”", es: "Sin datos: pulsa Medir", de: "Keine Daten – „Messen“ drücken", fr: "Aucune donnée — appuyez sur Mesurer", tr: "Veri yok — Ölç düğmesine basın", tw: "沒有資料——請按「測量」", uk: "Немає даних — натисніть «Виміряти»", pl: "Brak danych — naciśnij Pomiar");
    let base = t!("Базовая точка сохранена — измените систему и нажмите «Измерить» ещё раз", "Baseline saved — change the system and press Measure again", ar: "تم حفظ نقطة الأساس — غيّر النظام واضغط «قياس» مرة أخرى", ja: "基準値を保存しました — システムを変更して [測定] をもう一度押してください", pt: "Linha de base salva — altere o sistema e pressione Medir novamente", zh: "基线已保存——请更改系统后再次按“测量”", es: "Línea base guardada: cambia el sistema y pulsa Medir otra vez", de: "Ausgangswert gespeichert – System ändern und erneut „Messen“ drücken", fr: "Référence enregistrée — modifiez le système puis appuyez de nouveau sur Mesurer", tr: "Başlangıç değeri kaydedildi — sistemi değiştirin ve Ölç düğmesine yeniden basın", tw: "已儲存基準值——請變更系統後再按一次「測量」", uk: "Базову точку збережено — змініть систему й натисніть «Виміряти» ще раз", pl: "Zapisano punkt odniesienia — zmień system i naciśnij Ponownie Pomiar");
    winforge_common::perf::metric::ALL
        .iter()
        .map(|&m| {
            let ch = changes.iter().find(|c| c.metric == m);
            let b = m_state.before.as_ref().and_then(|s| s.get(m).value());
            let a = m_state.after.as_ref().and_then(|s| s.get(m).value());
            let value = match (b, a) {
                (Some(x), Some(y)) => format!("{} → {}", fmt_val(m, x), fmt_val(m, y)),
                (Some(x), None) => format!("{} → —", fmt_val(m, x)),
                _ => dash(),
            };
            let status = if m_state.measuring {
                measuring.to_string()
            } else if let Some(c) = ch {
                verdict_text(c.verdict).to_string()
            } else if let Some(e) = &m_state.error {
                e.clone()
            } else if m_state.before.is_none() {
                hint.to_string()
            } else {
                base.to_string()
            };
            let pct = ch.and_then(|c| c.pct()).map(|p| format!("{p:+.1}%")).unwrap_or_else(dash);
            mk(format!("m:{}", m.key()), [metric_title(m).into(), value, status, pct, dash()], "")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use winforge_common::perf::metric::{Reading, Snapshot};

    #[test]
    fn every_row_has_five_cells_and_sections_have_heads() {
        let d = Data::new(crate::store::Settings::default());
        let rows = rows(&d);
        let heads: Vec<&Row> = rows.iter().filter(|r| r.header).collect();
        assert!(heads.len() >= 4, "expected system, optimizations, profiles and measurement heads");
        for r in &rows {
            if r.header {
                assert_eq!(r.cells.len(), 1);
            } else {
                assert_eq!(r.cells.len(), 5, "{}", r.key);
                assert_eq!(r.sortv.len(), 5, "{}", r.key);
                assert_eq!(r.heat.len(), 5, "{}", r.key);
            }
        }
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        for want in ["sys:cpu", "sys:ram", "game", "prof:gaming", "m:idle_cpu_pct", "m:search_ms"] {
            assert!(keys.contains(&want), "missing {want}");
        }
    }

    fn proc(pid: u32, title: Option<&str>) -> crate::data::Proc {
        crate::data::Proc {
            pid,
            ppid: 0,
            name: String::new(),
            exe: None,
            cmd: String::new(),
            start_time: 0,
            cpu: 0.0,
            avg: 0.0,
            mem: 0,
            commit: 0,
            disk: 0.0,
            net: 0.0,
            gpu: 0.0,
            reasons: vec![],
            title: title.map(str::to_string),
            user: String::new(),
        }
    }

    #[test]
    fn system_rows_report_measured_values() {
        let mut d = Data::new(crate::store::Settings::default());
        d.mem_total = 8 << 30;
        d.mem_used = 2 << 30;
        d.mem_pct = 25.0;
        d.procs.push(proc(100, None));
        d.procs.push(proc(101, Some("x")));
        d.procs.push(proc(4, None));
        let rows = sys_rows(&d);
        let get = |k: &str| rows.iter().find(|r| r.key == k).unwrap();
        assert_eq!(get("sys:bg").cells[1], "1");
        assert!(get("sys:gpu").cells[1] == "Не измеряется" || get("sys:gpu").cells[1].ends_with('%'));
        assert_eq!(get("sys:ram").cells[1], "25% · 2,048 МБ / 8,192 МБ");
    }

    #[test]
    fn measurement_rows_show_before_after_and_verdict() {
        let mut a = Snapshot::new(10);
        a.set(Metric::IdleCpuPct, Reading::Value(20.0));
        let mut b = Snapshot::new(20);
        b.set(Metric::IdleCpuPct, Reading::Value(10.0));
        let ch = winforge_common::perf::compare::compare(&a, &b);
        let c = ch.iter().find(|c| c.metric == Metric::IdleCpuPct).unwrap();
        assert_eq!(verdict_text(c.verdict), "Стало лучше");
        assert_eq!(fmt_val(Metric::IdleCpuPct, 20.0), "20.0%");
        assert_eq!(fmt_val(Metric::BackgroundProcs, 7.0), "7");
    }
}
