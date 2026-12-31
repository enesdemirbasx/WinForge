//! Trial: the bar runs for a while from a temporary folder and is then closed and the taskbar put back. Nothing is
//! installed: no tasks, no Run keys, no services, no files left in Program Files.
use std::{sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}}, time::{Duration, Instant}};
use crate::*;


fn title() -> &'static str {
    t!("WinForge: пробный режим", "WinForge trial", ar: "تجربة WinForge", ja: "WinForge: 試用", pt: "WinForge: teste", zh: "WinForge 试用", es: "Prueba de WinForge", de: "WinForge-Test", fr: "Essai WinForge", tr: "WinForge deneme sürümü", tw: "WinForge 試用", uk: "WinForge: пробний режим", pl: "Okres próbny WinForge")
}

pub(crate) fn trial(minutes: u64) -> Result<String, String> {
    if bar_dir().join("topbar.exe").is_file() || !winforge_common::proc::pids("topbar.exe").is_empty() {
        return Err(t!("topbar уже установлен: пробный режим не нужен", "topbar is already installed: no trial needed", ar: "topbar مثبّت بالفعل: لا حاجة إلى التجربة", ja: "topbar は既にインストール済みです: 試用は不要です", pt: "o topbar já está instalado: não precisa de teste", zh: "topbar 已安装：无需试用", es: "topbar ya está instalado: no hace falta la prueba", de: "topbar ist bereits installiert: Kein Test nötig", fr: "topbar est déjà installé : aucun essai n’est nécessaire", tr: "topbar zaten yüklü: denemeye gerek yok", tw: "topbar 已安裝：無須試用", uk: "topbar уже встановлено: пробний режим не потрібен", pl: "topbar jest już zainstalowany: okres próbny niepotrzebny").into());
    }
    // the folder of with_payload: under Program Files, so a user process cannot swap the exe while it runs
    with_payload(&["topbar.exe"], |d| {
        let bar = d.join("topbar.exe");
        if !winforge_common::launch::program(&bar.to_string_lossy()) {
            return Err(t!("не удалось запустить topbar", "could not start topbar", ar: "تعذر بدء topbar", ja: "topbar を起動できませんでした", pt: "não foi possível iniciar o topbar", zh: "无法启动 topbar", es: "no se pudo iniciar topbar", de: "topbar konnte nicht gestartet werden", fr: "impossible de démarrer topbar", tr: "topbar başlatılamadı", tw: "無法啟動 topbar", uk: "не вдалося запустити topbar", pl: "nie udało się uruchomić topbar").into());
        }
        // a watcher of its own: if this process dies without ending the trial (a crash, Task Manager), it puts the taskbar back
        match std::env::current_exe() {
            Ok(me) => {
                use std::os::windows::process::CommandExt;
                let pid = std::process::id().to_string();
                let spawned = std::process::Command::new(me)
                    .args(["try-watch", &pid, &bar.to_string_lossy()])
                    .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
                    .spawn();
                if let Err(e) = spawned {
                    log(&format!("trial: could not start the crash watcher: {e}"));
                }
            }
            Err(e) => log(&format!("trial: no path for the crash watcher: {e}")),
        }
        log(&format!("trial: {minutes} min"));
        let text = tf!(
            "WinForge запущен на пробу на {minutes} мин: панель, «Пуск», быстрые настройки.\n\nНажмите ОК, чтобы закончить раньше. Потом панель закроется, а панель задач Windows вернётся.",
            "WinForge is running as a trial for {minutes} min: the bar, Start, quick settings.\n\nPress OK to end it sooner. Then the bar closes and the Windows taskbar comes back.", ar: "يعمل WinForge تجريبيًا لمدة {minutes} دقيقة: الشريط، وابدأ، والإعدادات السريعة.\n\nاضغط موافق لإنهائه مبكرًا. عندها يُغلق الشريط ويعود شريط مهام Windows.",
            ja: "WinForge を {minutes} 分間試用中です: バー、スタート、クイック設定。\n\n早く終えるには OK を押してください。その後バーが閉じ、Windows のタスクバーが戻ります。",
            pt: "A WinForge está em teste por {minutes} min: a barra, o Iniciar, as configurações rápidas.\n\nPressione OK para terminar antes. Depois a barra fecha e a barra de tarefas do Windows volta.",
            zh: "WinForge 正在试用 {minutes} 分钟：任务栏、开始菜单、快速设置。\n\n按“确定”可提前结束。之后 WinForge 任务栏会关闭，Windows 任务栏会恢复。", es: "WinForge se está ejecutando como prueba durante {minutes} min: la barra, Inicio y la configuración rápida.\n\nPulsa Aceptar para terminarla antes. Entonces la barra se cierra y vuelve la barra de tareas de Windows.", de: "WinForge läuft {minutes} Min. im Testmodus: Leiste, Start, Schnelleinstellungen.\n\nKlicken Sie auf OK, um früher zu beenden. Danach schließt sich die Leiste, und die Windows-Taskleiste kehrt zurück.", fr: "WinForge fonctionne en mode d’essai pendant {minutes} min : barre, menu Démarrer et paramètres rapides.\n\nAppuyez sur OK pour mettre fin à l’essai plus tôt. La barre se fermera et la barre des tâches Windows réapparaîtra.", tr: "WinForge {minutes} dakika deneme modunda çalışıyor: çubuk, Başlat ve hızlı ayarlar.\n\nDaha erken bitirmek için Tamam'a basın. Çubuk kapanınca Windows görev çubuğu geri gelecek.", tw: "WinForge 正在試用 {minutes} 分鐘：工作列、「開始」功能表與快速設定。\n\n按「確定」可提前結束。結束後 WinForge 工作列將會關閉，並還原原本的 Windows 工作列。", uk: "WinForge запущено у пробному режимі на {minutes} хв: панель, «Пуск», швидкі налаштування.\n\nНатисніть ОК, щоб завершити раніше. Потім панель закриється, а панель завдань Windows повернеться.", pl: "WinForge działa w trybie próbnym przez {minutes} min: pasek, Start, szybkie ustawienia.\n\nNaciśnij OK, aby zakończyć wcześniej. Wtedy pasek się zamyka i wraca pasek zadań Windows."
        );
        wait_for_end(&text, minutes);
        // installed while the trial ran: that bar is the user's now, leave it and the taskbar alone
        if bar_dir().join("topbar.exe").is_file() {
            log("trial: ended, topbar was installed meanwhile");
            return Ok(String::new());
        }
        let _ = run("taskkill", &["/f", "/im", "topbar.exe"]);
        run(&bar.to_string_lossy(), &["--restore"])?; // the killed bar cannot put the taskbar back itself
        log("trial: ended");
        Ok(t!("Пробный режим закончен, всё как было", "Trial ended, everything is as it was", ar: "انتهت التجربة، وعاد كل شيء كما كان", ja: "試用を終了しました。すべて元どおりです", pt: "Teste encerrado, tudo está como antes", zh: "试用已结束，一切恢复原样", es: "Prueba terminada, todo está como antes", de: "Testmodus beendet, alles ist wieder wie vorher", fr: "L’essai est terminé, tout est revenu à l’état initial", tr: "Deneme bitti; her şey eski hâlinde", tw: "試用已結束，一切已還原", uk: "Пробний режим завершено, усе як було", pl: "Okres próbny zakończony, wszystko jest jak było").into())
    })
}

