# CookieShell — design

Data: 2026-12-11
Status: draft do akceptacji
Autor: wspólnie (operator + agent)

## 1. Intent

CookieShell to bar + panel dla kompozytora **driftwm**, napisany w Rust, bez Quickshella i bez QML. Ma dać wygląd z referencji (transparent + blur, dynamic island, spójny tray), zużywać mało RAM i GPU oraz być w całości sterowany plikiem konfiguracyjnym.

Dlaczego: obecny shell na referencji (DarkShadowShell, Hyprland + Quickshell) zjada 0.5–2 GB RAM i ~15% GPU. CookieShell ma robić to samo wizualnie przy koszcie rzędu 100–150 MB RAM i kilku procent GPU.

## 2. Cele

- Bar w trzech strefach: lewa (logo, desktopy, tytuł aktywnego okna), środek (dynamic island), prawa (power, wifi, bluetooth, audio, tray).
- Dynamic island: zwinięta pokazuje datę, godzinę, pogodę, głośność; klik rozwija panel z zakładkami Today / System / About / Music.
- Płynne animacje otwierania, przełączania zakładek i trybu lyrics.
- Tray przez StatusNotifierItem z własnym renderowaniem ikon i menu (nie natywne menu aplikacji).
- Muzyka przez MPRIS; lyrics synced z LRCLIB.
- Wszystko konfigurowalne w TOML, hot reload.
- Transparentność i blur: blur robi kompozytor (driftwm window rule), nie shell.
- Brak crasha, gdy brakuje usługi (MPRIS, NM, BlueZ, tray, sieć).

## 3. Non-goals (v1)

- GUI do ustawień (przyszły rok).
- Własny fork driftwm.
- Prawdziwe, ukrywane workspaces. driftwm ma jedną kanwę; „desktop” = obszar kanwy.
- Notification daemon, launcher, lock screen, wallpaper daemon.
- Łączenie z nową siecią Wi-Fi i parowanie nowych urządzeń BT (v1 tylko status, toggle, znane sieci/urządzenia; pełne dialogi w M5+).
- Quickshell, QML, GTK, Electron.

## 4. Anti-goals

- >200 MB RSS w idle.
- >5% GPU w idle na statycznym barze.
- Widoczne klatkowanie animacji.
- Zmiana wymagająca rekompilacji.
- Crash lub pusty bar, gdy jedna usługa D-Bus nie działa.
- Blur rysowany shaderem po stronie shella.

## 5. Ograniczenia

- driftwm: smithay, jedna kanwa, bookmarks, IPC po Unix sockecie (`driftwm msg`, `subscribe`).
- `wlr-layer-shell` wspierany. Powierzchnie warstwowe mogą dostać `blur = true` z window rule (potwierdzone w `src/render/layers.rs`).
- driftwm obsługuje `ext-background-effect-v1` (klient sam zgłasza region blur), a `iced_exwlshell` wystawia `BlurRegions`. To preferowana droga, bo nie wymaga edycji configu kompozytora.
- Globalne `[decorations] blur` **nie** obejmuje layer surfaces; per-rule lub per-klient region jest wymagany.
- Kompozytor nie udostępnia API „pokaż tylko okna z obszaru X”. Wszystkie okna są zawsze na kanwie.
- Jeden watcher StatusNotifier na sesję, ale wielu hostów. Jeśli watcher należy do waybara, `auto` nie rysuje tray (żeby nie dublować ikon); `force` pozwala hostować mimo to.
- System: Arch Linux, Wayland, PipeWire, NetworkManager, BlueZ.

## 6. Rozważane podejścia

### A. Bookmarki jako desktopy (wybrane)

Shell trzyma definicje desktopów w swoim configu. Przełączenie = `Camera` + opcjonalny `Zoom`. Aktywny desktop = najbliższy kamerze. Zajęty = ma przypisane okno (najbliższy desktop dla pozycji okna). Zero zmian w kompozytorze.

Koszt: mały. Minus: okna innych desktopów nadal są na kanwie i widać je przy panowaniu. „Fixed mode” może tylko przywracać kamerę, nie zablokuje gestów.

### B. Fork driftwm

Prawdziwe canvasy i ukrywanie okien. Odrzucone: utrzymywanie forka eksperymentalnego, robionego AI kompozytora, każdy bug nasz, każdy upstream commit to konflikt.

### C. Przesuwanie okien poza ekran / suspend

Odrzucone: psuje alt-tab, session restore i stan aplikacji.

