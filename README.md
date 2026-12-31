# Nubby Nibbles

![Nubby, the gang and the neon city](docs/title.jpg)

A neon maze-chase arcade game. Guide Nubby through the maze, eat every dot,
grab a power pill to turn the tables on the four chasers, and earn your karate
belts on the way from white to black.

- **Story Mode**: five worlds, 25 mazes that are all different, story scenes
  between the worlds and an ending. You can start from any world you've reached.
- **A trick in every world**: boost strips in Neon City, bamboo to vanish in in
  the Jade Garden, slippery ice in the Frost Temple, lightning gates on Thunder
  Peak and fire vents in the Ember Dojo.
- **Five bosses**, each with a move of its own to learn.
- **Random mode**: a brand-new maze every level (press **N** or the new-maze
  button to roll another one).
- **Gifts** that turn up in the maze: magnet, turbo, time freeze and double
  points.
- **Star traps**: eat both bonus belts in a level to earn a trap you can drop
  behind you.
- **Shields**: catch all four chasers on one power pill to earn a bubble that
  blocks one hit.
- **A rock soundtrack** with a song for every world, and volume controls for
  music and effects.
- **Two looks**: the new 3D one, or Classic, the flat neon look from before 2.0.
  Switch in Settings → Look, or press **L** or click the right stick during a
  game (pick your own in Settings → Look key).
- **24 achievements** and a top-10 leaderboard for each mode.
- **Pick your lives** in Settings: start with 3 (the default), 5 or 7, and earn
  a free life every 10,000 points.
- Plays on **keyboard**, **touch / mouse**, or an **Xbox or PlayStation
  controller**.

| | |
| --- | --- |
| ![Neon City](docs/neon-city.jpg) | ![Jade Garden](docs/jade-garden.jpg) |
| ![Frost Temple](docs/frost-temple.jpg) | ![Thunder Peak](docs/thunder-peak.jpg) |

![The last boss in the Ember Dojo](docs/ember-dojo.jpg)

## Download

