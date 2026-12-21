<div align="center">

<h1><img src="docs/images/logo.png" alt="DMXCraft logo" width="56" align="absmiddle">&nbsp;DMXCraft</h1>

**DMX lighting control for Linux, Windows and macOS, written in Rust.**

Banks of scenes, a programmer, effects, SUPER SCENES on a timeline with music,
a sound player and a live 3D visualizer. Output goes through inexpensive USB-DMX cables.

[![CI](https://github.com/JustinSchweiger/DMXCraft/actions/workflows/ci.yml/badge.svg)](https://github.com/JustinSchweiger/DMXCraft/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/JustinSchweiger/DMXCraft?sort=semver)](https://github.com/JustinSchweiger/DMXCraft/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/JustinSchweiger/DMXCraft/total)](https://github.com/JustinSchweiger/DMXCraft/releases)
[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-555)
![Rust](https://img.shields.io/badge/rust-1.89%2B-orange?logo=rust)
[![As seen on Open Source Alternatives](https://www.opensourcealternatives.to/badge-osa.svg)](https://www.opensourcealternatives.to)

[Download](https://github.com/JustinSchweiger/DMXCraft/releases/latest) ·
[Features](#features) ·
[Install](#install) ·
[Docs](#documentation) ·
[Changelog](CHANGELOG.md) ·
[Build](#build-from-source)

<img src="docs/images/control.png" alt="DMXCraft control view with scene banks, stage plan and programmer" width="900">

</div>

> [!NOTE]
> The workflow is largely inspired by Daslight 5. DMXCraft is an independent project and not
> affiliated with Nicolaudie/Daslight. No code, fixture library or graphics from Daslight are used.

## Features

|  |  |
|---|---|
| 🎛️ **Scenes & banks** | Static scenes, step sequences, fades, zones and a programmer with live/edit mode; steps in random order, a jump to a random scene at the end, and import of chosen scenes or whole banks from another show |
| 🌈 **Effects** | Color, movement and curve effects across any fixture group, with presets and palettes |
| 🎬 **SUPER SCENES** | Timeline with light and media tracks, beat grid from audio analysis, audio triggers, pre-positioning of moving heads before a block (move in black), scene groups as reusable blocks, blocks that blend over the tracks below (a fading flash returns to the color below) or cover them, dimmer/volume curves per block with points, named markers on the ruler to find and jump to places in a song |
| 🎯 **Live tracking** | Moving heads follow points in the room – any number of targets, each with its own heads, dragged on a room plan or moved with MIDI faders; own light per target (dimmer once the heads have arrived, color on chosen rings/cells) and own zoom; release fades back to the scenes |
| 🔊 **Sound player** | Two decks with playlists, crossfade and a configurable grid of jingle pads |
| 🧊 **3D visualizer** | Build your venue with trusses and objects, see beams, fog and gobos live |
| 🧩 **Fixture library** | 2,400+ fixtures from the Open Fixture Library and QLC+, plus your own in the Profile Builder |
| 🔁 **Patch** | Replace a fixture with another model or mode and keep its programming (values are carried over by function); export the patch list as a PDF, as a designed sheet or a plain table |
| 🎹 **Control** | Keyboard, MIDI and a freely designed touch surface, also as a touch remote on a phone or tablet |
| 🎛️ **Stream Deck** | Runs Elgato Stream Decks directly over USB: keys with name, color and live state of your scenes, several pages and devices, dials of the Stream Deck + |
| ⏱️ **Sync** | OSC input (e.g. from DJ software) and feedback output to controllers, tempo from Ableton Link, SUPER SCENES that chase MIDI or Art-Net timecode |
| 📺 **OBS** | Play videos from SUPER SCENES in an OBS browser source in sync with sound and light, and switch OBS scenes or show and hide sources with blocks picked from the scenes and sources your OBS has |
| 💬 **Discord** | Optional Rich Presence: show in your Discord status what you are doing in DMXCraft |
| 🤖 **AI assistant** | Built-in MCP server: let an AI assistant patch fixtures and program scenes |
| 🔌 **Output** | As many universes as your patch needs, over USB-DMX (Open DMX / FTDI, Enttec DMX USB Pro and compatibles, Velleman VM116, uDMX), Art-Net or sACN, or simulation |
| 💾 **Safe** | Auto-save in the background, recovery of unsaved changes after a crash, crash log (`crash.log` in the settings folder) |
| 🌍 **Everywhere** | English and German UI, installers and auto-update for all three systems |

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/images/visualizer.png" alt="3D visualizer"><br><sub><b>3D visualizer</b>: beams, fog and moving heads in your venue</sub></td>
    <td width="50%"><img src="docs/images/super-scene.png" alt="SUPER SCENE timeline"><br><sub><b>SUPER SCENES</b>: scenes and music on one timeline</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/effects.png" alt="Effect editor"><br><sub><b>Effects</b>: a rainbow color effect across all PARs and washes</sub></td>
    <td><img src="docs/images/setup.png" alt="Patch"><br><sub><b>Setup</b>: patch, fixture library and stage plan</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/sound.png" alt="Sound player"><br><sub><b>Sound</b>: two decks, playlists and jingle pads</sub></td>
    <td><img src="docs/images/profile-builder.png" alt="Profile Builder"><br><sub><b>Profile Builder</b>: create or adapt fixture profiles</sub></td>
  </tr>
</table>

## Install

Grab the latest version from the **[releases page](https://github.com/JustinSchweiger/DMXCraft/releases/latest)**.
Builds exist for Linux (x86_64, ARM64), macOS (Apple Silicon and Intel) and Windows (x86_64).
DMXCraft checks for updates on startup and offers them in the title bar.

<details open>
<summary><b>Windows</b></summary>

Download and run `dmxcraft-x86_64-pc-windows-msvc.msi`, or use PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/JustinSchweiger/DMXCraft/releases/latest/download/dmxcraft-installer.ps1 | iex"
```
</details>

<details open>
<summary><b>macOS</b></summary>

Download `DMXCraft-macos-universal.dmg`, open it and drag DMXCraft into *Applications*.

The app is not notarized by Apple. On first launch go to *System Settings → Privacy & Security →
Open Anyway*, or run:

```sh
xattr -dr com.apple.quarantine /Applications/DMXCraft.app
```
</details>

<details open>
<summary><b>Linux</b></summary>

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/JustinSchweiger/DMXCraft/releases/latest/download/dmxcraft-installer.sh | sh
```

The same command works on macOS if you prefer a terminal install without an app bundle.
</details>

### DMX interfaces

Plug in the interface and assign it to a universe under *Edit → Settings … → Outputs*. Without
an assignment DMXCraft runs in simulation mode. A show has as many universes as its patch uses:
in *Setup*, step past the last universe to open a new one and patch a fixture there; the *Outputs*
page then lists it. Supported:

| Interface | How it is driven |
|---|---|
| Open DMX USB and clones (FTDI FT232R, e.g. Enttec Open DMX, DSD TECH SH-RS09B) | serial port, DMXCraft generates the DMX timing |
| Enttec DMX USB Pro and compatibles (DMXking ultraDMX Micro / Pro, clones) | serial port, one message per frame (Pro API label 6) |
| Velleman VM116 / K8062 | USB HID (no driver needed), 8-byte reports with zero compression |
| uDMX (Anyma and clones) | USB vendor requests |
| Art-Net | UDP to a node or a broadcast address (*Art-Net destination*) |
| sACN / E1.31 | UDP multicast, group of the universe |

Every USB interface serves one universe; the assignment follows the serial number. The Open DMX
cable and the DMX USB Pro use the same FTDI chip, so every serial device is listed twice
(*· Open DMX* and *· DMX USB Pro*) – pick the entry that matches your interface. Devices without a
serial number (VM116, most uDMX) are found again after replugging as long as only one of them is
connected. Art-Net and sACN can serve several universes: universe 1 is Art-Net port address 0
(net 0, sub-net 0, universe 0) and sACN universe 1.

**Windows:** the uDMX needs the WinUSB driver once: install it with [Zadig](https://zadig.akeo.ie/)
(select the uDMX, driver *WinUSB*). All other interfaces work with the system drivers.

**Linux:** your user needs access to the devices. Serial interfaces (`/dev/ttyUSB*`):

```sh
sudo usermod -aG dialout $USER   # then log out and back in
```

Velleman VM116, uDMX and Stream Deck – udev rules, then replug the device:

```sh
sudo tee /etc/udev/rules.d/60-dmxcraft.rules <<'RULES'
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="10cf", ATTRS{idProduct}=="8062", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTRS{idVendor}=="16c0", ATTRS{idProduct}=="05dc", ATTRS{product}=="uDMX", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0fd9", MODE="0660", TAG+="uaccess"
RULES
sudo udevadm control --reload-rules
```

## Documentation

| Guide | Topic |
|---|---|
| [MAPPING.md](docs/MAPPING.md) | Keyboard and MIDI mapping |
| [TOUCH.md](docs/TOUCH.md) | Designing touch surfaces |
| [STREAM-DECK.md](docs/STREAM-DECK.md) | Elgato Stream Deck |
| [VISUALIZER.md](docs/VISUALIZER.md) | 3D visualizer and venue builder |
| [SOUND.md](docs/SOUND.md) | Sound player and pads |
| [OBS.md](docs/OBS.md) | OBS integration |
| [SYNC.md](docs/SYNC.md) | OSC input, Ableton Link tempo and timecode |
| [DISCORD.md](docs/DISCORD.md) | Discord status (Rich Presence) |
| [MCP.md](docs/MCP.md) | Connecting an AI assistant over MCP |

## Build from source

Requires Rust 1.89 or newer.

```sh
cargo run --release -p dmxcraft                  # starts with a demo show
cargo run --release -p dmxcraft -- show.dmxcraft # opens a show file
cargo test --workspace
```

On Windows, `.\scripts\dev.ps1` does the same after a `git pull` and first stops any DMXCraft
process still running from the build folder (a running `.exe` cannot be overwritten).

<details>
<summary><b>Project layout</b></summary>

```
crates/
  core/    data model, engine, effects, timeline, audio analysis (no I/O)
  output/  output thread and backends (simulation, USB-DMX, Art-Net, sACN)
  ofl/     fixture library (Open Fixture Library, QLC+)
  mcp/     MCP server
  app/     user interface (egui), 3D visualizer, updater
docs/      guidelines and guides
```
</details>

<details>
<summary><b>Releasing</b></summary>

On Windows, run the release script with the new version:

```powershell
.\scripts\release.ps1 0.4.2
```

It checks that you are on a clean, up-to-date `main`, bumps the version in `Cargo.toml`, runs
the tests, then commits, tags `v0.4.2` and pushes both. Elsewhere, do the same by hand: bump
`[workspace.package] version`, commit, then `git tag vX.Y.Z && git push origin main vX.Y.Z`.

GitHub Actions builds all platforms, the installers and the macOS DMG, and puts install
instructions (`.github/release-install.md`) at the top of the release notes.
</details>

<details>
<summary><b>Updating the fixture library</b></summary>

```sh
git clone --depth 1 https://github.com/OpenLightingProject/open-fixture-library /tmp/ofl
cargo run --release -p dmxcraft-ofl --bin ofl-bundle -- /tmp/ofl crates/ofl/data/ofl-library.json.gz

git clone --depth 1 --filter=blob:none --sparse https://github.com/mcallegari/qlcplus /tmp/qlcplus
(cd /tmp/qlcplus && git sparse-checkout set resources/fixtures)
cargo run --release -p dmxcraft-ofl --bin qlc-bundle -- /tmp/qlcplus crates/ofl/data/qlc-library.json.gz
```
</details>

## License

DMXCraft is licensed under the **GNU General Public License v3** with an additional term under
section 7(b): distributed and modified versions must show “Based on DMXCraft by Justin Schweiger”
in their About dialog. See [LICENSE](LICENSE) for details. Earlier versions released under MIT
remain under MIT.

For use outside these terms (for example in closed-source software) a separate license is
available. Ask via GitHub.

Bundled fixture data comes with its own licenses: QLC+ under Apache-2.0
(`crates/ofl/data/QLC-LICENSE`, `QLC-NOTICE`) and the Open Fixture Library under MIT
(`crates/ofl/data/OFL-LICENSE`).

“Daslight” is a trademark of its owner and is mentioned here only for description.