## 7. Stack

- Język: Rust 2024, MSRV zgodny z iced 0.14.
- UI: `iced` 0.14 + `iced_exwlshell` 0.21 (layer-shell, wiele powierzchni, popupy traktujemy jako eksperymentalne i nie używamy ich).
- Renderer: wgpu.
- D-Bus: `zbus` (MPRIS, NetworkManager, BlueZ, SNI, DBusMenu, logind).
- Async: tokio (feature iced).
- Serializacja: `serde`, `serde_json`, `toml`.
- HTTP: `reqwest` z rustls (LRCLIB, Open-Meteo).
- Obrazy: `image` (album art, ikony tray).
- Ikony: wbudowane SVG (Lucide, ISC) + `iced` svg feature.
- Fonty: systemowe przez `fontdb`, fallback wbudowany.
- Logi: `tracing` + `tracing-subscriber`.
- Config hot reload: `notify` + debounce 250 ms.
- Testy: `cargo test`, `clippy -D warnings`, `rustfmt`.

## 8. Architektura procesu

Jeden binarny crate `cookieshell`, moduły:

```
src/
  main.rs            # start iced, CLI
  app.rs             # stan UI, Message, update, view
  config.rs          # schema, load, merge, watch
  theme.rs           # kolory, typografia, spacing, radius
  ipc/
    mod.rs           # serde typy driftwm
    client.rs        # socket, request/reply
    subscribe.rs     # strumień stanu do iced Subscription
    control.rs       # własny socket CLI (desktop next, toggle-island)
  desktop.rs         # model desktopów, przypisanie okien, aktywny
  surfaces/
    bar.rs           # lewa strefa, island collapsed, prawa strefa
    panel.rs         # rozwinięty panel, zakładki
    menu.rs          # menu tray
    scrim.rs         # klik poza panelem
  widgets/           # wspólne: pill, icon_button, slider, ring, card
  tabs/
    today.rs
    system.rs
    about.rs
    music.rs
    lyrics.rs
  services/
    mpris.rs
    lyrics.rs
    weather.rs
    audio.rs
    network.rs
    bluetooth.rs
    power.rs
    battery.rs
    sysinfo.rs
    tray/
      mod.rs         # SNI watcher + itemy
      dbusmenu.rs    # layout i eventy
      icon.rs        # pixmap -> iced image
  util/              # truncate, easing, spring, lrc parser
```

Zasady:

- UI jest jednowątkowe (iced). Wszystkie usługi komunikują się przez `Message` i `Subscription`. Brak `Arc<Mutex<...>>` w stanie UI.
- Każda usługa ma własny typ stanu i własny błąd; brak usługi = stan `Unavailable`, nie panic.
- Żadnych `unwrap()` w ścieżkach runtime poza niezmiennikami udowodnionymi typem.

## 9. Powierzchnie Wayland

Cztery niezależne layer surfaces, wszystkie z namespace `cookieshell-*`:

| Namespace | Layer | Anchor | Rozmiar | Rola |
|---|---|---|---|---|
| `cookieshell-bar` | Top | top, left, right | pełna szerokość × `bar.height` | bar + zwinięta island |
| `cookieshell-panel` | Overlay | top, center | `island.width_expanded` × wysokość zakładki | rozwinięty panel |
| `cookieshell-menu` | Overlay | top, right | 280 × dynamiczna | menu tray |
| `cookieshell-scrim` | Top | top, left, right, bottom | pełny ekran minus bar | zamykanie klikiem |

- `cookieshell-bar` ma powierzchnię `bar.height` i `exclusive_zone = bar.height`; compositor dolicza do strefy `margin`, więc zarezerwowane jest dokładnie `height + margin` i okna zaczynają się na dolnej krawędzi baru.
- Panel i menu startują ukryte; pokazywane przez `iced_exwlshell` (open/close surface), nie przez zmianę przezroczystości całego ekranu.
- Scrim pokazuje się razem z panelem/menu, anchored z górnym marginesem równym wysokości baru. Klik w scrim zamyka panel.
- `Escape` zamyka panel: panel powstaje z keyboard interactivity `Exclusive` na czas otwarcia (`OnDemand` dawałby fokus dopiero po kliknięciu w panel, więc Escape nie działałby od razu). Scrim i tak blokuje kliknięcia w okna, więc panel jest modalny.
- Popupy xdg nie są używane (eksperymentalne w iced_exwlshell).

