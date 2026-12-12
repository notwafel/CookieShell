# CookieShell

Bar i panel dla kompozytora [driftwm](https://github.com/driftwm/driftwm), napisany w Rust (iced + `iced_exwlshell`). Bez Quickshella i QML. Jedna warstwa `wlr-layer-shell` na bar, osobne powierzchnie na panel, menu i scrim, przezroczyste tło z blurem od kompozytora.

Kontrakt IPC driftwm: `main` z 2026-12-11. Brakujące pole w odpowiedzi `state` nigdy nie jest błędem parsowania.

## Instalacja

### Zalecana: skrypt instalacyjny

```sh
./scripts/install.sh
```

Skrypt instaluje zależności budowania przez menedżer pakietów dystrybucji (`pacman`, `apt`, `dnf` albo `zypper`) i Rust przez `rustup`, gdy brakuje `cargo`; buduje obie binarki w trybie release; instaluje `cookieshell` i `cookieshell-settings` do `~/.local/bin`; tworzy domyślny config; a następnie dopisuje do configu driftwm oznaczony blok autostartu i skrót `SUPER+S`. Config driftwm jest najpierw kopiowany (`.bak-<data>`), a wynik walidowany jako TOML, gdy `python3` ma moduł `tomllib` (Python 3.11+); nieudana walidacja przywraca kopię.

Opcje: `--no-deps` (nie instaluj pakietów ani Rusta), `--no-driftwm` (nie ruszaj configu driftwm), `--dry-run`, `--prefix <dir>`, `--no-build`, `--uninstall`, `--purge`. `--help` wypisuje wszystko. Testy instalatora: `./scripts/test-install.sh` (bez Waylanda i menedżera pakietów).

Jeśli Twoja wersja driftwm używa innych nazw kluczy niż `exec-once` i `[keybindings]`, usuń oznaczony blok cookieshell z configu i wpisz odpowiedniki samodzielnie (albo użyj `--no-driftwm`).

### Ręcznie

```sh
cargo build --release
install -Dm755 target/release/cookieshell ~/.local/bin/cookieshell
install -Dm755 target/release/cookieshell-settings ~/.local/bin/cookieshell-settings
```

Autostart i skrót dodaj do configu driftwm samodzielnie:

```toml
# >>> cookieshell >>>
exec-once = "/home/twoj-user/.local/bin/cookieshell"
# <<< cookieshell <<<

# >>> cookieshell keybind >>>
[keybindings]
"mod+s" = "spawn cookieshell-settings"
# <<< cookieshell keybind <<<
```

Możesz też uruchomić shell z terminala w sesji Wayland:

```sh
cookieshell
```

## Zależności

CookieShell nie wymaga `playerctl` — MPRIS jest czytany bezpośrednio przez `zbus`. Zewnętrzne programy są opcjonalne: brak narzędzia oznacza tylko, że dany moduł zostanie ukryty (`doctor` pokaże `warn`).

Budowanie wymaga `cargo` (Rust 1.85+), `pkg-config`, nagłówków Wayland, xkbcommon i D-Bus oraz `fontconfig`. `install.sh` instaluje je przez menedżer pakietów dystrybucji; ręcznie to np. `base-devel pkgconf wayland libxkbcommon dbus fontconfig` (Arch), `build-essential pkg-config libwayland-dev libxkbcommon-dev libdbus-1-dev fontconfig` (Debian/Ubuntu).

| Program | Pakiet (Arch) | Do czego |
|---|---|---|
| `wpctl` | `wireplumber` | głośność i mute (PipeWire) |
| `checkupdates` | `pacman-contrib` | licznik aktualizacji w zakładce About |
| `nm-connection-editor` | `network-manager-applet` | „Open network settings” z menu Wi-Fi |
| `bluetoothctl` | `bluez-utils` | parowanie nowych urządzeń (przycisk w menu Bluetooth) |
| `fc-list` | `fontconfig` | lista rodzin czcionek w ustawieniach |
| `zenity` | `zenity` | wybór zdjęcia profilu |

`install.sh` próbuje doinstalować także te opcjonalne pakiety (oprócz `checkupdates`, który jest tylko na Arch); brak pakietu w repo kończy się ostrzeżeniem, nie błędem.

Do tego: driftwm z `wlr-layer-shell`, sesyjny D-Bus (MPRIS, NetworkManager, BlueZ, StatusNotifierWatcher) i `XDG_RUNTIME_DIR`.

## Konfiguracja

Plik: `$XDG_CONFIG_HOME/cookieshell/config.toml`, a bez `XDG_CONFIG_HOME` — `$HOME/.config/cookieshell/config.toml`. Brak pliku oznacza wbudowane wartości domyślne. Każda sekcja jest opcjonalna; nieznany klucz to ostrzeżenie w logu, nie błąd.

### Hot reload

Plik jest obserwowany przez `notify` (katalog nadrzędny, bo edytory zapisują przez rename). Seria zdarzeń jest sklejana w 250 ms i kończy się jednym przeładowaniem. Błąd parsowania zostawia ostatni dobry config i loguje komunikat raz na unikalny tekst — shell nie gaśnie i nie czyści stanu.

Pola wymagające restartu powierzchni zachowują starą wartość; reszta configu i tak się aplikuje, a w logu pojawia się ostrzeżenie z nazwami zignorowanych pól. Po udanym przeładowaniu island przelicza szerokość i wszystkie widoczne powierzchnie są przerysowywane. Zmiana `modules.tray.mode` restartuje subskrypcję traya i zamyka otwarte menu traya.

Ręcznie: `cookieshell msg reload` (ta sama ścieżka, te same reguły).

### Tabela referencyjna

Kolumna „Przeładowanie”: `live` = działa bez restartu, `restart` = wartość zostaje stara do ponownego uruchomienia shella.

| Klucz | Typ | Domyślnie | Przeładowanie |
|---|---|---|---|
| `bar.output` | string (`"auto"` lub nazwa outputu) | `"auto"` | restart |
| `bar.hide_on_fullscreen` | bool | `true` | live |
| `bar.height` | u32 | `36` | restart |
| `bar.margin` | u32 | `8` | restart |
| `bar.padding` | u32 | `12` | live |
| `bar.radius` | u32 (override; `18` follows Appearance > Windows) | `18` | live |
| `bar.font` | string | `"Inter"` | restart |
| `bar.font_size` | f32 | `13.0` | restart |
| `bar.background` | string `#RRGGBBAA` | `"#1c1c1ecc"` | live |
| `bar.foreground` | string `#RRGGBBAA` | `"#f5f5f7"` | live |
| `bar.muted` | string `#RRGGBBAA` | `"#a1a1a6"` | live |
| `bar.accent` | string `#RRGGBBAA` | `"#8ab4ff"` | live |
| `bar.border` | string `#RRGGBBAA` (color; width from Appearance > Windows) | `"#ffffff1a"` | live |
| `island.width_collapsed` | u32 | `320` | restart |
| `island.width_expanded` | u32 | `640` | restart |
| `island.radius` | u32 | `22` | ignored (follows Appearance > Windows) |
| `island.show_weather` | bool | `true` | live |
| `island.show_volume` | bool | `true` | live |
| `island.tabs` | tablica stringów | `["today", "system", "about", "music"]` | live |
| `desktops.mode` | string (`"canvas"` lub `"fixed"`) | `"canvas"` | live |
| `desktops.active_radius` | f64 | `900.0` | live |
| `desktops.snap_back` | bool (tylko `fixed`) | `false` | live |
| `desktops.idle_ms` | u64 | `800` | live |
| `desktops.show` | string (`"dots"`, `"icons"`, `"count"`) | `"dots"` | live |
| `desktops.max_title_chars` | usize | `40` | live |
| `desktops.items[].name` | string | `""` | live |
| `desktops.items[].label` | string | `""` | live |
| `desktops.items[].x` | f64 | `0.0` | live |
| `desktops.items[].y` | f64 | `0.0` | live |
| `desktops.items[].zoom` | f64 | `1.0` | live |
| `modules.weather.provider` | string (tylko `"open-meteo"`) | `"open-meteo"` | live |
| `modules.weather.latitude` | f64 | `51.2465` | live |
| `modules.weather.longitude` | f64 | `22.5684` | live |
| `modules.weather.units` | string (`"metric"` lub `"imperial"`) | `"metric"` | live |
| `modules.music.lyrics` | bool | `true` | live |
| `modules.music.lyrics_provider` | string (tylko `"lrclib"`) | `"lrclib"` | live |
| `modules.music.lyrics_offset_ms` | i64 | `0` | live |
| `modules.tray.mode` | string (`"auto"`, `"force"`, `"off"`) | `"auto"` | live |
| `modules.tray.max_items` | usize | `8` | live |
| `modules.audio.step` | u8 (procent na jedno kliknięcie kółka) | `5` | live |
| `modules.power.confirm` | tablica stringów | `["reboot", "shutdown"]` | live |
| `appearance.colors.palette` | string (nazwa palety lub `"dynamic"`) | `"gray"` | live |
| `appearance.colors.wallpaper` | string (ścieżka do tapety, tylko `dynamic`) | `""` | live |
| `appearance.fonts.size_percent` | u32 (80–140) | `100` | live |
| `appearance.fonts.emphasized_headings` | bool | `false` | live |
| `appearance.fonts.rounded_letters` | bool | `false` | live |
| `appearance.fonts.titles` | string | `"Inter"` | live |
| `appearance.fonts.text` | string | `"Inter"` | live |
| `appearance.fonts.descriptions` | string | `"Inter"` | live |
| `appearance.fonts.numbers` | string | `"Inter"` | live |
| `appearance.fonts.monospace` | string | `"JetBrainsMono Nerd Font"` | live |
| `appearance.fonts.icons` | string | `"JetBrainsMono Nerd Font"` | live |
| `appearance.shapes.shape` | string | `"flower"` | live |
| `appearance.shapes.corners` | f32 (0.5–2.0) | `1.0` | live |
| `appearance.components.icons_in_switches` | bool | `true` | live |
| `appearance.components.slider_thickness` | f32 (0.5–2.0) | `0.9` | live |
| `appearance.components.wavy_progress` | bool | `true` | live |
| `appearance.components.progress_thickness` | u32 (1–12) | `4` | live |
| `appearance.cursors.size` | u32 (16–48) | `24` | live |
| `appearance.cursors.theme` | string | `""` | live |
| `appearance.windows.border` | u32 (0–8) | `0` | live |
| `appearance.windows.corner_radius` | u32 (0–32) | `16` | live |
| `appearance.windows.shadows` | bool | `true` | live |
| `appearance.windows.shadow_thickness` | u32 (0–32) | `12` | live |
| `appearance.windows.shadow_intensity` | i32 (0–100) | `60` | live |
| `appearance.windows.shell_shadows` | bool | `true` | live |
| `appearance.windows.shell_bar` | bool | `false` | live |
| `appearance.windows.shell_panels` | bool | `true` | live |
| `appearance.windows.shell_widgets` | bool | `true` | live |
| `appearance.windows.shell_notifications` | bool | `true` | live |
| `appearance.windows.shell_thickness` | u32 (0–32) | `18` | live |
| `appearance.windows.shell_intensity` | i32 (0–100) | `45` | live |
| `terminal.shell` | string (`"fish"`, `"zsh"`, `"bash"`) | `"fish"` | live |
| `terminal.fastfetch.enabled` | bool | `true` | live |
| `terminal.fastfetch.logo` | string (`"distro"`, `"cookie"`, `"none"`) | `"cookie"` | live |
| `terminal.fastfetch.info` | string (`"everything"`, `"main"`, `"little"`) | `"main"` | live |
| `terminal.fastfetch.labels` | string (`"words"`, `"icons"`) | `"icons"` | live |
| `terminal.fastfetch.theme_colors` | bool | `true` | live |

Nieznana nazwa zakładki w `island.tabs` jest pomijana z ostrzeżeniem. `modules.tray.mode = "auto"` nie rysuje ikon, gdy watcher StatusNotifier należy do innego paska (np. waybara); `"force"` wymusza hostowanie mimo to.

Przykład:

```toml
[bar]
height = 36
margin = 8
accent = "#8ab4ff"

[island]
tabs = ["today", "system", "about", "music"]

[modules.weather]
latitude = 52.2297
longitude = 21.0122

[desktops]
mode = "canvas"

[[desktops.items]]
name = "main"
label = "1"
x = 0.0
y = 0.0
zoom = 1.0
```

## Blur

Shell zgłasza regiony blur przez `ext-background-effect-v1`; nie wymaga to zmian w configu driftwm. Jeśli kompozytor nie wystawia protokołu, działa fallback z window rule. Szczegóły, snippet i sposób weryfikacji: [`docs/driftwm-blur.md`](docs/driftwm-blur.md).

## Sterowanie

```sh
cookieshell msg desktop next        # przełącz desktop (next, prev, nazwa, 1..N)
cookieshell msg toggle-island       # otwórz/zamknij panel
cookieshell msg toggle-island system  # otwórz konkretną zakładkę
cookieshell msg reload              # przeładuj config
cookieshell msg quit                # zamknij shell
```

Brak działającego shella kończy `msg` kodem 3.

## Ustawienia

Osobna aplikacja `cookieshell-settings` (druga binarka z tego repo) edytuje `config.toml` w zwykłym oknie xdg. Shell jej nie uruchamia — `install.sh` dopisuje skrót do configu driftwm. Ręcznie to:

```toml
[keybindings]
"mod+s" = "spawn cookieshell-settings"
```

Jeśli sekcja `[keybindings]` już istnieje, dopisz tylko linię `"mod+s" = "spawn cookieshell-settings"`. Nazwy sekcji i klawiszy zależą od wersji driftwm — sprawdź je przed wklejeniem.

Aplikacja zapisuje **ten sam** plik, który czyta shell: atomowo (temp + rename) po 400 ms od ostatniej zmiany. `config.toml.bak` powstaje przy pierwszym zapisie w sesji, tylko gdy jeszcze nie istnieje, i nigdy nie jest nadpisywany — ręcznie napisany oryginał zostaje. Shell przeładowuje zmiany na żywo. Komentarze w `config.toml` **nie są zachowywane** przy zapisie z aplikacji — po pierwszym zapisie plik zawiera tylko znane klucze.

Strony:

- **Home** — motyw, stan shella (działa/nie działa, wersja, liczba desktopów), skróty i wskazówka.
- **Appearance**:
  - **Themes** — 40 stałych palet oraz `dynamic`, czyli akcent liczony z tapety podanej w `[appearance.colors] wallpaper`.
  - **Fonts** — rodziny z `fc-list` dla tytułów, tekstu, opisów, liczb, monospace i ikon; globalna skala 80–140%. `rounded_letters` działa na razie tylko w aplikacji ustawień.
  - **Shapes** — 36 kształtów awatara, ikony pogody i okładki muzyki oraz mnożnik promieni 0.5–2.0.
  - **Components** — ikony w przełącznikach, grubość slidera i falisty progress. `icons_in_switches` działa na razie tylko w aplikacji ustawień.
  - **Cursors** — motyw z `~/.icons`, `~/.local/share/icons` i `/usr/share/icons` oraz rozmiar 16–48. Zapis trafia do `~/.config/cookieshell/env`; shell czyta go raz na start i przekazuje zmienne tylko procesom, które sam uruchamia. Żaden blok rc nie źródłuje tego pliku, więc zmiana działa na nowe aplikacje uruchamiane przez shell; kursor kompozytora wymaga ponownego zalogowania tylko wtedy, gdy te zmienne eksportujesz też w swojej sesji. `unset` tylko pomija zmienną — odziedziczona wartość zostaje.
  - **Windows** — obramowanie, promień i cienie okien CookieShella oraz cienie jego powierzchni. Domyślnie panel, menu, karty i zwinięta wyspa mają promień 16 px i obramowanie 0 px z `[appearance.windows]`; `bar.radius` działa jako nadpisanie (zmienia tylko pigułki desktopów w barze, nie pigułki w panelu), a `island.radius` jest ignorowany. `shell_bar` nie ma efektu (bar jest przy krawędzi ekranu), a `shell_notifications` — bo shell nie ma powierzchni powiadomień. Ramki innych aplikacji rysuje driftwm.
- **Desktop**:
  - **Terminal** — powłoka (fish/zsh/bash), podgląd z prawdziwego `hostinfo` i preset Fastfetch (logo, zakres info, etykiety, kolory motywu). Generuje `~/.config/fastfetch/config.jsonc` i dokleja oznaczony blok do rc wybranej powłoki.
  - **Infinity Desktop** — tryb canvas/fixed, snap back, promień aktywności, idle i lista desktopów.
- **Wallpaper** — wkrótce (pozycja w szynie jest nieaktywna).

## Skróty klawiszowe

Shell nie przejmuje globalnych skrótów. Przełączanie desktopów i panelu binduje się w driftwm:

```toml
[keybindings]
"mod+1" = "spawn cookieshell msg desktop 1"
"mod+2" = "spawn cookieshell msg desktop 2"
"mod+Tab" = "spawn cookieshell msg desktop next"
"mod+space" = "spawn cookieshell msg toggle-island"
```

Nazwy sekcji i klawiszy zależą od wersji driftwm — sprawdź je w dokumentacji swojej wersji przed wklejeniem.

Uwaga: `mod+1..4` w driftwm domyślnie chodzą do bookmarków. CookieShell ich nie nadpisuje — jeśli chcesz nimi przełączać desktopy, zmień bindingi sam.

Ustawienia (`SUPER+S`) uruchamiają `cookieshell-settings`; szczegóły w sekcji [Ustawienia](#ustawienia).

## Rozwiązywanie problemów

```sh
cookieshell doctor
```

Wypisuje listę kontrolną: katalog runtime, socket i odpowiedź `state` driftwm, config, regułę blur, obecność `wpctl` i `checkupdates`. `ok` / `warn` / `fail`; kod wyjścia 1 tylko przy `fail`.

```sh
cookieshell doctor --perf
```

Dodaje dwie linie pomiaru: `perf rss` z `VmRSS` w `/proc/self/status` oraz `perf cpu` — deltę czasu CPU w ciągu 5 s. Brak pola w `/proc` wypisuje `unavailable` i nie zmienia kodu wyjścia.

Typowe przypadki:

- **Bar się nie pojawia** — brak `wlr-layer-shell` w kompozytorze albo zły `bar.output`; sprawdź `doctor` i log shella.
- **Tray pusty** — watcher StatusNotifier zajęty przez inny pasek; `doctor` pokazuje przyczynę, `modules.tray.mode = "force"` wymusza hostowanie.
- **Brak pogody** — brak sieci albo złe `latitude`/`longitude`; błąd HTTP jest logowany, a etykieta po prostu znika.
- **Brak tekstu piosenki** — LRCLIB nie ma synced lyrics dla utworu; panel pokazuje `No synced lyrics`, nie pustkę.
- **Config nie działa** — literówka w TOML zostawia stary config i loguje błąd parsowania; popraw plik i zapisz ponownie (albo `cookieshell msg reload`).

## Budżet wydajności

- RSS w idle: cel < 150 MB.
- CPU w idle: bez animacji brak redraw; zegar 1 s, audio 1 s, bateria 30 s.
- GPU w idle: cel < 3%.

RSS i CPU mierzy `cookieshell doctor --perf`. GPU nie jest mierzone przez shell — nie ma przenośnego licznika. Sprawdzaj ręcznie `nvtop` (AMD/Intel) albo `radeontop` (AMD) na statycznym barze.

## Dokumentacja

- [`docs/driftwm-blur.md`](docs/driftwm-blur.md) — blur: protokół, fallback, weryfikacja.
- [`docs/superpowers/specs/2026-12-11-cookieshell-design.md`](docs/superpowers/specs/2026-12-11-cookieshell-design.md) — projekt.
