# Blenheim Pro

<img src="assets/icons/blenheim-icon-128.png" alt="Blenheim Pro mascot, a Blenheim Cavalier King Charles Spaniel" width="128" height="128">

Blenheim Pro is a privacy-first browser for Windows and Linux. A small Rust launcher starts official [Ungoogled Chromium](https://github.com/ungoogled-software/ungoogled-chromium). It does not use Google services, Microsoft Edge, or WebView2.

Formerly Doogle Pro.

**Download Blenheim Pro 1.1.3:** [github.com/DeanBP1225/Doogle-Pro/releases/latest](https://github.com/DeanBP1225/Doogle-Pro/releases/latest)

## Which download should I pick?

| Download | File | What to do |
| --- | --- | --- |
| **Windows installer (Recommended)** | `BlenheimPro-1.1.3-Windows-Installer.zip` | Unzip and run `BlenheimProSetup.exe`. |
| **Windows portable** | `BlenheimPro-1.1.3-Windows-Portable.zip` | Unzip anywhere and run `BlenheimPro.exe`. |
| **Linux installer (Recommended)** | `BlenheimPro-1.1.3-Linux-Installer.tar.gz` | Extract and run `./install.sh`. No root password. |
| **Linux portable** | `BlenheimPro-1.1.3-Linux-Portable.tar.gz` | Extract anywhere and run `./BlenheimPro`. |
| **Checksums** | `SHA256SUMS.txt` | Verify the archives before you open them. |

The 1.1.3 release also includes compatibility installer archives named `DooglePro-Installer-1.1.3-windows-x64.zip` and `DooglePro-Installer-1.1.3-linux-x86_64.tar.gz` so an existing Doogle Pro 1.0.7 or 1.0.8 install can find this update. Prefer the Blenheim Pro files above for a new download.

## Install on Windows

1. Download `BlenheimPro-1.1.3-Windows-Installer.zip` from the [latest release](https://github.com/DeanBP1225/Doogle-Pro/releases/latest).
2. Unzip it and run `BlenheimProSetup.exe`.
3. The first time, choose the install folder, shortcuts, search engine, and password manager. Setup saves those choices in `%AppData%\BlenheimPro\installer.ini`.
4. The first launch of Blenheim Pro downloads Ungoogled Chromium, checks its published SHA-256, and then opens the browser.

The default install folder is `%LocalAppData%\BlenheimPro`. Bookmarks and settings stay in `%AppData%\BlenheimPro`. No administrator password is required.

A portable zip can be unzipped anywhere. It contains a `BlenheimPro` folder. If a file named `portable` sits next to `BlenheimPro.exe`, data stays in a `data` folder beside the program.

## Install on Linux

1. Download `BlenheimPro-1.1.3-Linux-Installer.tar.gz`.
2. Extract it and run `./install.sh` from the `BlenheimPro` folder.
3. Setup installs the program in `~/.local/share/BlenheimPro`, writes a `.desktop` file with `StartupWMClass=BlenheimPro`, and installs the Cavalier icon in the hicolor theme so a pinned GNOME dash icon stays the dog.
4. Saved choices go in `~/.config/BlenheimPro/installer.ini`. A later `./install.sh` run does a Quick Upgrade with those settings.
5. Pass `./install.sh --import` to copy bookmarks and extensions from Brave, Chromium, Chrome, Firefox, and other detected browsers. The other browsers are not changed.
6. The first launch downloads the official Ungoogled Chromium portable Linux x86_64 build, checks its published SHA-256, and then opens the browser.

No administrator password is required. Uninstall with `BlenheimProSetup --uninstall`. The profile in `~/.config/BlenheimPro` is kept.

A portable tarball can be extracted anywhere. If a file named `portable` sits next to `BlenheimPro`, data stays in a `data` folder beside the program.

The desktop entry sets `Terminal=false`, so launching from GNOME does not open a console window.

## Upgrade

Open **Check for Updates** in the Control Center, then **Download and install update**. About shows whether a Chromium update is downloaded, failed, or waiting for the next start. Blenheim Pro looks at [DeanBP1225/Doogle-Pro](https://github.com/DeanBP1225/Doogle-Pro/releases/latest), verifies `SHA256SUMS.txt` when the release includes it, and opens setup. If that GitHub repository is later renamed to `DeanBP1225/Blenheim-Pro`, the updater tries both names.

On Windows, Welcome shows the version change, for example `Upgrade: v1.0.8 → v1.1.3`. **Quick Upgrade (use saved settings)** installs with the choices already saved in `installer.ini`. **Customize Options...** opens the options step. Browser import stays off unless you turn it on again.

On Linux, the updater downloads the Linux installer tarball, checks `SHA256SUMS.txt`, and runs `BlenheimProSetup --upgrade --silent`. Saved `installer.ini` choices are reused. If the new launcher does not start, the previous install is restored.

You can point the updater at another GitHub repository from the Control Center or `installer.ini` if you publish your own fork.

### Upgrading from Doogle Pro 1.0.7 or 1.0.8

Run the new installer, or use **Download and install update** from the old Doogle Pro Control Center. Setup moves the existing profile in place: bookmarks, passwords, cookies and logins, extensions (including Clear Feed if you had opted in), settings, and `installer.ini`. Shortcuts are rewritten to Blenheim Pro. The old Doogle Pro Default Apps registration is removed.

Blenheim Pro 1.1.3 also repairs a profile that 1.1.0 already moved. Bundled unpacked extensions keep stable ids, leftover uBlock Origin and Privacy Shield stores are moved onto those ids, and the old `DoogleHTML` file association keeps opening Blenheim Pro until you click **Set default**.

By default Blenheim Pro continues where you left off, including permanent pinned tabs. The installer and Control Center can turn that off. Chromium Settings can still change On startup.

Windows keeps the previous default-browser choice until you pick a new one. After a migration, setup opens **Default apps** for Blenheim Pro. Click **Set default** once. If that page does not open, go to Settings → Apps → Default apps → Blenheim Pro → Set default.

## Features

- DuckDuckGo is the default search engine until you choose Brave Search, Startpage, Mojeek, or your own self-hosted SearXNG address. If configured, your SearXNG instance is used while it answers, and search falls back automatically when it's offline. Typing in the address bar uses that same search. The New Tab search box does too. The toolbar Home button opens Blenheim Pro's New Tab page.
- Read-only import of bookmarks, extensions, and extension settings from Brave, Chrome, Chromium, Edge, Vivaldi, Opera, Firefox, and LibreWolf. The other browser's files are not changed.
- Password manager choice: Blenheim's built-in manager, Bitwarden or Vaultwarden, and Proton Pass. On Windows the built-in manager can use Windows Hello or a PIN. On Linux it uses GNOME Keyring / libsecret when that service is running.
- Themes, Memory Saver, and a local Control Center for updates, import, and diagnostics.
- Permanently pinned tabs stay on the left. Refreshing one does not open a second copy.
- Developer mode for extensions is on by default. Clear Feed stays off until you opt in.
- Uninstall removes the program and shortcuts and keeps the profile.

## Linux parity notes

These Windows features have a Linux equivalent or a documented gap:

- Windows Hello / PIN becomes GNOME Keyring (`--password-store=gnome-libsecret`). If the keyring is locked, Chromium asks for the keyring password.
- The taskbar AUMID and `.rsrc` icon patch are Windows-only. Linux uses a `.desktop` file, `StartupWMClass=BlenheimPro`, `--class=BlenheimPro`, and hicolor icons.
- SmartScreen does not apply. Verify `SHA256SUMS.txt` instead.
- There is no AppImage of Blenheim Pro itself. The portable tarball is the no-install option. An AppImage would fight the per-user updater and the `portable` data layout.
- Linux Chromium reads managed policies from system directories that need root. Blenheim Pro still writes the policy JSON and copies it to `~/.config/chromium/policies/managed/` when that folder can be created, and it always applies the same privacy flags and profile preferences as Windows.
- Password import from another browser's built-in store is still a CSV export, same as Windows.
- Window titles still end in `- Chromium`. The official Ungoogled Chromium Linux build bakes that product name into the binary, and there is no supported command-line flag that replaces only the suffix. `--window-name` would freeze the whole title. The desktop entry, dash icon, and `--class=BlenheimPro` still identify the app as Blenheim Pro.

## Building

On Windows, `scripts/package-windows.ps1` runs the tests and writes the portable and installer zips. On Linux, `scripts/package-linux.sh` runs the tests and writes the portable and installer tarballs. Pushing a `v*` tag, or running the Release workflow by hand, builds the Windows and Linux packages and attaches them to the GitHub release with `SHA256SUMS.txt`.

Because Blenheim Pro is a free, open-source, unsigned Windows program, Windows Defender SmartScreen may say "Windows protected your PC" the first time you open it. Choose **More info → Run anyway**. You can check the files against `SHA256SUMS.txt` before you run them.
