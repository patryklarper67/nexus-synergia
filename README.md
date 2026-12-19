# NEXUS 0.1.1

Nieoficjalny klient Librus Synergia dla Linuksa x86_64. Wydanie testowe. Program zawiera klienta sieciowego i osobny profil demonstracyjny. Połączenie z prawdziwym kontem, ekran GTK4, Hyprland, Secret Service i dostarczenie powiadomień wymagają sprawdzenia w sesji użytkownika. Nie wysyłaj nikomu hasła, ciasteczek ani pliku bazy.

## AppImage dla x86_64

[Pobierz NEXUS 0.1.1](https://github.com/patryklarper67/nexus-synergia/releases/download/v0.1.1/NEXUS-0.1.1-x86_64.AppImage) · [SHA-256](https://github.com/patryklarper67/nexus-synergia/releases/download/v0.1.1/NEXUS-0.1.1-x86_64.AppImage.sha256)

W katalogu z pobranym plikiem uruchom poniższe polecenia. Pierwsze uruchomienie w trybie demo pozwala obejrzeć program bez logowania.

```bash
chmod +x NEXUS-0.1.1-x86_64.AppImage
./NEXUS-0.1.1-x86_64.AppImage --demo
```

Aby otworzyć zwykłe okno logowania, uruchom plik bez parametrów. Przy błędzie FUSE dodaj flagę `--appimage-extract-and-run` zaraz po nazwie pliku. Zwykłe uruchomienie nie zmienia automatycznego startu.

### Rofi i synchronizacja w tle

Zamknij okno i widget starszej wersji. Poniższe polecenie skopiuje plik do `~/.local/opt/nexus/NEXUS.AppImage`, zainstaluje polecenie `~/.local/bin/nexus`, doda aplikację do Rofi i włączy timer. Instalacja aktualizuje poprzednią wersję użytkownika 0.1.x i zachowuje profil. Jeżeli korzystasz z wersji z pacmana, wybierz jedną metodę instalacji.

```bash
./NEXUS-0.1.1-x86_64.AppImage --install
~/.local/bin/nexus
```

Po pierwszym logowaniu timer pobiera zmiany domyślnie co 10 minut. Nie musisz trzymać okna otwartego. Sprawdź `systemctl --user list-timers --all nexus.timer`. Osobną ikonę w zasobniku włącza `systemctl --user enable --now nexus-tray.service`. Aplikacja wymaga systemowego D-Bus, dostawcy Secret Service, certyfikatów CA, powłoki Bash oraz usług systemd użytkownika do działania timera. AppImage zawiera GTK4, klienta secret-tool i notify-send. Na CachyOS z Hyprlandem możesz użyć gnome-keyring, jeśli nie masz już aktywnego innego dostawcy.

Usunięcie wersji AppImage wraz z timerem przy zachowaniu profilu wykonasz przez `~/.local/bin/nexus --uninstall`. Dane konta usuń wcześniej w ustawieniach, jeśli nie chcesz ich zachowywać.

## Instalacja ze źródeł na CachyOS lub Arch Linux

```bash
sudo pacman -S --needed base-devel rust pkgconf gtk4 librsvg libsecret libnotify glib2 ca-certificates python inter-font
./install.sh --build
~/.local/bin/nexus
```

Skrypt uruchom bez sudo. Instrukcja budowania pakietu znajduje się w [appimage/README.md](appimage/README.md).

### Logowanie i bezpieczny test lokalny

1. W sesji graficznej upewnij się, że działa odblokowany magazyn Secret Service, np. GNOME Keyring. Sama instalacja pakietu nie gwarantuje odblokowania. Możesz sprawdzić dostępność usługi przez `busctl --user status org.freedesktop.secrets`. Nie uruchamiaj dwóch dostawców jednocześnie.
2. Uruchom `~/.local/bin/nexus --test-notification`. Powinien pojawić się lokalny komunikat. Kliknięcie może otworzyć aplikację. Test korzysta z osobnej kolejki w pamięci, nie zapisuje historii ani danych konta. Przy braku komunikatu sprawdź `busctl --user status org.freedesktop.Notifications` oraz tryb ciszy w powłoce.
3. W zwykłym oknie NEXUS podaj **login ucznia do Synergii** i hasło. Wybierz „Zaloguj i pobierz dane”. Domyślnie zapamiętywana jest sesja. Zaznaczenie dodatkowego pola zezwala na zachowanie loginu i hasła w Secret Service do ponownego logowania. Nie wpisuj ich w terminalu. Konto portalu rodzica, zewnętrzne SSO i interaktywne 2FA mogą wymagać innego sposobu logowania.
4. Jeśli widzisz CAPTCHA, dodatkową weryfikację albo odmowę, przejdź do oficjalnej strony [Synergii](https://synergia.librus.pl/). NEXUS nie przejmuje sesji przeglądarki. Jeśli po ponowieniu sam portal wciąż wymaga ręcznego potwierdzenia, aplikacja nie obsłuży takiego logowania. Nie wyłączaj zabezpieczeń.
5. Porównaj w portalu ostatnią ocenę, jej wagę i poprawę, plan, kilka terminów i stan wiadomości. W pierwszej synchronizacji historia zmian powinna pozostać pusta. Otwieranie pełnej treści wiadomości może oznaczyć ją na serwerze jako przeczytaną. Samo odświeżanie pobiera tylko listę i podglądy.
6. Uruchom ręczne odświeżenie. Przy braku zmian nie powinno być nowych powiadomień. Poczekaj na rzeczywisty nowy wpis i sprawdź, czy kolejne odświeżenie go nie powtarza. Na czas testu wyłącz w aplikacji ciszę i „Nie przeszkadzać”.
7. Zamknij główne okno, sprawdź timer i odczyt danych lokalnych. Przetestuj działanie offline po udanym pobraniu. Jeśli danej sekcji nie uda się pobrać, sprawdź komunikat o niepełnej aktualizacji. Przy ograniczeniach dostępu część danych może pozostać pusta.

```bash
systemctl --user list-timers nexus.timer
~/.local/bin/nexus --status
~/.local/bin/nexus --sync
journalctl --user -u nexus.service -n 15 --no-pager
```

Jeśli zgłaszasz błąd, opisz etap i zanonimizowany komunikat. Nie udostępniaj bazy, eksportów, sesji ani zrzutów z nazwiskami. Przy problemach z siecią NEXUS zachowuje ostatni zapis. Timer wydłuża odstęp kolejnych prób od 10 minut do 4 godzin, a przy HTTP 429/503 uwzględnia liczbowy Retry-After. Automatyczne ponawianie ustaje po rozpoznaniu odrzucenia logowania lub wyzwania weryfikacyjnego. Ponowne logowanie znajdziesz w ustawieniach.

## Obsługa

| Polecenie | Działanie |
| --- | --- |
| `nexus` | Przegląd lub logowanie |
| `nexus --toggle` | Otwórz lub zamknij główne okno |
| `nexus --grades`, `--schedule`, `--messages` | Wybrana zakładka |
| `nexus --calendar`, `--tasks`, `--history`, `--settings` | Terminarz, zadania, aktywność albo ustawienia |
| `nexus --status`, `nexus --sync` | Ostatni zapis lub ręczna synchronizacja |
| `nexus --widget` | Włącz albo zamknij niezależne małe okno |
| `nexus --tray` | Opcjonalna ikona w zasobniku obsługującym StatusNotifierItem |
| `nexus --quit` | Zamknij główne okno. Widget i timer są niezależne |
| `nexus --export "$HOME/oceny.csv"` | Utwórz nowy CSV bez nadpisywania pliku |
| `nexus --demo --grades` | Odizolowany profil z przykładowymi danymi |
| `nexus --json average` | Średnia ze średnich przedmiotów |
| `nexus --json next-lesson` | Trwająca lub kolejna lekcja |
| `nexus --json notifications` | Liczniki lokalnej aktywności, ocen i wiadomości |
| `nexus --json attendance` | Odsetek obecności w sklasyfikowanych wpisach |

**Oceny.** Kliknij przedmiot, aby rozwinąć szczegóły, przypisać kolor, dodać notatkę, pominąć przedmiot w średniej lub otworzyć symulator. Gwiazdka przypina przedmiot do bocznego panelu. Oceny w przerywanych ramkach są symulacją. Dodaj kolejne wyniki, aby policzyć je łącznie. Podgląd uwzględnia aktualny formularz. Wyliczenie wymaganej następnej oceny i liczby piątek dotyczy już dodanych wpisów przed podglądem. Zmiana przedmiotu lub semestru czyści symulację.

Domyślne wartości to plus +0,50, minus −0,25 i nb równe zero. Gdy Librus przekazuje powiązanie poprawy, NEXUS pomija poprzednią ocenę. Każdy symbol można zmienić w ustawieniach. Znak x pomija symbol. Nieznane symbole nie są zamieniane na zera. Waga pochodzi z kategorii, przy braku wagi przyjmowane jest 1. Kategoria wyłączona przez szkołę jest domyślnie pomijana z wyjątkiem nb. Waga 0 nie wpływa na średnią ważoną. Główna wartość to średnia arytmetyczna ze średnich ważonych przedmiotów. Możesz przełączyć je na arytmetyczne. Statystyki pokazują również średnią wszystkich ocen i oddzielnie klasyfikacyjne. Wszystkie średnie są obliczeniami własnymi. Wykres tworzy dzienne punkty od rozpoczęcia korzystania z aplikacji. Zmiana zasad nie przelicza dawnych punktów.

**Plan i komunikacja.** Pobierany jest bieżący i kolejny tydzień. Plan przechodzi do następnego dnia z zajęciami. Widok tygodniowy jest listą dni. Odwołania i zastępstwa wynikają z oznaczeń w planie. Temat lekcji pojawia się tylko, gdy dostępny jest opis. Terminarz rozpoznaje sprawdziany po słowach w typie i opisie, więc nietypowa nazwa może nie zostać rozpoznana. Status wykonania zadania jest lokalny. Frekwencja bazuje na typach obecności. Szkoła zapisująca tylko nieobecności może wymagać innego mianownika. Aplikacja wyświetla ostatnie 100 wpisów frekwencji i oblicza podsumowania ze wszystkich pobranych. Skrzynka zawiera do 50 ostatnich podglądów. Wyszukiwanie dotyczy zapisanych treści. Brak wysyłania wiadomości i pobierania załączników.

**Prywatność.** Profil obsługuje jedno konto. Zmiana identyfikatora ucznia blokuje łączenie danych. Plik SQLite znajduje się w `$XDG_DATA_HOME/nexus/local.db`, domyślnie `~/.local/share/nexus/local.db`. Profil testowy ma oddzielny katalog nexus-demo. Katalog ma prawa 0700. Baza z ocenami i wiadomościami oraz CSV nie są szyfrowane przez aplikację. Sesja i opcjonalnie dane logowania trafiają do Secret Service przez standardowe wejście secret-tool. NEXUS nie wyłącza TLS, nie pobiera haseł z przeglądarki i nie korzysta z analityki. Eksporty i wyjście JSON mogą zawierać dane prywatne. Nie publikuj ich. Włączenie prywatnych treści powiadomień pokazuje je też serwerowi powiadomień i może je ujawnić na ekranie blokady.

## Hyprland, Serpantinum, Waybar i Rofi

Sprawdź `hyprctl version` oraz `hyprctl clients`. Instalator nie zmienia konfiguracji pulpitu. W pliku Lua użyj przykładu z [config/hyprland.lua](config/hyprland.lua) dla gałęzi od 0.55. Dla starszego Hyprlang 0.53–0.54 jest [config/hyprland.conf](config/hyprland.conf). Wybierz tylko właściwy format. Ustawienia blur mają zasięg globalny, więc przy działającym rozmyciu wystarczy reguła okna i skrót Super+N. Przy instalacji z PKGBUILD zamień ścieżkę użytkownika na /usr/bin/nexus. Zweryfikuj klasę okna po uruchomieniu. W przypadku innej wersji dopasuj regułę do dokumentacji kompozytora.

Szkło wykorzystuje przezroczyste tło GTK4. Blur zapewnia kompozytor. Krycie szkła ustawiono początkowo na 65%, aby tekst był czytelny także na ciemnej tapecie. Dopasowanie krycia i kolorów jest ręczne. W ustawieniach można podać pełną ścieżkę do lokalnego zdjęcia. Bez niej wyświetlane są inicjały. Standardowe okno ma rozmiar początkowy 1120 × 720, a widget 320 × 180. Przy mniejszej szerokości znika prawa kolumna. Zmianę rozmiaru okna bez ramki zapewnia kompozytor, np. Super i przeciągnięcie prawym przyciskiem, jeśli masz taki bind.

Serpantinum może odczytywać pojedynczą linię JSON i jej pole text. Do Waybara włącz moduł z [config/waybar.jsonc](config/waybar.jsonc) i dopisz custom/nexus do listy widocznych modułów. Rofi używa wpisu desktop. Zasobnik jest opcjonalny i działa w osobnym procesie.

```bash
systemctl --user enable --now nexus-tray.service
systemctl --user disable --now nexus-tray.service
```

Jeśli serwis systemd nie widzi sesji Wayland, w działającej sesji sprawdź `systemctl --user show-environment` lokalnie. Brakujące zmienne możesz przekazać przez `systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP`. Nie publikuj całego środowiska. Akcje i dźwięk zależą od serwera powiadomień. Klient czeka na akcję do 18 sekund. Przy więcej niż pięciu zmianach pokazuje cztery komunikaty i zbiorcze podsumowanie, zachowując historię. Tryb ciszy wyłącza wysyłanie, zachowując historię. Kalendarzowy timer systemd nadrabia pominięty termin po wybudzeniu. Krótkie uśpienie bez pominiętego terminu nie powoduje dodatkowego pobrania.

## Kompilacja, testowanie i odinstalowanie

Do kompilacji użyj Rust od 1.91 z Cargo, pkgconf i narzędzi base-devel. Przy błędzie bibliotek współdzielonych przebuduj program lokalnie przez `./install.sh --build`. Nie instaluj jednocześnie wersji użytkownika i pakietu pacmana.

```bash
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
mkdir -p bin
cp target/release/nexus target/release/nexus-gtk bin/
python3 tests/offline.py
```

Skrypt Python sprawdza **binaria w bin/** z atrapami usług systemowych w osobnym katalogu tymczasowym. Nie łączy się z kontem. Do testu nowych binariów najpierw skopiuj oba pliki wykonywalne z target/release do bin. PKGBUILD korzysta z lokalnych źródeł jeden katalog wyżej. Z rozpakowanego katalogu wykonaj `(cd arch && makepkg -si)`, następnie `systemctl --user daemon-reload` i `systemctl --user enable --now nexus.timer`. Pakiet nie został zbudowany przez makepkg w środowisku testowym.

Zamknij okno i widget przed odinstalowaniem. `./uninstall.sh` zachowuje lokalny profil i sekret. Wybranie „Usuń dane lokalne i wyloguj” w ustawieniach usuwa bazę oraz wpis Secret Service. Równoważną deinstalację wraz z usunięciem profilu wykonuje `./uninstall.sh --purge`. Eksporty CSV, dane demonstracyjne i kopie zapasowe pozostają na dysku. W przypadku wersji z pacmana usuń profil z ustawień, wyłącz timer i zasobnik, następnie użyj `sudo pacman -R nexus-synergia`.

## Weryfikacja wydania

Zbudowano na Debianie 13 x86_64 z GTK 4.18 i Rust 1.91.1. AppImage sprawdzono w trybie rozpakowania bez FUSE. Testy automatyczne obejmują 19 przypadków, w tym przeliczanie ocen, zastępowanie wyników, niepełną odpowiedź serwera, ochronę przed łączeniem kont, obsługę oznaczeń CAPTCHA i deduplikację. Przetestowano instalację użytkownika bez uruchamiania usług, eksport, odczyt JSON, izolację demonstracji, sprawdzanie arkusza CSS i plików SVG. Zweryfikowano składnię harmonogramów oraz jednostek po podstawieniu testowej ścieżki binarnej. Brak czynnej sesji graficznej i D-Bus uniemożliwił test GUI, systemowych sekretów, dostarczenia powiadomień i wielogodzinnej pracy. Nie wykonano testu na koncie Librus ani na komputerze z CachyOS.

Pomiar GNU time na wcześniejszym wydaniu 0.1.0 bez kontenera AppImage w środowisku testowym dał szczytowe RSS 6020 KiB dla procesu timera przed logowaniem oraz 6732–7104 KiB przy odczytach JSON profilu demonstracyjnego. Po zamknięciu GUI i bez opcjonalnego widgetu oraz zasobnika między wywołaniami timera nie ma rezydentnego procesu NEXUS. Nie zmierzono szczytu podczas pobierania realnych danych. Do lokalnego pomiaru po zalogowaniu możesz użyć `/usr/bin/time -v ~/.local/bin/nexus --sync` z pakietu time. Miernik obejmuje czas oczekiwania na odpowiedź i powiadomienia.

## Architektura i źródła

- src/main.rs obsługuje CLI, blokadę procesu, powiadomienia libnotify przez D-Bus, JSON, CSV i opcjonalną ikonę StatusNotifierItem.
- src/api.rs zawiera klienta Rust z Tokio i Reqwest, portal logowania, sesję, odczyt bramy danych i skrzynki oraz normalizację odpowiedzi. Interfejsy są nieoficjalne i mogą się zmienić. Porównano [librus-synergia 0.3.36](https://pypi.org/project/librus-synergia/0.3.36/), [librus-apix](https://github.com/RustySnek/librus-apix) i [librus_pyapi](https://github.com/emsi/librus_pyapi). Program nie wymaga tych bibliotek do działania.
- src/lib.rs zawiera SQLite, historię, kolejkę, porównania i reguły ocen. src/demo.rs generuje wyłącznie izolowany profil testowy.
- src/bin/nexus-gtk.rs i assets zawierają interfejs, CSS i lokalne ikony. Ikony pochodzą z [Lucide](https://lucide.dev/) 0.468.0, licencja w assets/LICENSE-Lucide. Informacje o bibliotekach Rust znajdują się w THIRD-PARTY-NOTICES.txt.
- Konfiguracja na podstawie [reguł okien Hyprland](https://wiki.hypr.land/0.57.0/configuring/core/rules/window-rules/) i [skrótów Lua](https://wiki.hypr.land/0.57.0/configuring/core/binds/).
