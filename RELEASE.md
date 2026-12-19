# NEXUS 0.1.1 · Linux x86_64

Pierwsze wydanie AppImage. Nieoficjalny klient Librus Synergia dla Linuksa. Zawiera GTK4, narzędzia do powiadomień i obsługi Secret Service. Wymaga sesji graficznej, dostawcy magazynu sekretów i systemd użytkownika do pracy w tle.

```bash
chmod +x NEXUS-0.1.1-x86_64.AppImage
./NEXUS-0.1.1-x86_64.AppImage --install
~/.local/bin/nexus
```

Użyj `--demo` zamiast `--install`, aby obejrzeć aplikację na fikcyjnych danych bez instalacji. W przypadku braku FUSE dodaj `--appimage-extract-and-run` przed pozostałymi opcjami.

Wydanie testowe. Sprawdzono 19 testów Rust, polecenia CLI i instalację w izolowanym katalogu z zastępczą usługą systemctl. Integracja z prawdziwym kontem, wygląd okna, dostarczanie powiadomień i praca timera w sesji użytkownika wymagają weryfikacji.