/// Watches a running trial (`try-watch <pid> <bar exe>`): if the trial process dies without ending the trial itself (a
/// crash, Task Manager, a logoff), the bar it started is closed and the Windows taskbar is put back, so the desktop is
/// never left without one. Does nothing when topbar was installed while the trial ran or the trial ended cleanly.
pub(crate) fn trial_watch(pid: &str, bar: &str) -> Result<String, String> {
    use windows_sys::Win32::{Foundation::{CloseHandle, WAIT_OBJECT_0}, Storage::FileSystem::SYNCHRONIZE, System::Threading::{OpenProcess, WaitForSingleObject}};
    let pid: u32 = pid.parse().map_err(|_| format!("bad pid: {pid}"))?;
    // if the trial is already gone OpenProcess fails and we go straight to the check below
    let h = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if !h.is_null() {
        // 500 ms steps: a handle closed by a dying process still wakes the wait
        while unsafe { WaitForSingleObject(h, 500) } != WAIT_OBJECT_0 {}
        unsafe { CloseHandle(h) };
    }
    if bar_dir().join("topbar.exe").is_file() {
        log("trial: watcher: topbar was installed meanwhile");
        return Ok(String::new());
    }
    if winforge_common::proc::pids("topbar.exe").is_empty() {
        return Ok(String::new()); // the trial ended by itself and put everything back
    }
    log("trial: the trial process died, putting the taskbar back");
    let _ = run("taskkill", &["/f", "/im", "topbar.exe"]);
    if std::path::Path::new(bar).is_file() {
        let _ = run(bar, &["--restore"]);
    }
    log("trial: recovered after a crash");
    Ok(String::new())
}