**Wyjście (output).** v1 rysuje wszystkie powierzchnie na jednym outputcie: `[bar] output = "auto" | "<nazwa>"`. `auto` bierze output, na którym jest kursor przy starcie (fallback: pierwszy aktywny). Panel, menu i scrim są na tym samym outputcie co bar. `cookieshell msg desktop ...` działa na tym outputcie. Multi-output (bar na każdym ekranie, per-output aktywny desktop, panel na ekranie kliknięcia) to M7; architektura stanu od początku trzyma dane per-output, ale v1 renderuje jeden.

## 10. Blur i przezroczystość

Shell rysuje półprzezroczyste tło (`#1c1c1ecc` itd.). Blur zapewnia driftwm, na dwa sposoby:

1. **Preferowany: region od klienta.** `iced_exwlshell` wystawia `BlurRegions`; shell zgłasza prostokąty pigułek/panelu przez `ext-background-effect-v1`. Zero konfiguracji po stronie użytkownika, blur dokładnie tam, gdzie trzeba.
2. **Fallback: window rule.** Jeśli region nie zadziała (starszy driftwm), `doctor` wypisuje snippet do `~/.config/driftwm/config.toml`:

```toml
[[window_rules]]
app_id = "cookieshell-bar"
blur   = true

[[window_rules]]
app_id = "cookieshell-panel"
blur   = true

[[window_rules]]
app_id = "cookieshell-menu"
blur   = true
```

Bez obu dróg shell nadal działa, tylko tło jest płaskie. `doctor` rozróżnia „brak protokołu” od „brak reguły”.

`corner_radius` i `shadow` na layer surfaces są opt-in; nie polegamy na nich. Zaokrąglenia rysuje iced, cień zostaje w granicach powierzchni (padding).

## 11. Model desktopów

Config:

```toml
[desktops]
mode = "canvas"        # "canvas" | "fixed"
active_radius = 900    # jednostki kanwy
snap_back = false      # tylko fixed: wróć na aktywny po bezczynności
idle_ms = 800
show = "dots"          # "dots" | "icons" | "count"
max_title_chars = 40

[[desktops.items]]
name  = "main"
label = "1"
x     = 0
y     = 0
zoom  = 1.0
```

- **Źródło prawdy**: config CookieShella. Nie czytamy ani nie zapisujemy bookmarków driftwm. Dzięki temu jest jedno miejsce z pozycjami i zoomem, a istniejące bookmarks użytkownika zostają nietknięte.
- **Przełączenie**: wyślij `{"Camera":[x,y]}` i, jeśli `zoom` ustawiony, `{"Zoom":zoom}`. Shell ignoruje własny feedback przez 500 ms, żeby nie migać.
- **Aktywny**: desktop o minimalnej odległości euklidesowej od `camera` danego outputu. Jeśli odległość > `active_radius`, zostaje ostatni aktywny (histereza). Liczone per output, nawet jeśli v1 renderuje jeden.
- **Zajęty**: okno przypisane do najbliższego desktopu po `position`. Nie liczą się: `is_widget`, `suspended`, oraz wpisy z top-level `pinned` i `fullscreen` (dopasowane po `id`). Baseline: driftwm `main` z 2026-12-11; `windows[]` ma `id, app_id, title, position, size, is_focused, is_widget, suspended, mode, pid`, a pinned/fullscreen są w osobnych tablicach.
- **Licznik**: `count` = liczba przypisanych okien. `dots` = kropki (max 3). `icons` = ikony `app_id` (max 4).
- **Tytuł aktywnego okna**: `is_focused` z feedu, obcięty do `max_title_chars` z elipsą.
- **Fixed mode**: dodatkowo `snap_back` po `idle_ms` bez zmian kamery, jeśli poza `active_radius`. Gesty pozostają aktywne; to świadome ograniczenie, nie blokada.
- **Brak desktopów w configu**: shell działa jak zwykły bar bez lewej strefy desktopów.
- **Klawisze**: shell nie przejmuje i nie nadpisuje `mod+1..4` driftwm (te nadal chodzą do bookmarków). Przełączanie desktopów to `cookieshell msg desktop ...`; użytkownik sam binduje, jeśli chce. `doctor` wykrywa kolizję i pokazuje gotowy snippet.

## 12. Źródła danych

