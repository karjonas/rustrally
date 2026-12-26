# Developing

## Where things are

Rust Rally comes from DreeRally: the game was translated from the original program to C, rewritten, and then moved to
Rust. The C versions are not part of this repository. In `src/`:

- `game/` knows the drivers, the prices, the points, the settings and the saved games. Nothing there draws
  or waits.
- `menus/` is all between the races, with one file for each screen besides those that they share, such as
  `screen.rs`, `text.rs`, `colours.rs` and `lists.rs`. `pictures.rs` loads all their pictures from one table.
  `Menus::run` is the whole game.
- `race/` (the rules) and `drawing/` (the picture) work on a `Race`. `race_loop/` puts them together, with the
  keys, the fades, the messages and the help. `animations.rs` plays the films.
- `sound/` plays the songs and the sounds, and `archive.rs`, `lzw.rs`, `haf.rs` and `snapshot.rs` know the
  formats of the files. `install/` extracts the files from the installer, with deflate as NSIS 2 packed it.
  `texts.rs` reads the translations and the mods. `random.rs` has the random numbers.
- `drawing/modern.rs` is what a race can show besides the picture of the original: a wider one, drawn by the same code
  into a second `Frame`. The original is always drawn too, and only that one matters for the race.
  Where the scenery covers the car of the player, it keeps that picture without the scenery too, and how much of it is
  seen at each point; `desktop/palette.wgsl` mixes the two colours, which 256 colours alone cannot. For now each
  point shows one or the other.
- In a wide window, `desktop/palette.wgsl` continues the background of the menus beside them, as far as the window is
  wide, from the points at the edges of the picture of the original that `menus/wide.rs` gives it. The window shows
  these sides only while the menus show enough of the background.
- `computer.rs` is the computer of 1996: a window with 256 colours, a keyboard, and a clock with 70 steps per
  second. What it needs from a real one is the trait `System` in `system.rs`. The tests and the replays have
  systems of their own.
- `main.rs` and `desktop/` are the program: `System` with `winit` (the window and the keys), `wgpu` (the
  graphics card), `cpal` (the loudspeakers) and `gilrs` (the gamepad). `desktop/setup.rs` is the launcher, which also asks
  for the installer when the files of the game are missing, with `fontdue` and `rfd`; `desktop/settings.rs` keeps its
  settings. The window has the first thread, and the
  game waits for its steps in another one. `desktop/picture.rs` gives the graphics card the numbers of the colours of
  the points, as the original has them, and the 256 colours; `desktop/palette.wgsl` finds the colour of each point and
  scales the picture. The launcher gives the colours themselves to `desktop/picture.wgsl`.

What to keep in mind:

- **The steps of the menus count.** How often a menu waits, reads the keys and takes a random number is as
  in the original, also where it looks useless.
- **The clock runs while a race is drawn.** Every call of `race.clock()` may add steps and keys, so how
  often it is called matters for the cars.
- **Classic mode stays.** The original look and behaviour can always be played. New graphics are an
  extra that can be switched off, and they never change how the cars drive.
- The sums are done in `f64` and stored in `f32` at the same places as in the C code. Sine and cosine
  come from the crate `libm`, because those of the C libraries differ between processors.

Keep the original files, saves and logs out of Git: `.gitignore` covers them.

## Checks

- `cargo test` does not need the files of the game. It checks the cars, the pictures and the sound against results
  of the C code and plays in the menus with made-up pictures. If a menu changes on purpose, put the new
  checksums in `tests/menus.golden`.
- `cargo run --release --example replay -- check` plays 160 scripted sessions with the files of the game (in
  `Debug/`, or `--data FOLDER`) in about a minute. The checksums in `examples/replay.golden` are those of a version
  whose 14 million records were the same as those of the C game. Since then only the first news in the
  menus have changed. They only fit the files of the Windows version 1.0.
- To find out what differs, `replay record FOLDER` with the old version and `replay compare FOLDER` with the new one
  name the first record where the picture, the cars, the colours or a sound are not the same. `replay picture
  SESSION RECORD` saves the picture of a record. If the game changes on purpose, `replay checksums` prints new ones
  for the golden file.

## Releases

The CI builds an AppImage for Linux and an `.exe` for Windows with every push, which can be downloaded from the run
for two weeks. A tag such as `v1.0.0` also makes a draft release on GitHub with both, which is published by hand.

## Looking into the files of the game

`cargo run --release --example files --` and one of these commands looks into the files of the original game and the
saved games:

| Command | Effect |
| --- | --- |
| `install DeathRallyWin_10.exe FOLDER` | Extracts the files that the game needs from the installer |
| `list MENU.BPA` | Shows what is in an archive |
| `unpack MENU.BPA FOLDER` | Extracts all files from it |
| `picture FACE01.BPK MENU.PAL 64 face.bmp` | Makes a BMP file of an unpacked picture that is 64 points wide |
| `music TR1-MUS.CMF song.s3m` | Makes a module for other players, such as VLC |
| `logo logo.bmp` | Makes a BMP file of the logo of Rust Rally, which needs no files of the game (`assets/logo.png` is made with it) |
| `show DR.SG0` | Shows the player of a saved game, or with `all` behind it everybody |
| `set DR.SG0 money=5000` | Changes a saved game and keeps the old one as `DR.SG0.bak` |

