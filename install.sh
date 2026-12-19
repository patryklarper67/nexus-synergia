#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
[[ $EUID -ne 0 ]] || { echo "Uruchom bez sudo."; exit 1; }
command -v python3 >/dev/null || { echo "Zainstaluj python."; exit 1; }
mode=${1:-normal}
if [[ "$mode" != normal && "$mode" != --build && "$mode" != --no-timer ]]; then
 echo "Użycie: ./install.sh [--build|--no-timer]"; exit 2
fi
if [[ $mode == --build || ! -x bin/nexus || ! -x bin/nexus-gtk ]]; then
 export CARGO_TARGET_DIR="$PWD/target"
 cargo build --locked --release
 from=target/release
else
 [[ $(uname -m) == x86_64 ]] || { echo "Uruchom ./install.sh --build"; exit 1; }
 from=bin
fi
dest="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
units="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
app=pl.nexus.Synergia
if [[ -e "$dest/nexus" && ! -f "$data/nexus-install/owner" ]]; then
 echo "Istnieje inny $dest/nexus. Instalacja zatrzymana."; exit 1
fi
install -d "$dest" "$data/nexus-install" "$data/applications" "$units"
for binary in nexus nexus-gtk; do
 install -m755 "$from/$binary" "$dest/$binary.nexus-new"
 mv -fT "$dest/$binary.nexus-new" "$dest/$binary"
done
printf 'nexus-0.1.1\n' >"$data/nexus-install/owner"
install -Dm644 "assets/$app.svg" "$data/icons/hicolor/scalable/apps/$app.svg"
python3 - "$dest/nexus" "$data/applications/$app.desktop" <<'PY'
import sys,pathlib
p=sys.argv[1]
if any(c in p for c in '"\n\r`$\\'): raise SystemExit("Niestandardowa ścieżka HOME. Użyj PKGBUILD.")
text=pathlib.Path("assets/pl.nexus.Synergia.desktop").read_text().replace("Exec=nexus", 'Exec="'+p.replace('%','%%')+'"')
pathlib.Path(sys.argv[2]).write_text(text)
PY
for file in systemd/*; do
 sed 's|^ExecStart=/usr/bin/nexus |ExecStart="%h/.local/bin/nexus" |' "$file" > "$units/${file##*/}"
done
if command -v update-desktop-database >/dev/null;then update-desktop-database "$data/applications" || true;fi
for tool in secret-tool notify-send gdbus timeout;do command -v "$tool" >/dev/null || echo "Brakuje $tool. Sprawdź zależności w README.md.";done
if [[ $mode != --no-timer ]]; then
 if systemctl --user daemon-reload && systemctl --user enable --now nexus.timer; then
  echo "Timer włączony. Do pierwszego logowania nie pobiera danych."
 else echo "Nie włączono timera. Włącz go w ustawieniach po zalogowaniu do sesji graficznej." >&2;fi
fi
echo "Uruchom NEXUS w Rofi albo wpisz $dest/nexus"
echo "Dane testowe: $dest/nexus --demo"
