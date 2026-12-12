# Labirynth Engine

Turowa gra przygodowa w Rust, uruchamiana jako CLI albo okienkowy frontend
Macroquad. Oba interfejsy korzystają z tego samego `MainEngine`; logika gry
pozostaje poza warstwą UI.

## Wymagania

- Rust toolchain obsługujący edition 2024 i Cargo
- Dane gry w katalogu `data/` (domyślnie odczytywane względem bieżącego katalogu)
- Dla wersji okienkowej: środowisko graficzne obsługiwane przez Macroquad

## Uruchamianie

Uruchamiaj komendy z katalogu głównego repozytorium:

```sh
# Interfejs CLI
cargo run -p ui

# Okno Macroquad
cargo run -p ui --bin windowed
```

Oba programy wczytują ustawienia, drużynę, postacie, przeciwników i bronie
z plików YAML w `data/`.

## Sterowanie

### CLI

- `enter 1` — wejście na pierwsze piętro labiryntu
- `w` / `s` / `a` / `d` — ruch po labiryncie
- `click <x> <y>` — ruch na pole albo atak wręcz
- `right <x> <y>` lub `ranged <x> <y>` — atak dystansowy
- `q` — wyjście
- `help` — pomoc z komendami; `mode live|town|lab|fight|trap` przełącza
  widoki demonstracyjne CLI

Walka jest turowa. Po udanej akcji gracza CLI przekazuje `EnemyMove` dla tur
przeciwników. Znak `>` wskazuje aktywną jednostkę.

### Macroquad

- `Enter` — wejście do labiryntu z miasta
- `W` / `A` / `S` / `D` lub strzałki — ruch po labiryncie
- lewy przycisk myszy na planszy walki — ruch lub atak wręcz
- prawy przycisk myszy na planszy walki — atak dystansowy
- `Esc` — zamknięcie okna

Aktywna jednostka jest oznaczona `>`; lista walki pokazuje HP oraz broń
wręcz i dystansową. Martwe jednostki nie są rysowane na planszy ani na liście.

## Co obejmuje MVP

- Mediator `MainEngine`, który kieruje komendy do właściwego podsystemu
  i wystawia wspólne, tylko do odczytu widoki scen.
- Losowo generowany labirynt, odkrywanie odwiedzonych pól, ruch drużyny
  i zdarzenie spotkania przeciwników.
- Walka na planszy 12 × 8: kolejka inicjatywy, ruch, ataki wręcz i dystansowe,
  podstawowe ruchy przeciwników oraz koniec walki po pokonaniu jednej ze stron.
- Zasięg broni dystansowej, kontrola współrzędnych planszy i blokada ataków
  na sojuszników.
- CLI oraz podstawowy frontend graficzny Macroquad korzystające z tego samego
  mediatora i kontraktów widoków.
- Wczytywanie postaci, przeciwników, broni, drużyny startowej i ustawień
  z YAML; loader sprawdza m.in. wymagane referencje oraz zakresy danych.

Pełna obsługa pancerza/obrony, zaklęć, ekonomii miasta i rozgrywki z pułapkami
nie należy do obecnego MVP. Widoki miasta i pułapek są na razie uproszczone.

## Architektura

- `shared` definiuje komendy, wyniki, modele danych oraz kontrakty `SceneView`
  i `FightSceneView`.
- `main_engine` jest mediatorem UI: wybiera aktualną scenę, deleguje komendy
  do silników i wystawia ich dane przez wspólny widok.
- `labirynth_engine` obsługuje mapę i poruszanie się po labiryncie;
  `fight_engine` obsługuje walkę.
- `ui` zawiera dwa binarne frontendy: domyślne CLI (`src/main.rs`) i okno
  Macroquad (`src/bin/windowed.rs`). UI zależy od `main_engine` i `shared`,
  nie od poszczególnych podsilników.
- Dane startowe znajdują się w `data/`: `general_game_settings.yaml`,
  `default_team.yaml`, `characters.yaml`, `creatures.yaml` i `weapons.yaml`.

## Testy i kompilacja

```sh
cargo test --workspace
cargo check --workspace --all-targets
```

# LICENSE
The source code of this project is licensed under the GNU General Public License v3.0 (GPL-3.0). All future visual, audio, and narrative assets, as well as proprietary game data, will be subject to separate licensing terms (All Rights Reserved).