| Dane | Źródło | Częstotliwość |
|---|---|---|
| Okna, kamera, zoom, focus | driftwm `subscribe` (JSON line) | per event, throttle 30 Hz |
| Desktopy | własny config | hot reload |
| MPRIS | zbus, `org.mpris.MediaPlayer2.*` | sygnały + position 500 ms gdy playing |
| Lyrics | LRCLIB HTTP, cache LRC | raz na utwór |
| Pogoda | Open-Meteo HTTP | 15 min |
| Głośność/mikrofon | `wpctl` (get/set), poll 1 s, debounce 40 ms | 1 s |
| Wi-Fi | NetworkManager D-Bus | sygnały + 5 s |
| Bluetooth | BlueZ D-Bus | sygnały |
| Bateria | `/sys/class/power_supply` | 30 s |
| CPU/RAM/disk/temp | `/proc`, `/sys` | 2 s (tylko gdy panel otwarty) |
| Power | logind/systemctl | akcja |
| Tray | SNI + DBusMenu przez zbus | sygnały |

Subskrypcja driftwm: parser odrzuca nieznane pola (`#[serde(default)]`), throttluje do 30 Hz i nie wywołuje redraw, jeśli snapshot się nie zmienił. Kontrakt: driftwm `main` z 2026-12-11. Wersję zapisujemy w README i sprawdzamy w `doctor`; brak pola nigdy nie jest błędem parsowania.

Fullscreen: jeśli `outputs.<bar_output>.fullscreen` nie jest puste, bar się chowa (`[bar] hide_on_fullscreen = true`, default), a panel nie otwiera się. Po wyjściu z fullscreen bar wraca.

## 13. Dynamic island — wygląd i zachowanie

### Zwinięta (w barze)

Pigułka na środku: ikona/logo, data `Fri · 11/12`, godzina `18:59`, pogoda `0°` + ikona, słupki głośności. Szerokość animowana sprężyną. Klik = open panel. Prawy klik = quick menu (play/pause, mute).

### Rozwinięta

Panel pod barem, ten sam gradient/glass, zaokrąglenie 24 px. Górny rząd: cztery pill-taby z ikoną i etykietą; aktywny tab ma jaśniejsze tło i delikatny glow. Przejście między tabami: crossfade treści 180 ms + przesunięcie 8 px; wysokość panelu zmienia się skokowo przy zmianie tabu (surface resize), treść animuje się wewnątrz.

#### Today

Lewa kolumna: dzień tygodnia, duża data, pogoda (ikona, temperatura, opis, miasto). Prawa: miesiąc + siatka kalendarza, dzisiejszy dzień podświetlony. Dół: pasek postępu dnia z procentem. Wszystko na przezroczystym tle, bez ciemnej karty.

#### System

Zaprojektowany od zera, spójny z całością:

- Górny rząd: trzy duże karty: CPU (ring %), RAM (ring %), Dysk (ring %).
- Środkowy: sieć (SSID, IP, ↓/↑), bateria (%, czas), temperatura.
- Dół: skróty: mute mikrofonu, tryb oszczędzania, odświeżanie, otwórz `btop`/`nm-connection-editor`.

Brak wykresów historycznych w v1 (tylko wartości bieżące).

#### About

Hostname, dystrybucja, kernel, driftwm version, CookieShell version, uptime, sesja. Duża ikona systemu/logo. Karta informacyjna transparentna, nie ciemna. Sekcja „Updates”: jeśli `checkupdates` dostępne, pokaż liczbę; przycisk otwiera terminal z `sudo pacman -Syu`. Bez własnego updatera.

#### Music

Okładka po lewej (zaokrąglona), tytuł, artysta, album. Pasek postępu z czasem. Przyciski prev/play/next. Prawy górny przycisk `Lyrics` przełącza tryb lyrics. **Bez** fal dźwiękowych pod tytułem.

#### Lyrics

Panel rośnie do ~720 × 220. Trzy linie: poprzednia (przygaszona), aktualna (większa, jaśniejsza, delikatny glow), następna (przygaszona). Przewijanie sprężyną, timing z MPRIS position + offset z configu. Brak synced lyrics = komunikat „No synced lyrics”, nie pustka. Źródło: LRCLIB, cache w `~/.cache/cookieshell/lyrics/<sha256>.lrc`.

## 14. Prawa strefa

Kolejność: power, wifi, bluetooth, głośność, tray.

