<p align="center"><img src="assets/logo.svg" alt="WinRust" width="120"></p>

<h1 align="center">WinRust</h1>

<p align="center"><b>Twój Windows bez zbędnych dodatków.</b><br>Pasek zadań, Eksplorator plików, wyszukiwanie plików i Menedżer zadań napisane od nowa w Rust: natywne, małe i szybkie.</p>

<p align="center">
  <a href="https://github.com/HuhDept/WinRust/releases/latest"><img src="https://img.shields.io/github/v/release/HuhDept/WinRust?style=for-the-badge&logo=github&label=release&color=B7410E" alt="Najnowsze wydanie"></a>
  <a href="https://github.com/HuhDept/WinRust/releases"><img src="https://img.shields.io/github/downloads/HuhDept/WinRust/total?style=for-the-badge&label=downloads&color=0078D4" alt="Pobrania"></a>
  <a href="https://trendshift.io/repositories/364300?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-364300"><picture><source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/364300/daily?language=Rust&amp;theme=dark"><img src="https://trendshift.io/api/badge/trendshift/repositories/364300/daily?language=Rust" alt="WinRust | Trendshift" width="127" height="28"></picture></a>
  <a href="https://github.com/HuhDept/WinRust/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/HuhDept/WinRust/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=build" alt="Kompilacja"></a>
  <a href="https://discord.gg/5H4r7kBsxP"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4?style=flat-square" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-6E5494?style=flat-square" alt="Bez .NET, bez Electron">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-555?style=flat-square" alt="Licencja">
  <a href="https://github.com/HuhDept/WinRust/stargazers"><img src="https://img.shields.io/github/stars/HuhDept/WinRust?style=flat-square&logo=github&color=E3B341" alt="Gwiazdki"></a>
</p>

<p align="center">
  <a href="https://github.com/HuhDept/WinRust/releases/latest"><b>Pobierz WinRust.exe</b></a> ·
  <a href="#install">Instalacja</a> ·
  <a href="#what-gets-installed">Co w środku</a> ·
  <a href="#benchmark">Benchmarki</a> ·
  <a href="#community">Społeczność</a> ·
  <a href="https://discord.gg/5H4r7kBsxP">Discord</a> ·
  <a href="CODE_SIGNING.md">Polityka podpisywania kodu</a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a> · <b>Polski</b></p>

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Pulpit WinRust w stylu Normal: Rust Explorer i Ustawienia na niebiesko-pomarańczowej tapecie, a na dole pasek z ikonami aplikacji, CPU i pamięcią" width="100%"></p>

