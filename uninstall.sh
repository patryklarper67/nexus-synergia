#!/usr/bin/env bash
set -euo pipefail
[[ $EUID -ne 0 ]] || { echo "Uruchom bez sudo."; exit 1; }
data="${XDG_DATA_HOME:-$HOME/.local/share}"
units="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
dest="$HOME/.local/bin"
[[ -f "$data/nexus-install/owner" ]] || { echo "Brak instalacji użytkownika. Dla PKGBUILD użyj pacmana."; exit 1; }
if [[ ${1:-} == --purge ]];then
 "$dest/nexus" --erase
elif [[ $# != 0 ]];then echo "Użycie: ./uninstall.sh [--purge]"; exit 2;fi
systemctl --user disable --now nexus.timer nexus-tray.service 2>/dev/null || true
systemctl --user stop nexus.service 2>/dev/null || true
if grep -qx 'nexus-0.1.1-appimage' "$data/nexus-install/owner";then
 rm -f -- "$HOME/.local/opt/nexus/NEXUS.AppImage"
 rmdir "$HOME/.local/opt/nexus" 2>/dev/null || true
fi
rm -f -- "$dest/nexus" "$dest/nexus-gtk" "$data/nexus-install/owner" "$data/applications/pl.nexus.Synergia.desktop" "$data/icons/hicolor/scalable/apps/pl.nexus.Synergia.svg" "$units/nexus.service" "$units/nexus.timer" "$units/nexus-tray.service" "$units/nexus.timer.d/interval.conf"
systemctl --user daemon-reload 2>/dev/null || true
if command -v update-desktop-database >/dev/null;then update-desktop-database "$data/applications" || true;fi
echo "Usunięto program. Domyślna deinstalacja zachowuje profil. Eksporty CSV pozostają na dysku."