- **Power**: klik otwiera menu: Lock, Logout, Suspend, Reboot, Shutdown. Potwierdzenie tylko dla Reboot/Shutdown (klik drugi raz w 3 s).
- **Wi-Fi**: ikona zależna od siły sygnału; klik otwiera listę sieci (SSID, siła, zabezpieczenie), toggle radia, „Open network settings” (`nm-connection-editor`). Łączenie z nową siecią w v1 przez systemowy edytor.
- **Bluetooth**: status + lista znanych urządzeń, connect/disconnect, toggle adaptera. Parowanie nowych w v1 przez `bluetoothctl` w terminalu (przycisk).
- **Głośność**: klik otwiera suwak sink + mute, suwak mikrofonu + mute. Scroll na ikonie zmienia głośność.
- **Tray**: ikony SNI, max `modules.tray.max_items`; nadmiar w „overflow” menu. Lewy klik = Activate, środkowy = SecondaryActivate, prawy = własne menu.

**Role SNI.** Watcher (`org.kde.StatusNotifierWatcher`) i host to dwie role. `[modules.tray] mode`:

- `"auto"` (default): jeśli nazwa watchera jest wolna, CookieShell ją zajmuje i jest hostem. Jeśli watcher należy do kogoś innego (waybar), tray jest ukryty, a `doctor` mówi dlaczego — bez duplikatów ikon.
- `"force"`: rejestruje się jako host przy cudzym watcherze. Świadome duplikaty, do testów lub gdy inny host nie rysuje ikon.
- `"off"`: brak tray.

CookieShell zawsze jest hostem własnych itemów; nie renderuje ikon z cudzego hosta.

### Menu tray (własne)

Renderowane z DBusMenu: nagłówek (ikona, nazwa, status „Running in the background”), pozycje, separatory, na dole akcja destrukcyjna (jeśli item wystawia Quit/Close) w kolorze `danger`. Hover = jaśniejsze tło. Klik = `Event(id, "clicked")`. `AboutToShow` wywoływane przed otwarciem. Brak menu = prawy klik robi Activate.

## 15. Konfiguracja

Plik: `~/.config/cookieshell/config.toml` (respektuje `XDG_CONFIG_HOME`). Brak pliku = wbudowane defaulty. Hot reload, błąd parsowania nie zabija procesu: zostaje ostatni dobry config + toast w logach.

Szkielet:

```toml
[bar]
output = "auto"
hide_on_fullscreen = true
height = 36
margin = 8
padding = 12
radius = 18
font = "Inter"
font_size = 13
background = "#1c1c1ecc"
foreground = "#f5f5f7"
muted = "#a1a1a6"
accent = "#8ab4ff"
border = "#ffffff1a"

[island]
width_collapsed = 320
width_expanded = 640
radius = 22
show_weather = true
show_volume = true
tabs = ["today", "system", "about", "music"]

[modules.weather]
provider = "open-meteo"
latitude = 51.2465
longitude = 22.5684
units = "metric"

[modules.music]
lyrics = true
lyrics_provider = "lrclib"
lyrics_offset_ms = 0

[modules.tray]
mode = "auto"
max_items = 8

[modules.audio]
step = 5

[modules.power]
confirm = ["reboot", "shutdown"]
```

Każda sekcja opcjonalna. Nieznane klucze = warning, nie błąd.

**Hot reload.** Live: kolory, przezroczystość, widoczność modułów, lista desktopów, współrzędne pogody, offset lyrics, `max_title_chars`, `tray.mode`. Wymaga restartu: `bar.height`, `bar.output`, `bar.font`, `bar.font_size`, `island.width_*`. Po zmianie wymagającej restartu shell pokazuje w logu i w `doctor` jasny komunikat; nie próbuje rekreować powierzchni w locie. To świadomy kompromis: mniej stanów pośrednich i bugów.

## 16. Własne IPC (CLI)

Osobny socket `$XDG_RUNTIME_DIR/cookieshell.sock`, 0600, JSON line:

```
cookieshell msg desktop <name|next|prev|1..N>
cookieshell msg toggle-island [today|system|about|music|lyrics]
cookieshell msg reload
cookieshell msg doctor
```

Do bindowania w driftwm:

```toml
[keybindings]
"mod+1" = "spawn cookieshell msg desktop 1"
"mod+2" = "spawn cookieshell msg desktop 2"
"mod+Tab" = "spawn cookieshell msg desktop next"
```

Uwaga: `mod+1..4` w driftwm domyślnie chodzą do bookmarków. Shell ich nie nadpisuje; jeśli użytkownik chce nimi przełączać desktopy, sam zmienia bindingi (snippet wyżej). `doctor` wykrywa kolizję.

