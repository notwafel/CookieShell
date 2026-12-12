# Blur w CookieShell

Shell rysuje półprzezroczyste tło (np. `bar.background = "#1c1c1ecc"`). Rozmycie pod spodem zapewnia kompozytor. Są dwie drogi; pierwsza nie wymaga ruszania configu driftwm.

## 1. Preferowana: `ext-background-effect-v1`

`iced_exwlshell` wystawia `BlurOption::FullRegion`, a CookieShell zgłasza przez `ext-background-effect-v1` całe powierzchnie pigułek i paneli. Kompozytor rozmywa całe te powierzchnie.

Wymagania:

- driftwm z obsługą `ext-background-effect-v1` (klient sam deklaruje blur).
- Powierzchnie warstwowe CookieShella: `cookieshell-bar`, `cookieshell-panel`, `cookieshell-menu` (scrim celowo bez blura).

Globalne `[decorations] blur` w driftwm **nie** obejmuje layer surfaces. Blur musi przyjść z regionu klienta albo z window rule.

Sprawdź, czy kompozytor wystawia protokół:

```sh
wayland-info | grep -i background_effect
```

Brak linii oznacza, że protokołu nie ma — użyj fallbacku z sekcji 2.

## 2. Fallback: window rule w driftwm

Dopisz do `~/.config/driftwm/config.toml`:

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

Reguła działa po `app_id`, czyli namespace powierzchni. Scrim (`cookieshell-scrim`) ma blur wyłączony świadomie — rozmywałby cały ekran.

Bez obu dróg shell nadal działa: tło jest płaskie, reszta (kolory, przezroczystość, animacje) bez zmian.

## Weryfikacja

1. Lista powierzchni i ich warstw:

   ```sh
   driftwm msg state
   ```

   W odpowiedzi JSON znajdź tablicę `layers` i upewnij się, że zawiera `cookieshell-bar`, `cookieshell-panel` i `cookieshell-menu` z warstwą `top`/`overlay`.

2. Reguła blur w configu driftwm:

   ```sh
   cookieshell doctor
   ```

   Linia `blur` pokazuje `ok` z nazwą pliku, gdy reguła `blur = true` istnieje. Brak reguły to `warn` z informacją, że blur idzie przez `ext-background-effect-v1` — to nie błąd, dopóki protokół jest dostępny.

3. Wizualnie: otwórz panel (`cookieshell msg toggle-island`) nad kolorowym tłem. Brak rozmycia przy działającej regule zwykle oznacza, że protokół i reguła dotyczą różnych `app_id` — porównaj namespace z `driftwm msg state` z wpisem w configu.