What it writes of the original game does not belong into Git. The format of the saved games is in
[SAVEGAME.md](SAVEGAME.md).

## Mods

A mod is a folder in `mods`, which also has to be beside the files of the original game. `mods/sample` is an example:

- `config.txt` has the values to change, such as `RACE_EASY_LAPS=1`.
- `files/` has files that replace those of the original game, with the same names in capitals, such as `MENU.PAL`.

Start the game with `-mod=` and the name of the folder.

## Logs and tests by hand

Each run writes `logs/session-*.log` in the folder of the data: the graphics card, the sound, the screens, the races
and errors.

Environment variables to reach a situation without playing up to it:

| Variable | Effect |
| --- | --- |
| `RUSTRALLY_FORCE_TRACK=TR4` | Every race on that track (`TR4R` for the reversed one) |
| `RUSTRALLY_FORCE_EVENTS=1` | One popup per race, cycling hitman, drugs and sabotage |
| `RUSTRALLY_FORCE_MUSHROOM=1` | Every small power-up is a mushroom |
| `RUSTRALLY_FORCE_OPPONENT_LIFE=40` | Rivals start the race with that much life (%), which is stored in their record |
| `RUSTRALLY_SCREENSHOT_EVERY=1000` | Saves the picture as `DR-nnnn.BMP` every 1000 ms (F11 saves one at any time) |
| `RUSTRALLY_FORCE_ENDING=1` | Plays the ending once after loading or creating a game; writes the Hall of Fame to `dr.cfg` |
| `WGPU_BACKEND=gl` | Draws with OpenGL; also `vulkan`, `dx12` and `metal` |

## The original executable as reference

Classic mode follows `dr.exe` 1.0 for Windows, so when in doubt, the code can be checked against its disassembly:

```powershell
dumpbin /nologo /disasm /range:0x424240,0x424400 dr.exe
```

`fld`/`fstp dword` on a global means a float, `fild` or `mov` an int. `.data` starts at 0x445000
(raw offset 0x45000). The texts in `src/menus/shop_texts.rs` are from the tables there. The names of the keys in `src/menus/key_names.rs` are those that the functions at
0x41CA40 and 0x407330 build.

## Pitfalls in the decompiled code

Almost every bug fixed so far was in the translation to C, not in the original game. The patterns
that came back again and again:

- **Tables split into one-byte globals.** `unk_XXXX` is a single byte; the original used it as the
  start of a table or buffer, so copies and loops (`while (p < &otherGlobal)`, `&unk_X[50 * i]`)
  write over whatever the port placed next. Rebuild the buffer with its size in the original and turn
  the loose globals into `#define` aliases into it.
- **Stack locals assumed contiguous.** Texts completed by searching the terminator from the previous
  local (`v2 = &v21; do ... while (c); *(_WORD *)v = 46`) or built over `v173..v177`. Rewrite them
  with `sprintf`/`strcat` on a buffer of the original size.
- **Floats declared `int`.** Impulse, slip, grip and interpolation fields truncated to zero, or read
  elsewhere with `*(float *)&`. `LODWORD(floatField)` copies the bits.
- **Missing prototypes.** `ceil`, `sqrt` and functions taking floats: MSVC assumes `int`, reads the
  result from `eax` and shifts the following arguments.
- **Lost FPU flags.** `char c0, c2` set to 0 "for now" are comparisons or a `fabs`.
- **Byte offsets used as indexes** (`drivers[27 * id]` for `id * 0x6C`), loops over participants
  from `N` to `1`, leftover `/4` or `216 *` strides.
- **Signedness.** `BYTE` was a signed `char` in `defs.h` (which is gone now); `_DWORD`
  shifts are unsigned where the original uses `sar`; `eventDetected` returns a signed `char`.
- **Commented-out calls and frees.** Check in the original whether it calls or frees there. Restoring
  a `free` often uncovers an old overrun that the CRT only detects when freeing.
- **`p = malloc(n)` followed by `p = something`**: the first block leaks.
- **Hand-copied tables** (animation frame sizes, font spacing) with one wrong value, and upstream
  workarounds that compensated another bug (`*0.62`, `>>5`, `- 24`): once the cause is fixed the
  workaround becomes the bug.
- **Release finds more.** With optimisation and `/GS`, buffers smaller than in the original and loops
  over 20 drivers where the original does 19 crash; test there before calling something fixed.

- **`rand()` goes up to 32767 on Windows** and to 2147483647 with glibc. Code that scales it instead
  of using `%` needs `Random::next_15_bits`. The races always use it.
- **`float + float` is rounded to float by gcc before it is cut to an `int`**, where `dr.exe` keeps it
  in an FPU register: 940.999999 becomes 941, the next point of the map. Write `(double)a + b`.

## Known issues

- There is no multiplayer. The decompiled multiplayer of the original is in `multiplayer/multiplayer.c` of DreeRally,
  commented out.

These match the original and were left as they are: an AI car facing a wall keeps accelerating
until another car pushes it; only four buttons of the gamepad are
read; the sponsor win streak is not stored in the savegame.
