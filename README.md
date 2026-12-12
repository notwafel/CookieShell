# CookieShell

Bar i panel dla kompozytora [driftwm](https://github.com/driftwm/driftwm), napisany w Rust (iced + `iced_exwlshell`). Bez Quickshella i QML. Jedna warstwa `wlr-layer-shell` na bar, osobne powierzchnie na panel, menu i scrim, przezroczyste tło z blurem od kompozytora.

Kontrakt IPC driftwm: `main` z 2026-12-11. Brakujące pole w odpowiedzi `state` nigdy nie jest błędem parsowania.

## Instalacja

### Zalecana: skrypt instalacyjny

```sh
./scripts/install.sh
```

Skrypt buduje binarkę w trybie release, instaluje ją do `~/.local/bin/cookieshell` i wypisuje dalsze kroki. Wymaga `cargo` oraz działającego sesyjnego Waylanda przy pierwszym uruchomieniu.

### Ręcznie

```sh
cargo build --release
install -Dm755 target/release/cookieshell ~/.local/bin/cookieshell
```

Następnie dodaj autostart do configu driftwm. Instalator wypisuje gotowy blok, ale celowo go nie wpisuje: repo zna ścieżkę pliku, nie zna jednak klucza autostartu Twojej wersji driftwm. Sprawdź linię przed wklejeniem:

```toml
# >>> cookieshell >>>
exec-once = "/home/twoj-user/.local/bin/cookieshell"
# <<< cookieshell <<<
```

Instalator wypisuje dokładną ścieżkę wynikającą z `--prefix` (domyślnie `~/.local/bin/cookieshell`). Jeśli Twoja wersja driftwm używa innej nazwy niż `exec-once`, dopasuj ją do dokumentacji tej wersji.

Możesz też uruchomić shell z terminala w sesji Wayland:

```sh
cookieshell
```

## Zależności

CookieShell nie wymaga `playerctl` — MPRIS jest czytany bezpośrednio przez `zbus`. Zewnętrzne programy są opcjonalne: brak narzędzia oznacza tylko, że dany moduł zostanie ukryty (`doctor` pokaże `warn`).

| Program | Pakiet (Arch) | Do czego |
|---|---|---|
| `wpctl` | `wireplumber` | głośność i mute (PipeWire) |
| `checkupdates` | `pacman-contrib` | licznik aktualizacji w zakładce About |
| `nm-connection-editor` | `network-manager-applet` | „Open network settings” z menu Wi-Fi |
| `bluetoothctl` | `bluez-utils` | parowanie nowych urządzeń (przycisk w menu Bluetooth) |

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
| `bar.radius` | u32 | `18` | live |
| `bar.font` | string | `"Inter"` | restart |
| `bar.font_size` | f32 | `13.0` | restart |
| `bar.background` | string `#RRGGBBAA` | `"#1c1c1ecc"` | live |
| `bar.foreground` | string `#RRGGBBAA` | `"#f5f5f7"` | live |
| `bar.muted` | string `#RRGGBBAA` | `"#a1a1a6"` | live |
| `bar.accent` | string `#RRGGBBAA` | `"#8ab4ff"` | live |
| `bar.border` | string `#RRGGBBAA` | `"#ffffff1a"` | live |
| `island.width_collapsed` | u32 | `320` | restart |
| `island.width_expanded` | u32 | `640` | restart |
| `island.radius` | u32 | `22` | live |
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

Aplikacja ustawień pod `SUPER+S` jest **planowana, jeszcze nie wydana**. Nie ma jej w tej wersji; cała konfiguracja to plik TOML opisany wyżej.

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
