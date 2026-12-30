//! Действия со службами: запуск/остановка, смена типа запуска и отмена смены.
use super::*;

impl App {
    pub(super) fn act_service(&self, row: &Row, act: Act) {
        let n = row.aux.clone();
        match act {
            Act::SvcStart | Act::SvcStop => self.run_service(&n, act == Act::SvcStart),
            Act::SvcStartType(kind) => self.set_service_kind(&n, kind),
            Act::SvcUndo => self.undo_service_kind(&n),
            _ => {}
        }
    }

    fn run_service(&self, n: &str, start: bool) {
        self.toast(&match sys::service_ctl(n, start) {
            Ok(()) => tf!("Служба {n}: команда отправлена", "Service {n}: command sent", ar: "الخدمة {n}: أُرسل الأمر", ja: "サービス {n}: コマンドを送信しました", pt: "Serviço {n}: comando enviado", zh: "服务 {n}：命令已发送", es: "Servicio {n}: orden enviada", de: "Dienst {n}: Befehl gesendet", fr: "Service {n} : commande envoyée", tr: "Hizmet {n}: komut gönderildi", tw: "服務 {n}：已傳送命令", uk: "Служба {n}: команду надіслано", pl: "Usługa {n}: polecenie wysłane"),
            Err(5) => tf!("Служба {n}: отказано в доступе — запустите от администратора", "Service {n}: access denied - run as administrator", ar: "الخدمة {n}: رُفض الوصول - شغّله كمسؤول", ja: "サービス {n}: アクセスが拒否されました。管理者として実行してください", pt: "Serviço {n}: acesso negado - execute como administrador", zh: "服务 {n}：拒绝访问——请以管理员身份运行", es: "Servicio {n}: acceso denegado; ejecuta como administrador", de: "Dienst {n}: Zugriff verweigert - als Administrator ausführen", fr: "Service {n} : accès refusé — exécutez en tant qu’administrateur", tr: "Hizmet {n}: erişim reddedildi; yönetici olarak aç", tw: "服務 {n}：存取被拒——請以系統管理員身分執行", uk: "Служба {n}: відмовлено в доступі — запустіть від імені адміністратора", pl: "Usługa {n}: odmowa dostępu — uruchom jako administrator"),
            Err(e) => tf!("Служба {n}: ошибка Win32 {e}", "Service {n}: Win32 error {e}", ar: "الخدمة {n}: خطأ Win32 {e}", ja: "サービス {n}: Win32 エラー {e}", pt: "Serviço {n}: erro Win32 {e}", zh: "服务 {n}：Win32 错误 {e}", es: "Servicio {n}: error de Win32 {e}", de: "Dienst {n}: Win32-Fehler {e}", fr: "Service {n} : erreur Win32 {e}", tr: "Hizmet {n}: Win32 hatası {e}", tw: "服務 {n}：Win32 錯誤 {e}", uk: "Служба {n}: помилка Win32 {e}", pl: "Usługa {n}: błąd Win32 {e}"),
        });
    }

    fn apply_service_kind(&self, n: &str, kind: u8, prev: u8) -> bool {
        match sys::set_service_start(n, kind) {
            Ok(()) => {
                if let Some(s) = self.data.borrow_mut().svcs.iter_mut().find(|s| s.name == n) {
                    s.start = kind;
                }
                self.toast(&tf!("Служба {n}: тип запуска — {0}", "Service {n}: startup type - {0}", ar: "الخدمة {n}: نوع بدء التشغيل - {0}", ja: "サービス {n}: スタートアップの種類 - {0}", pt: "Serviço {n}: tipo de inicialização - {0}", zh: "服务 {n}：启动类型 - {0}", es: "Servicio {n}: tipo de inicio - {0}", de: "Dienst {n}: Starttyp - {0}", fr: "Service {n} : type de démarrage - {0}", tr: "Hizmet {n}: başlangıç türü - {0}", tw: "服務 {n}：啟動類型 - {0}", uk: "Служба {n}: тип запуску - {0}", pl: "Usługa {n}: typ uruchamiania - {0}", sys::start_label(kind)));
                if prev != sys::START_UNKNOWN && prev != kind {
                    sys::record_undo(n, prev);
                }
                true
            }
            Err(5) => {
                self.toast(&tf!("Служба {n}: отказано в доступе — запустите от администратора", "Service {n}: access denied - run as administrator", ar: "الخدمة {n}: رُفض الوصول - شغّله كمسؤول", ja: "サービス {n}: アクセスが拒否されました。管理者として実行してください", pt: "Serviço {n}: acesso negado - execute como administrador", zh: "服务 {n}：拒绝访问——请以管理员身份运行", es: "Servicio {n}: acceso denegado; ejecuta como administrador", de: "Dienst {n}: Zugriff verweigert - als Administrator ausführen", fr: "Service {n} : accès refusé — exécutez en tant qu’administrateur", tr: "Hizmet {n}: erişim reddedildi; yönetici olarak aç", tw: "服務 {n}：存取被拒——請以系統管理員身分執行", uk: "Служба {n}: відмовлено в доступі — запустіть від імені адміністратора", pl: "Usługa {n}: odmowa dostępu — uruchom jako administrator"));
                false
            }
            Err(e) => {
                self.toast(&tf!("Служба {n}: ошибка Win32 {e}", "Service {n}: Win32 error {e}", ar: "الخدمة {n}: خطأ Win32 {e}", ja: "サービス {n}: Win32 エラー {e}", pt: "Serviço {n}: erro Win32 {e}", zh: "服务 {n}：Win32 错误 {e}", es: "Servicio {n}: error de Win32 {e}", de: "Dienst {n}: Win32-Fehler {e}", fr: "Service {n} : erreur Win32 {e}", tr: "Hizmet {n}: Win32 hatası {e}", tw: "服務 {n}：Win32 錯誤 {e}", uk: "Служба {n}: помилка Win32 {e}", pl: "Usługa {n}: błąd Win32 {e}"));
                false
            }
        }
    }

