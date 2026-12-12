# CookieShell Settings — plan implementacji

Data: 2026-12-12. Zakres: osobna aplikacja ustawień (`cookieshell-settings`) uruchamiana
skrótem `SUPER+S`, zapisująca ten sam `config.toml`, który czyta shell (hot reload z Task 18).

## Zasady

- Rust + iced 0.14 + `iced_exwlshell` (normalne okno xdg, nie layer shell). Bez nowych crate'ów.
- Wygląd: przezroczyste + blur, Material 3, spójne z Dynamic Island. Własny design system
  (`src/bin/settings/design.rs`): tokeny odstępów, typografii, promieni i cieni.
- Plik ≤ 300 linii; `main.rs` binarki ≤ 120.
- Każda zmiana zapisuje config atomowo (temp + rename) po 400 ms debounce, z backupem
  `<config>.bak` przy pierwszym zapisie sesji.
- Aplikacja czyta i pisze **ten sam** `config::Config`; nowe sekcje są `#[serde(default)]`,
  więc stary config bez nich działa.
- Okno: 1180×760, CSD, `app_id = "cookieshell-settings"`, `BlurOption::FullRegion`.
  `Escape` zamyka. Zamknięcie okna kończy proces.
- Profil: `$USER` + `~/.face` (odczyt); wybór zdjęcia kopiuje plik do `~/.face` i `~/.face.icon`.
  Modal pokazuje avatar, nazwę użytkownika i przycisk „Zmień zdjęcie”.
- Lewa szyna: avatar, Home (domyślnie), separator, Wallpaper (nieaktywna — na razie nic nie robi),
  Appearance, Desktop.
- „Floating”: normalne okno xdg, bez tile'owania; na driftwm okna i tak leżą swobodnie na kanwie.

## Decyzje

- **Palety** to dane, nie kod UI: `src/theme/palette.rs` z 40 nazwami ze screenshotu (+ szary default + `dynamic`).
  `[appearance.colors] palette = "navy"`; jawne kolory w `[bar]` mają pierwszeństwo.
  `palette = "dynamic"` liczy paletę z tapety (`[appearance.colors] wallpaper = "<path>"`).
- **Dynamic** (jak DarkShadowShell `test/all-branches`): próbkujemy obraz, grupujemy piksele po
  odcieniu, wybieramy akcent o najlepszym kontraście do tła; brak pliku → szary default.
  Implementacja własna na `image` (już w zależnościach), bez nowych crate'ów.
- **Fonty**: lista z `fc-list` (fallback: pusta lista + komunikat). Podglądy na żywo przez
  `Font::with_name`. Shell aplikuje fonty przez `Theme::font(kind)` w barze/island/panelu/menu.
- **Shapes**: 36 kształtów rysowanych `canvas` (koło, kwadrat, flower, cookie 4/6/7/9/12,
  burst, soft burst, boom, puffy…). Kształt trafia na awatar, ikonę pogody i okładkę muzyki.
  Island pozostaje zaokrąglonym prostokątem (blur region jest prostokątny).
  Corners: mnożnik 0.5–2.0, 1.0 = Material 3.
- **Components**: ikony w przełącznikach, chipsy, grubość slidera, falisty progress + grubość,
  podgląd buttonów. Shell aplikuje grubość slidera (volume) i falisty progress (Music).
- **Cursors**: lista motywów z `~/.icons`, `~/.local/share/icons`, `/usr/share/icons`
  (katalog `cursors/`), rozmiar 16–48 (default 24). Zapis do `~/.config/cookieshell/env`
  (`XCURSOR_THEME`, `XCURSOR_SIZE`); shell eksportuje je procesom potomnym. Pełne zastosowanie
  po relogu — UI to mówi wprost.
- **Windows**: dotyczy **okien CookieShella** (bar, panel, menu, settings): grubość obramowania,
  promień, cienie i ich pod-przełączniki. Ramki innych aplikacji to driftwm — UI to mówi wprost,
  nie zgadujemy kluczy `window_rules`.
- **Terminal**: podgląd z prawdziwego `hostinfo`; Fastfetch (włącz przy otwarciu, logo
  Distro/Cookie/None, info Everything/Main/Little, labels Words/Icons, kolory motywu) generuje
  `~/.config/fastfetch/config.jsonc` + init dla wybranej powłoki (fish/zsh/bash, default fish)
  i dokleja oznaczony blok `source` do rc **tylko wybranej** powłoki (backup, idempotentnie).
