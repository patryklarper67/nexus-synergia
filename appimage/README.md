# Budowanie pliku AppImage

Użyj Debiana 13 x86_64, Rust 1.91.1 lub nowszego z Cargo i aktualnych certyfikatów. W systemie budującym zainstaluj zależności.

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libgtk-4-common libglib2.0-bin libgdk-pixbuf-2.0-bin librsvg2-common libsecret-tools libnotify-bin squashfs-tools desktop-file-utils python3 curl ca-certificates
./appimage/build.sh
```

Skrypt korzysta z zablokowanych wersji Cargo, systemowych bibliotek Debiana i oficjalnego [AppImage type2-runtime](https://github.com/AppImage/type2-runtime/commit/fedfad51acc2860b2916a1eef32ba4a500ff31ef). Pobiera runtime i weryfikuje SHA-256 przed użyciem. Wydanie continuous może się zmienić. Przy różnicy sum ustaw RUNTIME_FILE na lokalny egzemplarz wskazanej wersji albo zweryfikuj nową wersję i zaktualizuj sumę w skrypcie. Przy budowaniu ze zbioru rozpakowanych pakietów Debiana można podać zmienne SYSROOT oraz DEB_DIR i skonfigurować pkg-config oraz ścieżki linkera do tego drzewa. Nazwy archiwów w DEB_DIR mają postać nazwa-pakietu.deb.

Wynik znajdziesz w dist. Obraz zawiera niezmienione biblioteki współdzielone, licencje i informacje o autorach w usr/share/doc/nexus. Źródła pakietów udostępnia [Debian](https://sources.debian.org/). Polecenie z opcją `--appimage-extract` rozpakowuje zawartość do squashfs-root. Możesz wtedy wymienić bibliotekę w usr/lib i uruchomić ./squashfs-root/AppRun.

```bash
cd dist
sha256sum -c NEXUS-0.1.1-x86_64.AppImage.sha256
./NEXUS-0.1.1-x86_64.AppImage --appimage-extract-and-run --demo --json average
```

Wymagany jest system z glibc zgodną z Debianem 13 oraz libgcc i libstdc++. Testy w środowisku budującym nie obejmowały montowania przez FUSE, graficznej sesji Wayland, rzeczywistego systemd użytkownika, dostawcy sekretów ani konta Librus.