Grab the file for your system from the
[latest release](https://github.com/techytj/nubby-nibbles/releases/latest).

| System | File | Install |
| --- | --- | --- |
| Debian / Ubuntu | `nubby-nibbles_<version>_amd64.deb` | `sudo apt install ./nubby-nibbles_*_amd64.deb` |
| Fedora | `nubby-nibbles-<version>-1.*.x86_64.rpm` | `sudo dnf install ./nubby-nibbles-*.rpm` |
| Arch | `nubby-nibbles-<version>-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./nubby-nibbles-*.pkg.tar.zst` |
| Any Linux (AppImage) | `NubbyNibbles-<version>-x86_64.AppImage` | `chmod +x NubbyNibbles-*.AppImage`, then run it; nothing to install |
| Windows 10 / 11 (installer) | `NubbyNibbles-<version>-windows-x64-setup.exe` | Run it; no administrator rights needed. Adds a Start menu shortcut and can be removed from Settings → Apps |
| Windows 10 / 11 (portable) | `NubbyNibbles-<version>-windows-x64.zip` | Unzip it anywhere and run `NubbyNibbles.exe` |
| Android TV (NVIDIA Shield) | `NubbyNibbles-<version>-android-tv.apk` | Sideload it (Downloader app or `adb install`); plays with the Shield controller or remote |
| Mac (macOS 11 or newer, Apple Silicon or Intel) | `NubbyNibbles-<version>-macOS.dmg` | Open it and drag **Nubby Nibbles** onto Applications |

On Linux the game appears in your app menu as **Nubby Nibbles**, or run
`nubby-nibbles` from a terminal.

The Windows builds aren't code-signed, so SmartScreen may warn you the first
time. Choose **More info → Run anyway**.

The Mac app isn't notarized by Apple, so the first time you open it macOS says it
can't verify the app and offers only **Done** or **Move to Trash**. Click **Done**,
then go to **System Settings → Privacy & Security**, scroll down to the line saying
Nubby Nibbles was blocked, click **Open Anyway** and confirm with your password or
Touch ID. You only need to do this once; after that it opens normally. (Drag it
into Applications first rather than running it from the disk image.)

Keep the whole `NubbyNibbles` folder together. Its `mesa` folder holds a
software graphics renderer the game switches to by itself on PCs whose
graphics driver can't run it, such as virtual machines or PCs without a
proper graphics driver installed.

## Updates

**Settings → Updates** checks GitHub for a newer version, only when you open it.
It downloads the file for how you installed the game, checks it against the
release's `SHA256SUMS` list, installs it and restarts the game. Copies that can't
replace themselves (built from source, or a Mac app run from the disk image) get
a link to the download page instead. Nothing is sent except the request itself.

## Frame rate

The game picks how much detail your graphics can handle. On Android TV it also
watches its own frame rate: if the TV box can't hold 60 frames per second it
drops to lighter graphics, and if that isn't enough it plays in the Classic look
and hides the Look setting. Streaming sticks and boxes with graphics chips known
to be too slow (a Chromecast or Fire TV stick, say) go straight to Classic, and so
does a PC with no graphics driver. It decides this once, in the first minutes of play,
and remembers it for good.

Settings → FPS shows a frame-rate counter (also Ctrl+Shift+F).
`nubby-nibbles --bench [seconds]` plays the title, Story and Random with vsync
off and prints frame times. On Android TV the rate goes to the log every 5
seconds (`adb logcat -s GameFps`). `packaging/android/build-apk.sh` builds the
APK; its signing key stays outside the repo in `../nubby-android-signing`.

## Controls

| Action | Keyboard | Controller (Xbox / PlayStation) |
| --- | --- | --- |
| Move | Arrow keys or WASD | D-pad or left stick |
| Select | Enter or Space | A / Cross |
| Back | Esc | B / Circle |
| Pause | P or Esc | Menu / Options |
| Drop a star trap | Space | A, X or Y / Cross, Square or Triangle |
| Switch on a shield | E or Shift | LB or RB / L1 or R1 |
| New maze (Random mode) | N | View / Share |
| Sound on or off | M | — (use Settings) |
| Switch new / Classic look | L (change it in Settings) | Click the right stick: RS / R3 (change it in Settings) |

On a touch screen, swipe to steer and tap the on-screen buttons.

Controllers are picked up as soon as they're plugged in. On Linux the game reads
the kernel's standard gamepad events, so wired and Bluetooth pads work with no
extra setup on desktops that give the signed-in user access to controllers
(Fedora, Ubuntu, Debian, Arch and most others do this by default).

## Build from source

You need [Rust](https://rustup.rs) (stable) and, on Linux, the ALSA sound
library headers:

```sh
# Debian / Ubuntu
sudo apt install build-essential libasound2-dev
# Fedora
sudo dnf install alsa-lib-devel
# Arch
sudo pacman -S alsa-lib

cargo run --release
```

### Building the release packages

`packaging/build-all.sh` builds all five packages in clean containers with
podman (or docker) and puts them in `dist/`:

```sh
packaging/build-all.sh            # deb, rpm, arch, appimage and windows
packaging/build-all.sh windows    # just one
```

Pushing a tag such as `v1.0.0` runs the same builds on GitHub Actions and
attaches the packages to a release.

### Music and sound

The songs and effects in `assets/audio` are made by a small studio in
`tools/band`. `tools/render-audio.sh` plays them all again (it needs `ffmpeg`
and the FluidR3 GM sound bank, `fluid-soundfont-gm` on most systems). You don't
need it to build the game.

## Where your scores live

High scores, leaderboards and settings are saved in
`~/.local/share/neon-chomp/` on Linux, `~/Library/Application Support/neon-chomp/`
on a Mac and `%APPDATA%\neon-chomp\` on Windows.

## Licence

MIT. See [LICENSE](LICENSE).

- Instruments: [FluidR3 GM](assets/audio/CREDITS.md) by Frank Wen (MIT)
- Lettering: Exo 2 ([Open Font License](assets/fonts/OFL.txt))
- `vendor/` holds slightly changed copies of
  [miniquad](https://github.com/not-fl3/miniquad) and
  [quad-snd](https://github.com/not-fl3/quad-snd) (MIT / Apache-2.0)