- **Infinity Desktop**: `mode`, `snap_back`, `active_radius`, `idle_ms`, edytor listy desktopów
  (nazwa, label, x, y, zoom; min 1). Zapis do istniejącej sekcji `[desktops]`.
- **SUPER+S**: `install.sh` wypisuje snippet `[keybindings] "mod+s" = "spawn cookieshell-settings"`
  (nie edytuje driftwm configu automatycznie — nie znamy pełnej składni).
- **Bezpieczeństwo zapisu**: walidacja przed zapisem (skończone liczby, unikalne nazwy desktopów,
  zakresy), zapis tylko znanych kluczy, nigdy nie usuwamy komentarzy w cudzych plikach.
- **Zapis configu**: wszystkie struktury `config::*` dostają `Serialize`; aplikacja zapisuje cały
  znany config atomowo (`temp` + `rename`), z jednym backupem `<config>.bak` na sesję. Komentarze
  w pliku nie są zachowywane — README i UI mówią to wprost. Nieznane klucze i tak zgłasza loader.
- **Klucze `[appearance.components]`** ograniczone do czterech, które coś robią:
  `icons_in_switches`, `slider_thickness`, `wavy_progress`, `progress_thickness`. Chipsy i buttony
  to statyczne podglądy w UI, bez kluczy w configu.

## Taski

### S1 — Fundament: config, palety, binarka, szyna, Home, profil
Pliki: `src/config/appearance.rs`, `src/config/terminal.rs`, `src/config/mod.rs` (pola + defaults),
`src/theme/palette.rs`, `src/bin/settings/{main,app,message,design,rail,home,profile,save}.rs`,
`Cargo.toml` (`[[bin]]`).
Testy: lookup palety, round-trip configu, walidacja zapisu, ścieżka avatara, nawigacja.
Bramka: test/clippy/fmt.

### S2 — Appearance > Themes (palety + Dynamic)
Pliki: `src/bin/settings/pages/colors.rs`, `src/theme/dynamic.rs` (+ testy).
Testy: 41 palet obecnych, kontrast akcentu, dynamiczny wybór na syntetycznym obrazie,
brak pliku → default.

### S3 — Appearance > Fonts
Pliki: `src/bin/settings/pages/fonts.rs`, `src/bin/settings/fonts.rs` (fc-list, cache).
Testy: parsowanie/dedup/sort rodzin, mapowanie rozmiaru 80–140%, round-trip.

### S4 — Appearance > Shapes
Pliki: `src/bin/settings/pages/shapes.rs`, `src/bin/settings/shapes.rs` (geometria canvas).
Testy: komplet 36 nazw, liczba płatków, skalowanie promieni, round-trip.

### S5 — Appearance > Components i Cursors
Pliki: `src/bin/settings/pages/components.rs`, `src/bin/settings/pages/cursors.rs`,
`src/bin/settings/icons.rs` (skan motywów), `src/util/env_file.rs`.
Testy: skan motywów w tempdir, clamp rozmiaru, treść env, round-trip.

### S6 — Appearance > Windows
Pliki: `src/bin/settings/pages/windows.rs`, `src/theme/window_style.rs`.
Testy: rozwiązywanie stylu, clamp cieni, round-trip.

### S7 — Desktop > Terminal + Fastfetch
Pliki: `src/bin/settings/pages/terminal.rs`, `src/bin/settings/fastfetch.rs`,
`src/util/rc_block.rs` (idempotentny blok).
Testy: JSON dla każdego presetu, insert/remove bloku, wybór powłoki, podgląd z hostinfo.

### S8 — Desktop > Infinity Desktop
Pliki: `src/bin/settings/pages/desktop.rs`.
Testy: add/remove/rename, walidacja, round-trip do `[desktops]`.

### S9 — Shell czyta wygląd
Pliki: `src/theme.rs`, `src/views/*`, `src/surfaces/*`, `src/app/subs.rs`, `src/util/spawn.rs`.
Zakres: fonty (bar/island/panel/menu), shape na ikonie pogody i okładce, grubość slidera volume,
falisty progress w Music, cienie/obramowania powierzchni, env kursorów dla procesów potomnych,
hot reload tych pól.
Testy: mapowanie config→theme, geometria fali, env w spawn.

### S10 — Dokumentacja i integracja
`README.md` (sekcja Ustawienia + snippet `SUPER+S`), `scripts/install.sh` (instaluje obie binarki),
`doctor` (opcjonalnie: obecność binarki ustawień), finalny review całej gałęzi.
