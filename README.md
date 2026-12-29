# Doogle Pro

<img src="assets/icons/doogle-icon-128.png" alt="Doogle Pro mascot, a Blenheim Cavalier King Charles Spaniel" width="128" height="128">

Doogle Pro is a privacy-first browser for Windows and Linux. A small Rust launcher starts official [Ungoogled Chromium](https://github.com/ungoogled-software/ungoogled-chromium). It does not use Google services, Microsoft Edge, or WebView2.

**Download Doogle Pro 1.0.8:** [github.com/DeanBP1225/Doogle-Pro/releases/latest](https://github.com/DeanBP1225/Doogle-Pro/releases/latest)

## Which download should I pick?

| Download | File | What to do |
| --- | --- | --- |
| **Windows installer (Recommended)** | `DooglePro-Installer-1.0.8-windows-x64.zip` | Unzip and run `DoogleProSetup.exe`. |
| **Windows portable** | `DooglePro-Portable-1.0.8-windows-x64.zip` | Unzip anywhere and run `DooglePro.exe`. |
| **Linux installer (Recommended)** | `DooglePro-Installer-1.0.8-linux-x86_64.tar.gz` | Extract and run `./install.sh`. No root password. |
| **Linux portable** | `DooglePro-Portable-1.0.8-linux-x86_64.tar.gz` | Extract anywhere and run `./DooglePro`. |
| **Checksums** | `SHA256SUMS.txt` | Verify the archives before you open them. |

## Install on Windows

1. Download `DooglePro-Installer-1.0.8-windows-x64.zip` from the [latest release](https://github.com/DeanBP1225/Doogle-Pro/releases/latest).
2. Unzip it and run `DoogleProSetup.exe`.
3. The first time, choose the install folder, shortcuts, search engine, and password manager. Setup saves those choices in `%AppData%\DooglePro\installer.ini`.
4. The first launch of Doogle Pro downloads Ungoogled Chromium, checks its published SHA-256, and then opens the browser.

The default install folder is `%LocalAppData%\DooglePro`. Bookmarks and settings stay in `%AppData%\DooglePro`. No administrator password is required.

A portable zip can be unzipped anywhere. It contains a `DooglePro` folder. If a file named `portable` sits next to `DooglePro.exe`, data stays in a `data` folder beside the program.

## Install on Linux

1. Download `DooglePro-Installer-1.0.8-linux-x86_64.tar.gz`.
2. Extract it and run `./install.sh` from the `DooglePro` folder.
3. Setup installs the program in `~/.local/share/DooglePro`, writes a `.desktop` file with `StartupWMClass=DooglePro`, and installs the Cavalier icon in the hicolor theme so a pinned GNOME dash icon stays the dog.
4. Saved choices go in `~/.config/DooglePro/installer.ini`. A later `./install.sh` run does a Quick Upgrade with those settings.
5. Pass `./install.sh --import` to copy bookmarks and extensions from Brave, Chromium, Chrome, Firefox, and other detected browsers. The other browsers are not changed.
6. The first launch downloads the official Ungoogled Chromium portable Linux x86_64 build, checks its published SHA-256, and then opens the browser.

No administrator password is required. Uninstall with `DoogleProSetup --uninstall`. The profile in `~/.config/DooglePro` is kept.

A portable tarball can be extracted anywhere. If a file named `portable` sits next to `DooglePro`, data stays in a `data` folder beside the program.

The desktop entry sets `Terminal=false`, so launching from GNOME does not open a console window.

## Upgrade

Open **Check for Updates** in the Control Center, then **Download and install update**. About shows whether a Chromium update is downloaded, failed, or waiting for the next start. Doogle Pro looks at [DeanBP1225/Doogle-Pro](https://github.com/DeanBP1225/Doogle-Pro/releases/latest), verifies `SHA256SUMS.txt` when the release includes it, and opens setup.

On Windows, Welcome shows the version change, for example `Upgrade: v1.0.7 → v1.0.8`. **Quick Upgrade (use saved settings)** installs with the choices already saved in `installer.ini`. **Customize Options...** opens the options step. Browser import stays off unless you turn it on again.

On Linux, the updater downloads the Linux installer tarball, checks `SHA256SUMS.txt`, and runs `DoogleProSetup --upgrade --silent`. Saved `installer.ini` choices are reused. If the new launcher does not start, the previous install is restored.

You can point the updater at another GitHub repository from the Control Center or `installer.ini` if you publish your own fork.

## Features

- DuckDuckGo is the default search engine until you choose Brave Search, Startpage, Mojeek, or your own self-hosted SearXNG address. If configured, your SearXNG instance is used while it answers, and search falls back automatically when it's offline. Typing in the address bar uses that same search. The New Tab search box does too. The toolbar Home button opens Doogle Pro's New Tab page.
- Read-only import of bookmarks, extensions, and extension settings from Brave, Chrome, Chromium, Edge, Vivaldi, Opera, Firefox, and LibreWolf. The other browser's files are not changed.
- Password manager choice: Doogle's built-in manager, Bitwarden or Vaultwarden, and Proton Pass. On Windows the built-in manager can use Windows Hello or a PIN. On Linux it uses GNOME Keyring / libsecret when that service is running.
- Themes, Memory Saver, and a local Control Center for updates, import, and diagnostics.
- Permanently pinned tabs stay on the left. Refreshing one does not open a second copy.
- Developer mode for extensions is on by default. Clear Feed stays off until you opt in.
- Uninstall removes the program and shortcuts and keeps the profile.

## Linux parity notes

These Windows features have a Linux equivalent or a documented gap:

- Windows Hello / PIN becomes GNOME Keyring (`--password-store=gnome-libsecret`). If the keyring is locked, Chromium asks for the keyring password.
- The taskbar AUMID and `.rsrc` icon patch are Windows-only. Linux uses a `.desktop` file, `StartupWMClass=DooglePro`, `--class=DooglePro`, and hicolor icons.
- SmartScreen does not apply. Verify `SHA256SUMS.txt` instead.
- There is no AppImage of Doogle Pro itself. The portable tarball is the no-install option. An AppImage would fight the per-user updater and the `portable` data layout.
- Linux Chromium reads managed policies from system directories that need root. Doogle Pro still writes the policy JSON and copies it to `~/.config/chromium/policies/managed/` when that folder can be created, and it always applies the same privacy flags and profile preferences as Windows.
- Password import from another browser's built-in store is still a CSV export, same as Windows.
- Window titles still end in `- Chromium`. The official Ungoogled Chromium Linux build bakes that product name into the binary, and there is no supported command-line flag that replaces only the suffix. `--window-name` would freeze the whole title. The desktop entry, dash icon, and `--class=DooglePro` still identify the app as Doogle Pro.

## Building

On Windows, `scripts/package-windows.ps1` runs the tests and writes the portable zip. On Linux, `scripts/package-linux.sh` runs the tests and writes the portable and installer tarballs. Pushing a `v*` tag, or running the Release workflow by hand, builds the Windows and Linux packages and attaches them to the GitHub release with `SHA256SUMS.txt`.

Because Doogle Pro is a free, open-source, unsigned Windows program, Windows Defender SmartScreen may say "Windows protected your PC" the first time you open it. Choose **More info → Run anyway**. You can check the files against `SHA256SUMS.txt` before you run them.