    fn set_service_kind(&self, n: &str, kind: u8) {
        if kind == 4 {
            let ask = tf!("Служба {n} будет отключена: после перезагрузки она не запустится. Продолжить? Изменение можно отменить в меню строки.", "Service {n} will be disabled: it will not start after reboot. Continue? You can undo this from the row menu.", ar: "سيتم تعطيل الخدمة {n}: لن تبدأ بعد إعادة التشغيل. هل تريد المتابعة؟ يمكنك التراجع من قائمة الصف.", ja: "サービス {n} を無効にします。再起動後に開始されません。続行しますか？行のメニューから元に戻せます。", pt: "O serviço {n} será desativado: não iniciará após reiniciar. Continuar? Você pode desfazer no menu da linha.", zh: "服务 {n} 将被禁用：重启后不会启动。是否继续？可在行菜单中撤销。", es: "El servicio {n} se deshabilitará: no se iniciará tras reiniciar. ¿Continuar? Puedes deshacerlo en el menú de la fila.", de: "Dienst {n} wird deaktiviert: Nach einem Neustart startet er nicht. Fortfahren? Die Änderung lässt sich im Zeilenmenü rückgängig machen.", fr: "Le service {n} sera désactivé : il ne démarrera pas après redémarrage. Continuer ? Vous pouvez annuler depuis le menu de la ligne.", tr: "Hizmet {n} devre dışı bırakılacak: yeniden başlatmadan sonra başlamayacak. Devam edilsin mi? Satır menüsünden geri alabilirsiniz.", tw: "服務 {n} 將被停用：重新開機後不會啟動。是否繼續？可在列功能表中復原。", uk: "Службу {n} буде вимкнено: після перезавантаження вона не запуститься. Продовжити? Зміну можна скасувати в меню рядка.", pl: "Usługa {n} zostanie wyłączona: po ponownym uruchomieniu nie wystartuje. Kontynuować? Zmianę można cofnąć w menu wiersza.");
            if !self.confirm(&ask) {
                return;
            }
        }
        let prev = sys::service_start(n);
        self.apply_service_kind(n, kind, prev);
    }

    fn undo_service_kind(&self, n: &str) {
        match sys::pop_undo(n) {
            Some(prev) => {
                self.apply_service_kind(n, prev, sys::START_UNKNOWN);
            }
            None => self.toast(&tf!("Служба {n}: отменять нечего", "Service {n}: nothing to undo", ar: "الخدمة {n}: لا شيء للتراجع عنه", ja: "サービス {n}: 元に戻す変更はありません", pt: "Serviço {n}: nada para desfazer", zh: "服务 {n}：没有可撤销的更改", es: "Servicio {n}: nada que deshacer", de: "Dienst {n}: nichts rückgängig zu machen", fr: "Service {n} : rien à annuler", tr: "Hizmet {n}: geri alınacak bir şey yok", tw: "服務 {n}：沒有可復原的變更", uk: "Служба {n}: нічого скасовувати", pl: "Usługa {n}: nie ma czego cofnąć")),
        }
    }
}