/// Returns when the person ends the trial or the time is up. A stray Enter, Esc or WM_CLOSE must not end it (#943):
/// OK only asks "end now?", whose default is No and which has no way to be closed.
fn wait_for_end(text: &str, minutes: u64) {
    let question = t!("Закончить пробный режим сейчас?", "End the trial now?", ar: "هل تريد إنهاء التجربة الآن؟", ja: "今すぐ試用を終了しますか?", pt: "Encerrar o teste agora?", zh: "现在结束试用吗？", es: "¿Terminar la prueba ahora?", de: "Testmodus jetzt beenden?", fr: "Mettre fin à l’essai maintenant ?", tr: "Deneme şimdi bitirilsin mi?", tw: "要現在結束試用嗎？", ko: "지금 체험을 종료할까요?", uk: "Завершити пробний режим зараз?", pl: "Zakończyć teraz okres próbny?");
    let until = Instant::now() + Duration::from_secs(minutes * 60);
    let done = Arc::new(AtomicBool::new(false));
    let over = done.clone();
    // when the time is up, whichever box is open is answered for the user
    std::thread::spawn(move || {
        while !over.load(Relaxed) {
            if Instant::now() >= until {
                unsafe {
                    let h = FindWindowW(null(), wide(title()).as_ptr());
                    if !h.is_null() {
                        PostMessageW(h, WM_CLOSE, 0, 0); // the OK box
                        PostMessageW(h, WM_COMMAND, IDYES as usize, 0); // the question
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    let ask = |body: &str, buttons| {
        let shown = Instant::now();
        let answer = unsafe { MessageBoxW(null_mut(), wide(body).as_ptr(), wide(title()).as_ptr(), buttons | MB_TOPMOST | MB_SETFOREGROUND) };
        // for #943: what closed the box, and was the bar still there
        log(&format!("trial: box closed after {} s, answer {answer}, topbar running: {}", shown.elapsed().as_secs(), !winforge_common::proc::pids("topbar.exe").is_empty()));
        answer
    };
    while Instant::now() < until {
        if ask(text, MB_OK | MB_ICONINFORMATION) == 0 {
            std::thread::sleep(until.saturating_duration_since(Instant::now())); // no box at all: the time still counts
        } else if Instant::now() < until && ask(question, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
            break;
        }
    }
    done.store(true, Relaxed);
}

/// "15" from `try 15`: 1..=120 minutes, 15 by default.
pub(crate) fn minutes(arg: Option<&str>) -> Option<u64> {
    match arg {
        None => Some(15),
        Some(a) => a.parse().ok().filter(|m| (1..=120).contains(m)),
    }
}