`doctor` sprawdza: socket driftwm, wersję driftwm, reguły blur / protokół blur, MPRIS, NM, BlueZ, SNI watcher/host, fonty, LRCLIB, output, kolizje klawiszy.

## 17. Wydajność

- Idle: brak animacji = brak redraw. Clock tick 1 s, audio poll 1 s, battery 30 s.
- Panel otwarty: system stats 2 s, MPRIS position 500 ms tylko gdy `Playing`.
- Animacje: spring, 60 FPS, tylko podczas przejścia; po ustabilizowaniu stop.
- Feed driftwm: throttle 30 Hz, pomijanie identycznych snapshotów.
- Cache: okładki i lyrics na dysku; pogoda w pamięci.
- Budżet: RSS < 150 MB idle, GPU < 3% idle. Pomiar w `doctor --perf`.

## 18. Milestones

| # | Zakres | Kryterium akceptacji |
|---|---|---|
| M0 | Scaffold, config, theme, logi, IPC driftwm, model stanu, puste surfaces | `cargo run` pokazuje przezroczysty bar; `subscribe` aktualizuje stan; testy configu i parsera |
| M1 | Lewa strefa: logo, desktopy, zajętość, tytuł, przełączanie + CLI | Klik desktopu zmienia kamerę; aktywny/zajęty zgodny z feedem; testy przypisania |
| M2 | Island zwinięta + panel + Today/System/About + animacje + scrim/Escape | Otwarcie/zamknięcie bez migania; przełączanie tabów; Escape i klik poza zamykają |
| M3 | Prawa strefa: power, audio, wifi/bt status, bateria | Menu power działa; scroll zmienia głośność; brak usług = ukryta ikona, nie crash |
| M4 | Music + MPRIS + lyrics + tryb lyrics | Metadane i kontrola gracza; linie zgadzają się z pozycją; cache |
| M5 | Tray SNI + DBusMenu + własne menu | Ikony widoczne; prawy klik renderuje menu w naszym stylu; akcje działają |
| M6 | Polish: hot reload, doctor, README, perf, testy integracyjne | Budżety spełnione; `doctor` zielony; dokumentacja instalacji |
| M7 | Multi-output: bar na każdym ekranie, per-output aktywny desktop, panel na ekranie kliknięcia | Dwa monitory: niezależne desktopy i panele; brak migania między ekranami |

Snowflake rule: każdy milestone kończy się zielonym `cargo test`, `clippy`, `fmt` i ręcznym testem w nested driftwm (`driftwm --backend winit`).

## 19. Testy

- Unit: config parse/merge/defaults, truncate, spring, LRC parser, wybór linii lyrics, przypisanie okien do desktopów, aktywny desktop z histerezą, mapowanie MPRIS metadata.
- Integracyjne: fake driftwm socket serwujący snapshoty; fake MPRIS przez zbus (opcjonalnie); testy modelu bez UI.
- Manualne: nested driftwm + shell; scenariusze: brak socketu, brak MPRIS, brak NM, brak tray, watcher zajęty, zmiana configu (live i restart), fullscreen, 100 okien, pan/zoom podczas otwartego panelu.
- Brak testów pixelowych w v1.

## 20. Ryzyka

| Ryzyko | Mitygacja |
|---|---|
| iced_exwlshell młode API, zmiany między wersjami | pin wersji, abstrakcja nad surface, brak popupów |
| driftwm eksperymentalny, IPC się zmieni | tolerancyjny parser, `doctor` wykrywa wersję |
| Blur: protokół nieobsługiwany lub brak reguły | klient zgłasza region; fallback rule + `doctor` + snippet |
| SNI watcher zajęty przez inny bar | `auto` ukrywa tray i mówi dlaczego; `force` świadomie duplikuje |
| Feed per-frame przy pan/zoom | throttle 30 Hz + diff |
| Fonty systemowe | fontdb + wbudowany fallback |
| Album art / lyrics HTTP | timeout, cache, graceful empty state |
| Kolizja `mod+1..4` z bookmarkami driftwm | shell nie nadpisuje; `doctor` pokazuje snippet i ostrzega |

## 21. Decyzje pozostawione builderowi

- Dokładne stałe sprężyn i easingów.
- Dobór ikon (Lucide) i ich mapa dla app_id.
- Mikro-layout kart w System.
- Czy `icons` w desktopach pokazuje ikony aplikacji, czy tylko kropki (default: dots).
- Format cache lyrics (raw LRC vs sparsowane JSON).
- Sposób liczenia pozycji menu tray (deterministyczny z szerokości configu).
