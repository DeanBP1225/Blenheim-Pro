#!/bin/sh
# Per-user Blenheim Pro installer for Linux. No root password is required.
# Usage:
#   ./install.sh              install or Quick Upgrade with saved settings
#   ./install.sh --import     also import Brave, Chromium, Chrome, and Firefox
#   ./install.sh --uninstall  remove the program and keep the profile
set -eu
here=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
setup="$here/BlenheimProSetup"
if [ ! -x "$setup" ]; then
  echo "BlenheimProSetup is missing next to install.sh" >&2
  exit 1
fi

case "${1-}" in
  --uninstall)
    exec "$setup" --uninstall "$@"
    ;;
  --upgrade)
    exec "$setup" --upgrade --silent
    ;;
  --import)
    exec "$setup" --import
    ;;
  --silent)
    exec "$setup" --silent
    ;;
  *)
    if [ -f "${XDG_CONFIG_HOME:-$HOME/.config}/BlenheimPro/installer.ini" ] || [ -f "${XDG_CONFIG_HOME:-$HOME/.config}/DooglePro/installer.ini" ]; then
      echo "Saved settings found. Running Quick Upgrade."
      exec "$setup" --upgrade --silent
    fi
    echo "Installing Blenheim Pro for this user."
    echo "Pass --import to copy bookmarks and extensions from Brave, Chromium, Chrome, or Firefox."
    exec "$setup" --silent
    ;;
esac