> [!WARNING]
> **Przeczytaj najpierw.** WinRust wyłącza Windows Search, ukrywa pasek zadań i może wyłączyć Eksplorator jako powłokę. Plik exe nie jest podpisany kodem, więc SmartScreen wyświetli ostrzeżenie. Instalator najpierw próbuje utworzyć punkt przywracania (Windows tworzy go tylko przy włączonej Ochronie systemu, najwyżej raz na 24 godziny), więc najpierw wypróbuj go na zapasowym komputerze lub maszynie wirtualnej.
>
> Pobieraj tylko z [GitHub Releases](https://github.com/HuhDept/WinRust/releases); `winrust.com` nie należy do nas.

> [!IMPORTANT]
> **Informacja o trenowaniu AI.** Nie pozwalamy Anthropic trenować na WinRust ani na niczym, co tworzymy. Obejmuje to kod, dokumentację, zgłoszenia, pull requesty i komentarze. Pełne oświadczenie przeczytasz w [ANTHROPIC-AI-TRAINING-REFUSAL.md](ANTHROPIC-AI-TRAINING-REFUSAL.md).

<details>
<summary><b>Spis treści</b></summary>

- [Dlaczego WinRust](#why-winrust)
- [Zobacz to](#see-it)
- [Instalacja](#install)
- [Ostrzeżenia antywirusów](#antivirus-warnings)
- [Usuwanie](#remove)
- [Co zostanie zainstalowane](#what-gets-installed)
- [Style](#styles)
- [Benchmark](#benchmark)
- [Społeczność](#community)
- [Historia gwiazdek](#star-history)
- [Współtwórcy](#contributors)
- [Dla programistów](#for-developers)
- [WinRust Store](#winrust-store)
- [Licencja](#license)

</details>

## <a id="why-winrust"></a>Dlaczego WinRust

<p align="center"><b>185×</b> szybsze wyszukiwanie · <b>46 MB</b> pamięci powłoki · <b>13</b> stylów · <b>15</b> języków</p>

<table>
<tr>
<td width="33%" valign="top"><b>Szybki</b><br>Okno folderu otwiera się w 60 ms zamiast 420 ms; wyszukiwanie na całym dysku C: zajmuje 45 ms (<a href="#benchmark">pomiary</a>).</td>
<td width="33%" valign="top"><b>Lekki</b><br>Cała powłoka zajmuje 46 MB pamięci; explorer.exe zajmował 366 MB.</td>
<td width="33%" valign="top"><b>Natywny</b><br>Małe programy Win32: bez .NET, bez Electron.</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Odwracalny</b><br>Każda wartość jest zapisywana przed zmianą i przywracana przy odinstalowaniu. Jeden przycisk usuwa wszystko.</td>
<td width="33%" valign="top"><b>Twój</b><br>Trzynaście stylów i zapisane wyglądy, w tym dok Liquid Glass Oxid (BETA), dowolny kolor, pasek na dowolnej krawędzi, 15 języków.</td>
<td width="33%" valign="top"><b>Razem</b><br>Pomoc, pomysły i konfiguracje po angielsku i rosyjsku na <a href="https://discord.gg/5H4r7kBsxP">Discordzie</a>.</td>
</tr>
</table>

## <a id="see-it"></a>Zobacz to

<table>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/explorer.webp" alt="Rust Explorer w motywie Normal ze kartami, Szybkim dostępem, dyskami i folderem WinRustDemo"><br><sub><b>Rust Explorer</b> · Karty, Szybki dostęp i uporządkowany folder projektu</sub></td>
<td width="50%" valign="top"><img src="docs/screenshots/task-manager.webp" alt="Strona Wydajność Menedżera zadań WinRust z wykresem CPU, pamięcią, dyskami, Ethernetem i GPU w motywie Normal"><br><sub><b>Menedżer zadań</b> · Strona Wydajność z CPU, pamięcią, dyskami, Ethernetem i GPU</sub></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/settings.webp" alt="Przegląd Ekran i system w Ustawieniach WinRust z nawigacją boczną i kartami Ekran, Dźwięk, Zasilanie i pamięć, Sieć, Windows Update i Zabezpieczenia"><br><sub><b>Ustawienia</b> · Nawigacja boczna i przegląd Ekran i system</sub></td>
<td width="50%" valign="top"><img src="docs/screenshots/personalization.webp" alt="Strona Personalizacja w Ustawieniach WinRust z podglądami wszystkich 13 stylów"><br><sub><b>Personalizacja</b> · Wszystkie 13 stylów, własne kolory, język</sub></td>
</tr>
</table>

## <a id="install"></a>Instalacja

1. Pobierz `WinRust.exe` z [najnowszego wydania](https://github.com/HuhDept/WinRust/releases/latest) (Windows 10/11, x64).
2. Uruchom go jako administrator.
3. Okno jest małym pulpitem: każde okno na nim i pasek zadań to komponent. Kliknij te, których chcesz, i naciśnij **Install**. W systemie bez WinRust analiza dysku, przeglądarka zdjęć i Ustawienia są już zaznaczone: niczego w Windows nie zastępują ani nie usuwają. Kliknij zainstalowany komponent, aby go usunąć. Zanim cokolwiek w Windows zostanie zastąpione lub usunięte, instalator mówi, co się zmieni, i pyta o zgodę. Komponenty są instalowane we właściwej kolejności; ten, który się nie powiedzie lub zostanie pominięty, nie zatrzymuje pozostałych, a każde okno na końcu pokazuje własny wynik.

**Najpierw wypróbuj:** gdy nic nie jest zainstalowane, okno ma opcję **Try for 15 minutes without installing**: pasek, Menu Start i szybkie ustawienia działają z folderu tymczasowego, a po zamknięciu wraca pasek zadań Windows. Nic nie zostaje zainstalowane.

<details>
<summary><b>Aktualizacje, język i inne uwagi dotyczące instalacji</b></summary>

Windows Search jest opcjonalny: w odchudzonym Windows (na przykład w obrazie LTSC bez usługi Windows Search) ten krok jest pomijany z ostrzeżeniem, zamiast przerywać instalację.

Jeśli UAC poprosi o hasło **innego administratora**, ustawienia użytkownika (wpisy startowe, zadania harmonogramu, profil PowerShell, uprawnienia wyszukiwania) nadal trafiają do zalogowanego użytkownika, a nie do administratora, którego dane wpisano. Jeśli instalator nie potrafi ustalić, kto to jest, zatrzymuje się przed zmianą czegokolwiek.

**Aktualizacje automatyczne:** po pierwszej instalacji zadanie harmonogramu `WinRust-update` (działa jako SYSTEM, bez monitu UAC) sprawdza najnowsze wydanie przy uruchomieniu i co godzinę, gdy jest połączenie z siecią (oraz w tle uruchamia 30-dniowe czyszczenie kwarantanny `rs-du`). Pobiera nowy `WinRust.exe` (i każdy program, który wydanie dostarcza osobno), sprawdza każdy plik względem manifestu podpisanego kluczem projektu (podmienione lub niepodpisane wydanie jest odrzucane); nowy `WinRust.exe` zastępuje wtedy zainstalowane programy różniące się od tych, które zawiera. Zastępowane są tylko pliki już zainstalowane. Działający program przełącza się na nową wersję przy następnym uruchomieniu (logowanie lub ponowne uruchomienie komputera). Log: `%ProgramData%\plugin-launcher\install.log` (linie `autoupdate:`). Aby to wyłączyć, wyłącz zadanie `WinRust-update` w Harmonogramie zadań; **Remove WinRust** usuwa je.

**Najnowsze scalone kompilacje:** każdy push do `main` przesyła artefakty **`WinRust`** (x64) i **`WinRust-arm64`** w zakładce **Actions → `build`**, jeśli chcesz poprawki przed następnym wydaniem.

**Ręczna aktualizacja:** pobierz nowy `WinRust.exe` ze strony wydań, uruchom jako administrator i naciśnij **Update…** na pierwszej stronie (pokazywanej, gdy co najmniej jeden zainstalowany komponent różni się od instalatora): różniące się komponenty są zaznaczone, odznacz te, które mają zostać bez zmian, i naciśnij **Update**. Ustawienia i zapisane oryginalne wartości Windows pozostają.

Instalator jest po angielsku. W jego rogu znajduje się lista wyboru języka — English, Русский, 日本語, Português (Brasil), 简体中文, Čeština, Español, Deutsch, Français, Türkçe, 繁體中文（台灣）, 한국어, Українська, العربية (tekst bez tłumaczenia wyświetla się po angielsku); ta sama lista jest pod ikoną zębatki na pasku (**Bar settings → Language**), a rust-settings ma ją na stronie Personalizacja (**Interface language**). Wybór jest zapisywany w `%ProgramData%\WinRust\lang.txt` (`en`, `ru`, `ja`, `pt`, `zh`, `cs`, `es`, `de`, `fr`, `tr`, `zh-TW`, `ko`, `uk`, `ar`); każdy działający program WinRust przełącza się w ciągu sekundy, bez restartu (okno, które tworzy część tekstów przy otwieraniu, na przykład menu lub nagłówki kolumn, pokazuje je w nowym języku przy następnym otwarciu).

</details>

## <a id="antivirus-warnings"></a>Ostrzeżenia antywirusów

Niektóre programy antywirusowe (Kaspersky, ESET, kilka silników na VirusTotal) oznaczają `WinRust.exe` lub usuwają jeden z programów, które rozpakowuje. To heurystyczne domysły, a nie znany podpis złośliwego oprogramowania. WinRust wygląda dla nich podejrzanie, ponieważ:

- plik exe nie jest jeszcze podpisany kodem;
- zawiera swoje programy w jednym pliku i rozpakowuje je podczas instalacji;
- robi to, co musi robić zamiennik powłoki: uruchamia swoje programy przy logowaniu przez zadania harmonogramu, nasłuchuje skrótów z klawiszem Win, zatrzymuje Eksplorator i Windows Search.

Aby sprawdzić, co pobrano:

- `Get-FileHash WinRust.exe` musi zgadzać się z hashem w `manifest.txt` z tego samego wydania (podpisanym kluczem projektu; autoaktualizator sprawdza ten sam plik);
- cały kod źródłowy jest w tym repozytorium, a CI kompiluje i testuje każdy push.

Jeśli instalator mówi, że plik został usunięty, zabrał go antywirus: przywróć go z kwarantanny i zgłoś to producentowi jako fałszywy alarm (większość ma do tego formularz na stronie).

## <a id="remove"></a>Usuwanie

- **Remove WinRust** na pierwszej stronie instalatora cofa wszystko: Windows Search, pasek zadań, Eksplorator i usługi wracają.
- Bez instalatora (na przykład gdy antywirus go usunął): **Settings → Apps → Installed apps → WinRust → Uninstall** robi to samo co Remove WinRust.
- Po jednym pluginie naraz: `plugin-launcher uninstall <plugin>` (zobacz [Wiersz polecenia](#command-line)).
- **Jeśli ekran zostanie bez paska zadań lub pulpitu:** naciśnij Ctrl+Alt+Del → Menedżer zadań → Uruchom nowe zadanie → `explorer.exe`, następnie uruchom instalator i naciśnij Remove WinRust.

Przy odinstalowaniu `rust-explorer` przywraca wartości uruchamiania usług i próg grupowania svchost zapisane przed instalacją. Usługi, których ustawienia uruchamiania zostały zmienione, wracają także do stanu działania lub zatrzymania zapisanego przed zmianą. Starsze instalacje mogą przywrócić tylko wartości, które zapisały.

## <a id="what-gets-installed"></a>Co zostanie zainstalowane

<details>
<summary><b>rust-search</b> · Wyszukiwanie plików na wszystkich dyskach NTFS, Alt+Space</summary>
<br>

Z topbar Win+R otwiera tryb Uruchom: historia, dopełnianie folderów (Tab), Ctrl+Shift+Enter uruchamia jako administrator. Win+S i Win+Q także otwierają wyszukiwanie. Natychmiastowe wiersze nad plikami: kalkulator (`2+2*2`, Enter kopiuje), narzędzia i ustawienia Windows po nazwie, `kill <name>` kończy program, polecenia twoich modów. **Sklep modów** jest przypięty na górze Menu Start (albo wpisz `mods`): mody społeczności w języku modów WinRust (skróty klawiszowe, polecenia wyszukiwania, timery, reakcje na okna / baterię / schowek, widżety na pasku, rozwijanie tekstu; w piaskownicy, z uprawnieniami pokazywanymi przed instalacją), oznaczone **✓ Checked by a moderator**, gdy sprawdzone i podpisane ([zrób własny](mods/README.md)). Aby wykluczyć foldery z wyników, wpisz je w `%APPDATA%\WinRust\search-exclude.txt`, po jednym w wierszu: `D:\Builds` (ten folder i wszystko w nim), `W:` (cały dysk) lub `node_modules` (pliki lub foldery o tej nazwie w dowolnym miejscu); następne wyszukiwanie użyje tego pliku. Aby przestać indeksować dysk, wyłącz jego zadanie `rs-search-<letter>` w Harmonogramie zadań (administrator): ponowna instalacja i aktualizacja zostawiają je wyłączone. Wyszukuj w plikach za pomocą `text:phrase *.rs C:\folder` (rozszerzenia i folder są opcjonalne; domyślnie: twój profil użytkownika): czyta zwykły tekst, dokumenty PDF i Office, najpierw pliki ostatnio zmienione. Nie ma indeksowania w tle: pierwsze wyszukiwanie czyta pliki i może trwać minuty (antywirus skanuje każdy podczas otwierania), kolejne zajmują sekundy. To, czego się nauczyło, jest przechowywane w `%LOCALAPPDATA%\rs-search\content.bin` (kilkaset MB dla setek tysięcy plików).

**Co zmienia w Windows:** Wyłącza usługę Windows Search, blokuje SearchHost.exe, ukrywa pole wyszukiwania na pasku zadań

</details>

<details>
<summary><b>rtaskmgr-win32</b> · Menedżer zadań (Ctrl+Shift+Esc go otwiera)</summary>
<br>

**Co zmienia w Windows:** `taskmgr.exe` jest przekierowywany do niego (plik systemowy pozostaje nietknięty). Instaluje też **rs-du**, czyściciel dysku (jego 30-dniowa kwarantanna jest czyszczona w tle przez godzinowe zadanie aktualizacji, a `--restore` / `--purge` bez litery dysku obejmują każdy dysk). Ustawienia pozwalają też wyłączyć potwierdzenie przed zakończeniem wielu procesów lub drzewa procesów. Strona **Speed** ma opcjonalne, odwracalne przełączniki: profile Game / Work (zatrzymują usługi w tle, zamykają launchery lub aplikacje synchronizujące, uruchamiają je ponownie; gdy Game jest włączony, programy w tle obciążające rdzeń CPU dostają tryb wydajności), czyszczenie pamięci podręcznej standby (teraz lub automatycznie, gdy działa topbar), uciszanie zminimalizowanych programów (tryb wydajności i niższy priorytet pamięci, gdy działa topbar, pełna prędkość po przywróceniu okna), blokowanie Menu Start Windows, widżetów i procesów Phone Link, jedno tygodniowe `winget upgrade` zamiast aktualizatorów innych firm, wykluczenia Defendera dla pamięci podręcznych kompilacji i bibliotek gier, szybszy NTFS (bez czasów ostatniego dostępu, bez nazw 8.3), plik hosts blokujący reklamy, mniej pracy w tle (aplikacje Store poza tłem, bez udostępniania aktualizacji peer-to-peer, bez opóźnienia startu, zaplanowane skanowania Defendera z niskim priorytetem) oraz wyłączanie zabezpieczeń opartych na wirtualizacji / integralności pamięci (szybsze gry, słabsza ochrona jądra; najpierw pyta). **Startup** wymienia też zadania logowania/startu i usługi autostartu innych firm, z tym, jak bardzo każda spowolniła ostatnie starty (własny dziennik startu Windows). **What's slow** pokazuje czas sterowników (DPC/przerwania), zawieszone okna, wolne dyski i czasy startu. Odinstalowanie wszystko to cofa

</details>

<details>
<summary><b>topbar</b> · Pasek w stylu Windows 11: okna, zegar, głośność, menu</summary>
<br>

Powiadomienia pop-up bez Eksploratora; Search, Task View i zębatkę można ukryć; szerokie pole wyszukiwania, rozmiar tekstu i przycisk klawiatury dotykowej. Nowe opcje: wyśrodkowany rząd aplikacji; każdy pasek pokazujący tylko okna swojego monitora; podglądy po kliknięciu dla kilku okien; PrtSc przechwytujący region; brak podglądu Alt+Tab i banera sklepu. Kliknięcie powiadomienia pokazuje jego pełny tekst, a lista sieci ma przycisk VPN. Od v0.8.7: podgląd przyciągania podczas przeciągania, Win+strzałki bez Eksploratora, wirtualne pulpity z przycisku Task View, listy skoków aplikacji, pliki upuszczone na przycisk aplikacji otwierają się w niej, kafelek VPN i mikser głośności w szybkich ustawieniach, kalendarz pod datą wyspy, pytanie przed zablokowaniem, uśpieniem lub wyłączeniem, opcjonalny przycisk Kosza i widżet GPU, rozmiar ikon w zasobniku i odstępy ikon. Win+Shift+S otwiera pasek narzędzi: przechwyć obszar, okno lub cały ekran, jako zrzut ekranu lub wideo; Win+Shift+R rozpoczyna i kończy nagrywanie (MP4 z dźwiękiem komputera i, jeśli włączysz, mikrofonem, w `Videos\Screen Recordings`).

**Co zmienia w Windows:** Ukrywa standardowy pasek zadań. Instaluje też **reshell** (skróty: Win+Ctrl+1/2/3 i Win+\` przełączają pulpity (Win+1..9 otwierają przyciski aplikacji paska), Win+D pokazuje pulpit, Win+I otwiera Ustawienia, Win+E menedżer plików; przywraca pasek zadań, jeśli pasek się wysypie), **rs-du**, oraz blok w twoim profilu PowerShell (`zoxide`, `grep`=rg, `ll`=eza, `cat`=bat; nic nie robi, jeśli ich brak). Gdy zainstalowany jest też **rust-settings**, **Bar settings** otwiera stronę **Topbar** w Ustawieniach WinRust (układ 8 kart, podgląd na żywo, natywny edytor menu paska oraz przełączniki widoczności zegara/ikony dźwięku). Bez **rust-settings** zębatka (lub **Bar settings** w menu kontekstowym paska) otwiera samodzielne okno ustawień z sekcjami po lewej: Motyw i kolory (styl, dowolny kolor paska i okien WinRust, przezroczystość paska), Zapisane wyglądy (zapisuj własne wyglądy i przełączaj się między nimi), Pozycja i rozmiar (dolna / górna / lewa / prawa krawędź, automatyczne ukrywanie, rozmiar paska, ikon i tekstu), Przyciski na pasku (wyśrodkowane lub na lewym końcu jak w Windows 10, Start w skrajnym lewym rogu, które przyciski są widoczne), Okna i powiadomienia (przyciąganie, kafelkowanie, pasek na każdym monitorze, Alt+Tab), Język i Reset; zmiany działają od razu, klawiatura też działa (strzałki, Enter, Tab, Esc). Przyciski aplikacji można zmieniać kolejność przez przeciąganie. Także: Menu Start grupuje aplikacje według folderu w menu Start (przypięte aplikacje zostają na górze, reszta pozostaje na liście); przy włączonym szerokim polu wyszukiwania piszesz w nim, a wyniki otwierają się nad nim; wbudowane widżety CPU i pamięci; pasek każdego dodatkowego monitora może pokazywać własne ikony zasobnika; kliknięcie środkowym przyciskiem podczas przeciągania okna wysyła je na następny monitor. Instaluje też [View Bar Spotify](plugins/view-bar-spotify/README.md), widżet teraz granego na pasku (`viewbar` go otwiera, `viewbar off` zamyka).

</details>

<details>
<summary><b>rust-explorer</b> · Menedżer plików z kartami i pulpit</summary>
<br>

Kosz, WSL i OneDrive w lewym panelu; Otwórz w terminalu / VS Code; opcjonalnie wszystkie foldery w jednym oknie; kopiowanie plików z telefonów i do nich. F11 pełny ekran, Ctrl+Y ponów, usuwanie do Kosza w tle, listy udziałów `\\server`, przypinanie folderów sieciowych, zapisywanie i przywracanie układów ikon pulpitu, menu przeciągania prawym przyciskiem (z potwierdzeniem dla Kosza i plików wykonywalnych) oraz monity o odblokowanie BitLocker dla zablokowanych dysków.

**Co zmienia w Windows:** Foldery i dyski otwierają się w nim; **Eksplorator przestaje być powłoką** (wraca sam, jeśli topbar zawiedzie). W świeżych instalacjach dostosowuje ustawienia uruchamiania InventorySvc i DoSvc oraz próg grupowania svchost, gdy ich wartości można zapisać w kopii. Własny kopiujący (kilka plików naraz na dyskach SSD, bez buforowania dla dużych plików, postęp w linii stanu) i prawe kliknięcie **Compress to ZIP** (wszystkie rdzenie) / **Extract here** (ZIP i 7z), nasz własny silnik ZIP; plik `.zip` otwiera się jak folder (przeglądanie, kopiowanie na zewnątrz, otwieranie plików z niego). „Show in folder” z innych programów wybiera plik (dla typowych folderów: Pobrane, Dokumenty, Pulpit, Obrazy, Muzyka, Wideo i przypiętych, także gdy nie ma otwartego okna); działa przycisk myszy wstecz / dalej; prawe kliknięcie pulpitu ukrywa lub skaluje jego ikony i tekst albo otwiera ustawienia ekranu i Personalizację; menu pulpitu i folderów otwierają też cmd lub PowerShell jako administrator w tym folderze; telefony i kamery pojawiają się w Portable devices (przeglądanie, otwieranie plików). Wymaga topbar

</details>

<details>
<summary><b>rust-explorer-app</b> · Tylko menedżer plików rust-explorer, obok zwykłego paska zadań Windows („WinRust Explorer” w Menu Start); topbar nie jest potrzebny</summary>
<br>

**Co zmienia w Windows:** Nic poza plikiem i skrótem

</details>

<details>
<summary><b>wiztree</b> · Mapa użycia dysku („WinRust Disk” w Menu Start)</summary>
<br>

**Co zmienia w Windows:** Nic poza plikiem i skrótem

</details>

<details>
<summary><b>photoview</b> · Szybka przeglądarka zdjęć</summary>
<br>

**Co zmienia w Windows:** Dodaje go do „Open with” (nie staje się domyślnym)

</details>

<details>
<summary><b>wintools</b> · Własny Notatnik, Kalkulator, Edytor rejestru, Podgląd zdarzeń, Menedżer urządzeń, Zarządzanie dyskami, odtwarzacz multimedialny i powiadomienia pop-up</summary>
<br>

Zarządzanie dyskami formatuje, zmienia rozmiar, tworzy i usuwa tylko wolumeny niesystemowe; powiadomienia pokazują tylko swoje

**Co zmienia w Windows:** Podąża za wybranym stylem WinRust. Zastępuje Notatnik, Kalkulator, regedit, Podgląd zdarzeń, Menedżer urządzeń, Zarządzanie dyskami i Windows Media Player przez IFEO; odinstalowanie przywraca je

</details>

<details>
<summary><b>rust-settings</b> · Ustawienia w Rust</summary>
<br>

Ustawienia w Rust: ekran (rozdzielczość, częstotliwość odświeżania), dźwięk (głośność), plan zasilania i miejsce na dysku, głośność i wybór urządzenia dla aplikacji, nocne światło, ustawienia **Topbar** (gdy `topbar` jest zainstalowany), rozmieszczenie ekranów przez przeciąganie, karty sieciowe, Wi-Fi na każdej karcie (hasło lub 802.1X), VPN i proxy, hotspot mobilny (nazwa, hasło), Bluetooth, aplikacje, Windows Update, czyszczenie dysku, motyw, przegląd skrótów, informacje. Strona **Right-click menu** wyłącza to, co programy dodają do tego menu (odwracalne, działa po restarcie menedżera plików). Przesyłanie plików przez Bluetooth, dane odebrane i wysłane na kartę oraz programy z rozmiarem i datą instalacji. Strona **Security** pokazuje stan antywirusa i zapory, uruchamia skanowanie szybkie, pełne lub folderu, aktualizuje definicje wirusów, wymienia ostatnie wykrycia oraz stan SmartScreen, integralności pamięci, Secure Boot i TPM; wyłączenie ochrony otwiera własne okno Windows. **Tapety na żywo:** strona Personalizacja wymienia twoje subskrypcje wideo Wallpaper Engine i odtwarza jedną za ikonami pulpitu (na każdy ekran, z głośnością, prędkością, wypełnieniem lub dopasowaniem, pauzą w grach i na pełnym ekranie); sceny i tapety webowe nie są odtwarzane. Także własne wideo (**Add a video…**).

**Terminal w wyglądzie WinRust:** przełącznik na stronie Personalizacja nadaje cmd i PowerShell w Windows Terminal kolory twojego stylu i sprawia, że cmd otwiera się z logo i podsumowaniem systemu (przez wartość AutoRun; wyłączenie przełącznika ją usuwa).

**Co zmienia w Windows:** Nic poza plikiem i skrótem. Win+I i menu paska otwierają to okno zamiast Ustawień Windows (tylko kilka rzadkich stron nadal otwiera systemowe)

</details>

<details>
<summary><b>rust-shortcuts</b> · Ustawienia skrótów (<code>WinRust Shortcuts</code> w Menu Start)</summary>
<br>

Ustawienia skrótów (`WinRust Shortcuts` w Menu Start): przeglądaj i dostosowuj skróty globalne i w oknach dla 6 narzędzi WinRust w rejestrze (`rust-search`, `topbar`, `rust-explorer`, `rtaskmgr-win32`, `photoview`, `wiztree`), z nagrywaniem klawiszy, sprawdzaniem konfliktów, przeładowaniem na żywo i resetowaniem do domyślnych. Celowo wyłączone z `%APPDATA%\WinRust\shortcuts.txt`: standardowe klawisze Windows/okien/powłoki (`Ctrl+C`/`X`/`V`/`A`, `Esc`, `Shift+Delete`, `Alt+Tab`, `Win+1..9` itd.), `wintools`, `rust-settings` oraz skróty modów `rust-search`.

**Co zmienia w Windows:** Nic poza plikiem, skrótem i `%APPDATA%\WinRust\shortcuts.txt`.

</details>

<details>
<summary><b>debloat</b> · Wyłączone: telemetria (także jej zadania harmonogramu), diagnostyka, Copilot, Recall, reklamy w Menu Start, Edge w tle</summary>
<br>

**Co zmienia w Windows:** Usługi, zadania harmonogramu i zasady rejestru; stare wartości są zapisywane i przywracane przy odinstalowaniu. **Tylko z wiersza polecenia:** `install debloat --yes`

</details>

<details>
<summary><b>purge</b> · Usuwa dołączone śmieci jak Tiny11 · <b>NIEODWRACALNE, bez cofnięcia</b></summary>
<br>

Usuwa dołączone śmieci jak Tiny11: Clipchamp, News, Weather, nakładki Xbox, Cortana, Widgets, Skype i inne, plus zadania telemetrii

**Co zmienia w Windows:** **NIEODWRACALNE, bez cofnięcia.** Aplikacje są usuwane dla wszystkich użytkowników i z obrazu; Store, Ustawienia, Menu Start i środowiska uruchomieniowe zostają. Uruchom najpierw `purge.exe`: tylko wyświetla listę. **Tylko z wiersza polecenia:** `install purge --yes` (OneDrive, Edge i aplikacje codziennego użytku, takie jak Outlook i Teams: `purge.exe --apply --onedrive --edge --all`)

</details>

Na pulpicie WinRust kliknij prawym przyciskiem puste miejsce i włącz **Use WinRust theme for icon menus**, aby dopasować najwyższy poziom menu kontekstowego ikon do aktywnego wyglądu. Domyślnie jest wyłączone i działa przy następnym otwarciu menu. Polecenia powłoki i podmenu rozszerzeń zachowują natywne zachowanie; rozszerzenia, które rysują własne elementy, nadal je rysują.

Każda zmiana poza `purge` jest odwracalna: odinstalowanie przywraca wartości, które były wcześniej.

## <a id="styles"></a>Style

Zębatka na lewym końcu paska otwiera **Bar settings**; styl wybrany na stronie **Theme** stosuje się od razu do paska, menedżera plików (rust-explorer) i okna wyszukiwania (Alt+Space):

<table>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/normal.webp" alt="Normal"><br><b>Normal</b><br><sub>Niebieski Windows 11, pasek na dole</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/terminal.webp" alt="Terminal"><br><b>Terminal</b><br><sub>Zieleń na czerni, Consolas, ostre rogi</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/dock.webp" alt="Pływający dok"><br><b>Pływający dok</b><br><sub>Pigułkowy pasek na środku; zmaksymalizowane okna dostają cały ekran, dok zsuwa się nad nie i wraca przy dolnej krawędzi</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/tiling.webp" alt="Kafelkowanie"><br><b>Kafelkowanie</b><br><sub>Cienki pasek na górze, bursztynowy akcent, zaokrąglony jak Normal; „Tile the windows” układa otwarte okna obok siebie</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/road.webp" alt="Biała droga"><br><b>Biała droga</b><br><sub>Jasna kość słoniowa ze złotem: delikatne trójkąty low-poly, część obrysowana złotem, za paskiem, jego panelami i rust-settings</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/ruby.webp" alt="Ruby"><br><b>Ruby</b><br><sub>Głęboki granat z jasnym rubinowym akcentem: gładki gradient od góry do dołu z miękkim połyskiem, za paskiem i jego panelami</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win98.webp" alt="Windows 98"><br><b>Windows 98</b> (BETA)<br><sub>Klasyczna szarość z granatowym akcentem, ostre rogi, Tahoma. Fazowane krawędzie 3D na pasku i Eksploratorze</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win7.webp" alt="Windows 7"><br><b>Windows 7</b><br><sub>Szklany błękit w stylu Aero z białym tekstem</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win11-light.webp" alt="Windows 11 Light"><br><b>Windows 11 Light</b><br><sub>Jasne szarości Windows 11 z niebieskim akcentem</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win11-dark.webp" alt="Windows 11 Dark"><br><b>Windows 11 Dark</b><br><sub>Ciemne szarości Windows 11 z jasnoniebieskim akcentem</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/oxid.webp" alt="Oxid"><br><b>Oxid</b> (BETA; autor: <a href="https://github.com/bloodyhill">@bloodyhill</a>)<br><sub>Dok i panele Liquid Glass renderowane na GPU; szkło można wyłączyć</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/sakura.webp" alt="Sakura"><br><b>Sakura</b><br><sub>Blady róż z miękkim gradientem od różu do lilii</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/lagoon.webp" alt="Lagoon"><br><b>Lagoon</b><br><sub>Głęboka morska zieleń z gradientem od zieleni do błękitu</sub></td>
</tr>
</table>

<details>
<summary><b>Zapisane wyglądy, pliki motywów i przezroczystość podglądu</b></summary>

Okno ustawień ustawia też pozycję paska (dół, góra, lewo lub prawo: boczny pasek pokazuje tylko ikony, a panele otwierają się obok niego), rozmiar ikon i automatyczne ukrywanie. Win+Alt+T kafelkuje otwarte okna.

Aby zmieniać wygląd razem z Windows, otwórz **Saved looks → Follow Windows** i wybierz zapisany wygląd dla **Light** i **Dark**. WinRust używa trybu **app** Windows, także gdy Windows używa różnych trybów aplikacji i systemu. **Use the fixed look** przywraca poprzednie ręczne ustawienia. Wybranie motywu lub bezpośrednie zastosowanie wyglądu też kończy automatyczne przełączanie.

Opcjonalny plik `%ProgramData%\WinRust\windows-looks.txt` zawiera `light=<nazwa zapisanego wyglądu>` i `dark=<nazwa zapisanego wyglądu>`, po jednym w wierszu. Niekompletna para lub usunięty wygląd pozostawia stały wygląd. Przełączanie trybów Windows nie zapisuje zapisanych wyglądów ani plików ręcznego wyglądu.

Wybór jest przechowywany w `%ProgramData%\WinRust\style.txt`.

Dla morskiego pływającego doku dopisz dwie linie z [Mist Teal](assets/themes/mist-teal.txt) do `%ProgramData%\WinRust\themes.txt` (plik tekstowy UTF-8). Otwórz **Bar settings → Saved looks** i wybierz **Mist Teal Light** lub **Mist Teal Dark**.

Włącz **Transparent preview background** w ustawieniach paska (sekcja przezroczystości), aby krawędzie podglądów Alt+Tab i okien na pasku zadań były półprzezroczyste. Karty okien, tytuły i miniatury na żywo pozostają nieprzezroczyste. Opcja jest domyślnie wyłączona i niezależna od **Bar opacity**.

</details>

## <a id="benchmark"></a>Benchmark

Jednorazowe pomiary na jednej maszynie (Windows 11 IoT Enterprise 10.0.26300, RTX 4060 Laptop, NTFS). Traktuj je jako rzędy wielkości, a nie liczby laboratoryjne.

<p align="center"><img src="docs/screenshots/benchmark.webp" alt="Wykres benchmarku WinRust: 185× szybsze wyszukiwanie plików, 64× szybsze pakowanie ZIP, 8× mniej pamięci powłoki i 7× szybsze okna folderów niż w Windows" width="100%"></p>

| Co | Windows | WinRust | Różnica |
|---|---:|---:|---:|
| Wyszukiwanie plików na całym C: (`dir /s` vs rust-search) | 8,340 ms | 45 ms | **185×** |
| Otwarcie okna folderu | 420 ms | 60 ms | **7×** |
| Pamięć powłoki (cztery procesy powłoki vs explorer.exe) | 366 MB | 46 MB | **8×** |
| Spakowanie 5 000 plików do ZIP | 48,4 s | 0,75 s | **64×** |

W skrócie: **o 61–99% szybciej lub mniej w testach rozmiaru/prędkości, tyle samo przy bezczynności CPU i kopiowaniu jednego dużego pliku.**

<details>
<summary><b>Wszystkie wiersze benchmarku, zastrzeżenia i obciążenie w tle</b></summary>

| Co | Windows | WinRust | Różnica |
|---|---|---|---|
| Wyszukiwanie plików (rust-search na całym C: vs `dir /s` w jednym folderze) | 8,340 ms | 45 ms | **185×** · 99,5% szybciej |
| To samo vs `Get-ChildItem -Recurse` | 16,200 – 28,600 ms | 45 ms | **360–636×** · 99,7–99,8% szybciej |
| Otwarcie okna folderu (rust-explorer, mediana z 5 przebiegów) | 420 ms | 60 ms | **7×** · 86% szybciej |
| Pamięć powłoki (topbar + rust-explorer + rs-shell + reshell vs explorer.exe) | 366 MB | 46 MB | **8×** · 87% mniej |
| To samo plus indeks wyszukiwania (53 MB) | 366 MB | 99 MB | **3,7×** · 73% mniej |
| Rozmiar pliku menedżera plików (teraz z ZIP i 7z w środku) | 3 280 KB | 1 284 KB | **2,6×** · 61% mniej |
| Rozmiar pliku menedżera zadań | 5 791 KB | 1 186 KB | **4,9×** · 80% mniej |
| Bezczynny CPU paska (topbar po optymalizacji, % jednego rdzenia) | 0,00–0,10% (explorer) | 0,05–0,10% | porównywalnie z Eksploratorem |
| Kopiowanie 5 000 małych plików, ~160 MB (rust-explorer: IFileOperation, silnik Eksploratora, vs własny kopiujący) | 16,3 s | 2,3 s | **7×** · 86% szybciej |
| Kopiowanie jednego pliku 1 GB (to samo) | 0,58 s | 0,60 s | tyle samo |
| Spakowanie tych samych 5 000 plików do ZIP (`Compress-Archive` vs Compress to ZIP w rust-explorer) | 48,4 s | 0,75 s | **64×** · 98% szybciej |

W skrócie: **o 61–99% szybciej lub mniej w testach rozmiaru/prędkości, tyle samo przy bezczynności CPU i kopiowaniu jednego dużego pliku.** Zastrzeżenia: rs przeszukuje gotowy indeks MFT (płaci za to 53 MB pamięci), podczas gdy `dir` i PowerShell przechodzą dysk od zera; explorer.exe wciąż działał ze swoimi oknami podczas testu, więc zysk pamięci jest nieco zawyżony; Windows Search i standardowego Menedżera zadań nie porównywano. Przebiegi kopiowania i ZIP (`cargo test -p rust-explorer --release bench -- --ignored`) były pojedynczymi przebiegami na świeżo zapisanych danych, więc obie strony czytały z pamięci podręcznej; nasz ZIP był nieco większy (0,9 MB vs 0,7 MB), bo każdy plik jest kompresowany na własnym rdzeniu.

### <a id="background-load"></a>Obciążenie w tle

Programy działające stale, przed i po przebudowie na sterowanie zdarzeniami w v0.5.7, na tej samej maszynie: czas CPU zużyty przez 60 s bezczynnego pulpitu („TotalProcessorTime” procesu), pamięć prywatna i otwarte uchwyty. „Przed” to kompilacja zainstalowana tuż przed przebudową.

| Program | Bezczynny CPU przed | Bezczynny CPU po | Pamięć prywatna przed | po | Uchwyty przed | po |
|---|---|---|---|---|---|---|
| topbar | 6,3 ms/s (0,63% rdzenia) | 0,5 ms/s (0,05%) | 9,2 MB | 7,7 MB | 459 | 426 |
| rs-launcher (Alt+Space, ukryty) | 6,3 ms/s (0,63%) | 0 | 12,7 MB | 1,4 MB | 800 | 110 |
| rs-shell | 2,1 ms/s (0,21%) | 0 | 1,2 MB | 1,3 MB | 95 | 102 |
| rs (usługa indeksu wyszukiwania) | 0 | 0,26 ms/s | 59,6 MB | 56,7 MB | 70 | 70 |

Co się zmieniło: pasek reaguje na zdarzenia okien zamiast dwa razy na sekundę wypisywać każde okno i rysuje tło raz zamiast w każdej klatce; rs-launcher nie odświeża już całej listy procesów co 2 s; rs-shell przestał uruchamiać reg.exe i robić migawek procesów. Wiersz bezczynnego CPU w tabeli powyżej zmierzono inną metodą, przed tymi pracami.

</details>

## <a id="community"></a>Społeczność

<p align="center">
  <a href="https://discord.gg/5H4r7kBsxP"><img src="https://img.shields.io/badge/Discord-WinRust%20community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" height="42"></a>
</p>
<p align="center">Pytania, pomoc, pomysły i twoje konfiguracje: rozmawiaj z innymi użytkownikami i deweloperem po angielsku i rosyjsku.</p>

- **Znalazłeś błąd lub chcesz funkcję?** [Otwórz zgłoszenie](https://github.com/HuhDept/WinRust/issues/new). Podaj wersję Windows i zainstalowane pluginy; jeśli dotyczy to instalatora, załącz koniec `%ProgramData%\plugin-launcher\install.log`. Angielski i rosyjski są w porządku.
- **Pull requesty są mile widziane.** Jedna poprawka lub jedna funkcja na PR, zbudowany i przetestowany (`cargo test --workspace`). Duże PR-y mieszające wiele zmian są trudne do przejrzenia i zostają zamknięte.
- **Tłumaczenia** są w kodzie: makra `t!` / `tf!` w `common/`. Nowy język oznacza dodanie go tam i do każdego tekstu.

## <a id="star-history"></a>Historia gwiazdek

<p align="center">
  <a href="https://star-history.com/#HuhDept/WinRust&amp;Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date&amp;theme=dark">
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date">
      <img alt="Wykres historii gwiazdek dla HuhDept/WinRust" src="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date" width="100%">
    </picture>
  </a>
</p>

## <a id="contributors"></a>Współtwórcy

<p align="center">Dzięki wszystkim, którzy pomagają budować WinRust.</p>
<p align="center">
  <a href="https://github.com/HuhDept/WinRust/graphs/contributors">
    <img src="https://contrib.rocks/image?repo=HuhDept/WinRust" alt="Współtwórcy WinRust">
  </a>
</p>

## <a id="for-developers"></a>Dla programistów

### <a id="how-the-pieces-fit"></a>Jak elementy się łączą

```mermaid
flowchart LR
  installer["WinRust.exe<br/>plugin-launcher"]

  subgraph shell["Shell"]
    topbar["topbar"]
    reshell["ReShell"]
    explorer["rust-explorer"]
    rsshell["rs-shell"]
    search["rust-search"]
    launcher["rs-launcher"]
    oxid["oxid-settings"]
    spotify["view-bar-spotify"]
  end

  subgraph tools["Apps and tools"]
    taskmgr["rtaskmgr-win32"]
    rsdu["rs-du"]
    wiztree["wiztree"]
    photoview["photoview"]
    wintools["wintools"]
    settings["rust-settings"]
    wallpaper["rs-wallpaper"]
    shortcuts["rust-shortcuts"]
  end

  installer --> topbar
  installer --> explorer
  installer --> search
  installer --> taskmgr
  installer --> wintools
  installer --> settings
  installer --> shortcuts
  installer --> wiztree
  installer --> photoview

  topbar --> reshell
  topbar --> rsdu
  topbar --> oxid
  topbar --> spotify
  explorer --> rsshell
  search --> launcher
  taskmgr --> rsdu
  settings --> wallpaper
```

Każdy komponent jest osadzony w jednym instalatorze i instalowany w kolejności zależności. Każdy plugin zapisuje zmieniane wartości Windows, więc odinstalowanie może je przywrócić.

### <a id="layout"></a>Układ

```
src/            instalator (plugin-launcher.exe)
  main.rs         tabela pluginów PLUGINS: nazwa, teksty, para install/uninstall, ikona
  install/        co każdy plugin zmienia i jak jest cofane (jeden plik na plugin)
  cli.rs, ui.rs   wiersz polecenia i okno; oba wywołują te same funkcje instalacji
common/         winrust-common: przełącznik języka (t!/tf!: 15 języków), style i palety UI, parser wyjścia reg.exe, czytnik MFT NTFS
plugins/        źródła każdego pluginu, każdy własny crate
ReShell/        reshell (skróty pulpitu, siatka bezpieczeństwa topbar), dostarczany z topbar
payload.txt     pliki exe osadzone w instalatorze i miejsca, gdzie kompilacja je umieszcza
payload/        te pliki exe po zbudowaniu (nie w git)
scripts/        kompilacja, aktualizacja, wydanie
```
Wszystko to jeden workspace cargo (jeden `Cargo.lock`, każdy exe w `target\release`). `plugins/rust-search` kompiluje się osobno, bo potrzebuje `panic = "unwind"` (zobacz `Cargo.toml`).

### <a id="adding-a-language"></a>Dodawanie języka

`t!("русский", "english", ja: "日本語", pt: "português", zh: "中文", ko: "한국어", uk: "українська")` i `tf!(…)` zwracają każdy tekst w bieżącym języku. Rosyjski i angielski są wymagane; pozostałe są opcjonalne (`ja:`, `pt:`, `zh:`, `cs:`, `es:`, `de:`, `fr:`, `tr:`, `tw:`, `ko:`, `uk:`, `ar:`) i pokazują angielski tekst, gdy brak tłumaczenia. Języki to enum `Lang` w `common/src/i18n.rs`.

### <a id="build"></a>Kompilacja

Wymaga Windows x64, stabilnego Rust (1.95+) z łańcuchem narzędzi MSVC.
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```
Wynik: `target\release\plugin-launcher.exe`, z każdym pluginem w środku. Najpierw zamknij działający instalator. Testy: `cargo test --workspace` (oraz `cargo test` w `plugins\rust-search`). CI robi to samo przy każdym pushu dla x64 i ARM64 (`.github/workflows/build.yml`).

| Skrypt | Co robi |
|---|---|
| `build-all.ps1` | wszystko: pluginy → `payload\` → instalator |
| `build-plugins.ps1` | tylko pluginy → `payload\` (bez przebudowy instalatora) |
| `update-plugin.ps1 <plugin>` | przebuduj i przeinstaluj jeden zainstalowany plugin bez przebudowy instalatora (prosi o admina przez UAC) |
| `user-mode.ps1`, `dev-update.ps1` | tryb deweloperski: uruchamiaj topbar, rust-explorer, rs-shell i reshell z `%LOCALAPPDATA%` na wierzchu Eksploratora, podmieniaj je bez admina |
| `check.ps1` | clippy i testy wszystkich trzech projektów; notatki dla agentów kodujących są w [AGENTS.md](AGENTS.md) |
| `bench.ps1` | benchmark wyszukiwania i Menedżera zadań |
| `publish.ps1`, `release.ps1` | commit i push; wydanie GitHub z `WinRust.exe` |

### <a id="command-line"></a>Wiersz polecenia

Z terminala **z uprawnieniami administratora**:
```
plugin-launcher list
plugin-launcher install <plugin>... --yes (one or more names, or `all` for the default components; without --yes it only prints warnings)
plugin-launcher install <plugin>...|all --dry-run --json
plugin-launcher update <plugin>|all        (reinstall from payload\ in a cargo target\release build)
plugin-launcher uninstall <plugin>
plugin-launcher rollback --yes           (remove everything)
plugin-launcher try [minutes]            (the bar for 15 min from a temporary folder, then everything as it was)
plugin-launcher autoupdate               (one update check now: what the WinRust-update task runs)
```

Przed instalacją uruchom `plugin-launcher install rust-explorer topbar --dry-run --json`. Wypisuje jeden obiekt JSON na stdout z tablicą `components`. Każdy wpis ma liczący się od jedynki `order`, `name` i `warning`. Na przykład `topbar` jest wymieniony przed `rust-explorer`, nawet jeśli podasz go drugi. To kolejność, w której `install` rozpatruje wybrane komponenty. Rzeczywista instalacja pomija komponenty już zainstalowane. Podgląd nie rusza ustawień ani plików, w tym języka instalatora. Użyj obu flag bez `--yes` lub `--lang`.

Aby uwzględnić `rust-explorer` w świeżej instalacji zbiorczej, uruchom `plugin-launcher install all rust-explorer --yes`. Jeśli `topbar` jest już zainstalowany, możesz zainstalować `rust-explorer` osobno.
Kilka pluginów w jednym poleceniu jest instalowanych w kolejności tabeli (topbar przed rust-explorer); ten, który się nie powiedzie, nie zatrzymuje pozostałych. Kody wyjścia: 0 sukces, 1 błąd (co najmniej jeden plugin się nie powiódł), 2 złe argumenty lub brak `--yes`. Bez argumentów otwiera się okno. Log instalacji: `%ProgramData%\plugin-launcher\install.log`.

### <a id="native-desktop-compatibility"></a>Zgodność z natywnym pulpitem

Dla silników tapet i organizatorów pulpitu, które potrzebują pulpitu Eksploratora Windows, nakładka obsługuje opcjonalny [tryb natywnego pulpitu](docs/native-desktop.md). Zachowuje pasek zadań i narzędzia WinRust, podczas gdy Windows zarządza ikonami i menu pulpitu.

### <a id="adding-a-plugin"></a>Dodawanie pluginu

1. Crate w `plugins/<name>`, dodany do `members` w głównym `Cargo.toml`.
2. Wiersz w `payload.txt`.
3. `src/install/<name>.rs` z parą install/uninstall (i linia `mod` w `src/install/mod.rs`). Zapisz oryginalne wartości przed zmianą czegokolwiek, aby odinstalowanie mogło je przywrócić.
4. Wpis w `PLUGINS` (`src/main.rs`). Okno, jego wysokość i wiersz polecenia podchwytują go same.

## <a id="winrust-store"></a>WinRust Store

WinRust nie przechowuje żadnych danych projektów: każdy projekt dostarcza własny `winrust.toml`, media i pobrania, a WinRust przechowuje tylko indeks zatwierdzonych projektów i hashy plików. Zatwierdzenia są przypięte do commita plus hash SHA-256 (w tym obrazy). Instalacja odbywa się dla użytkownika, nigdy jako administrator. Pełna specyfikacja w `docs/store.md`, przykładowy manifest w `docs/examples/winrust.toml`.

## <a id="license"></a>Licencja

Licencjonowane na warunkach [MIT](LICENSE-MIT) lub [Apache-2.0](LICENSE-APACHE), do wyboru.

---

<p align="center">
  <img src="assets/logo.svg" alt="" width="42"><br>
  <sub>Zrobione w Rust · <a href="https://discord.gg/5H4r7kBsxP">Discord</a> · <a href="https://github.com/HuhDept/WinRust/issues/new">Zgłoś błąd</a> · Daj gwiazdkę repozytorium, jeśli WinRust ci pomaga</sub>
</p>
