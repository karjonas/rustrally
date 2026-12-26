# Changelog

### 1.0.0 (2026-12-29)

The first version of Rust Rally: an open source re-implementation of Death Rally, from DreeRally.

- Plays like the original, number by number. Recordings of 160 sessions are the same as those of the C version.
- Runs with Vulkan, Direct3D 12, Metal or OpenGL, with sound and gamepads, in a window of any size.
- Supports widescreen resolutions (`-wide` and F9): races show more of the track at the sides, and the background of
  the menus fills the window, widened from the picture of the original. The scenery above the car of the
  player gets a hole around it, which the launcher and `-solid` can turn off.
- A launcher before the game shows where its files are and has the settings, with Play now.
- Extracts the files of the game from the installer of the free release into the folder of the player. Without the
  files, a screen asks for the installer, which can be chosen or dropped on the window, and offers one that it finds
  in Downloads; `-install` needs no screen. The translations are built into the program.
- An AppImage for Linux and an `.exe` for Windows, which need nothing else.
- `examples/files.rs` looks into the files of the game and changes saved games.

The history of DreeRally, from which Rust Rally comes, is in [its repository](https://github.com/enriquesomolinos/DreeRally).
