//! Действия раздела «Удаление приложений»: скан, пробный запуск, отметка элементов и удаление после явного подтверждения.
use super::purge;
use crate::app::{Act, App};

fn confirm_text(st: &purge::State) -> String {
    let list: Vec<String> = st
        .items
        .iter()
        .filter(|i| st.sel.contains(&i.key))
        .map(|i| if i.path.is_empty() { i.name.clone() } else { format!("{} — {}", i.name, i.path) })
        .collect();
    let n = list.len();
    tf!(
        "Будут удалены безвозвратно выбранные элементы ({}):\n{}\nОтменить это нельзя. Сначала можно выполнить пробный запуск. Продолжить?",
        "These selected items will be removed permanently ({}):\n{}\nThis cannot be undone. Run a dry run first if you like. Continue?",
        ar: "ستُزال العناصر المحدَّدة نهائيًا ({}):\n{}\nلا يمكن التراجع عن ذلك. يمكنك تشغيل تجربة أولًا. المتابعة؟",
        ja: "選択した項目を完全に削除します ({}):\n{}\n元に戻すことはできません。先に試実行することもできます。続行しますか?",
        pt: "Estes itens selecionados serão removidos permanentemente ({}):\n{}\nIsso não pode ser desfeito. Você pode fazer uma simulação antes. Continuar?",
        zh: "将永久移除所选项目（{}）：\n{}\n此操作无法撤销。可以先执行试运行。继续吗？",
        es: "Estos elementos seleccionados se eliminarán de forma permanente ({}):\n{}\nEsto no se puede deshacer. Puedes hacer antes una simulación. ¿Continuar?",
        de: "Diese ausgewählten Einträge werden endgültig entfernt ({}):\n{}\nDas lässt sich nicht rückgängig machen. Zuvor ist ein Testlauf möglich. Fortfahren?",
        fr: "Ces éléments sélectionnés seront supprimés définitivement ({}):\n{}\nCela est irréversible. Vous pouvez d’abord faire une simulation. Continuer ?",
        tr: "Seçilen bu öğeler kalıcı olarak kaldırılacak ({}):\n{}\nBu işlem geri alınamaz. İsterseniz önce deneme çalıştırabilirsiniz. Devam edilsin mi?",
        tw: "將永久移除所選項目（{}）：\n{}\n此操作無法復原。可以先執行試執行。要繼續嗎？",
        uk: "Вибрані елементи буде видалено безповоротно ({}):\n{}\nСкасувати це неможливо. Спершу можна виконати пробний запуск. Продовжити?",
        pl: "Te wybrane elementy zostaną trwale usunięte ({}):\n{}\nNie można tego cofnąć. Najpierw możesz wykonać próbę na sucho. Kontynuować?",
        n,
        list.join("\n")
    )
}

impl App {
    pub(crate) fn act_purge(&self, key: Option<&str>, act: Act) {
        let res = match act {
            Act::PurgeScan => purge::scan(),
            Act::PurgeDry => purge::dry(),
            Act::PurgeApply => {
                let st = purge::snapshot();
                if st.sel.is_empty() {
                    purge::apply().map(|_| ())
                } else if !self.confirm(&confirm_text(&st)) {
                    return;
                } else {
                    purge::apply()
                }
            }
            Act::PurgeToggle => {
                if let Some(k) = key.and_then(|k| k.strip_prefix("purge:")) {
                    if k != "scan" && k != "dry" && k != "apply" {
                        purge::toggle(k);
                    }
                }
                Ok(())
            }
            _ => return,
        };
        match res {
            Ok(()) => {
                let msg = t!("Выполняется…", "Running…", ar: "جارٍ التنفيذ…", ja: "実行中…", pt: "Em execução…", zh: "正在执行…", es: "En curso…", de: "Läuft…", fr: "En cours…", tr: "Çalışıyor…", tw: "執行中…", uk: "Виконується…", pl: "Trwa…");
                match act {
                    Act::PurgeToggle => {}
                    _ => self.toast(msg),
                }
            }
            Err(e) => self.toast(e.as_str()),
        }
        self.rebuild();
    }
}
