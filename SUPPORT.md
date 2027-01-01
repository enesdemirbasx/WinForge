# WinForge Support

Thanks for using WinForge. This page explains where to get help, report a bug,
or recover a system that will not boot to the desktop after installing.

## Before you ask

- Read the [README](README.md) and the
  [v0.9.0 release notes](docs/RELEASE_NOTES_v0.9.0.md).
- Check that you are on the latest release: updates are announced on the
  [Releases](https://github.com/enesdemirbasx/WinForge/releases) page.
- WinForge is unsigned. If SmartScreen warns on first run, choose
  **More info → Run anyway**; accept the UAC prompt to install.

## Getting help

- **Bug reports** — open an issue with the
  [bug report template](https://github.com/enesdemirbasx/WinForge/issues/new?template=bug_report.yml).
  Include the WinForge version, Windows build (`winver`), the component
  (topbar, rust-explorer, rust-search, rtaskmgr-win32, rust-settings, wintools,
  debloat, purge, installer) and steps to reproduce.
- **Feature requests** — use the
  [feature request template](https://github.com/enesdemirbasx/WinForge/issues/new?template=feature_request.yml).
- **Security issues** — do **not** open a public issue. Follow
  [SECURITY.md](SECURITY.md) and use GitHub's private report form.

No support is provided over Discord, e-mail, or private messages; please keep
all reports on GitHub so they can be tracked and answered in the open.

## Recovery

WinForge records every system change it makes in its transaction log so it can
undo only its own changes.

- From a working desktop: run `WinForge.exe recover --yes` (or the
  **WinForge Recovery** shortcut on the desktop) to return to the stock
  Windows shell; `WinForge.exe rollback --yes` undoes the recorded system
  changes.
- If the desktop does not appear: press `Ctrl+Alt+Del` → **Task Manager** →
  **Run new task** → `explorer.exe` to bring back the Windows desktop, then run
  recovery. The recovery action is also available from the Task Manager's
  Center page.
- The installer never removes Windows system files; Explorer replacement is an
  optional setting and is off by default.

## License and attribution

WinForge is MIT OR Apache-2.0 licensed (`LICENSE-MIT`, `LICENSE-APACHE`) and is
a modified fork of HuhDept's WinRust project (MIT/Apache-2.0).
