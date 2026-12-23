# DMXCraft – notes for AI assistants

DMX lighting control in Rust (egui). Goal: the Daslight 5 workflow on Linux,
Windows and macOS, output via USB DMX cables (Open DMX / FTDI).

## Orientation (save tokens)

* Use the code graph first: `graphify query "<question>"`,
  `graphify explain "<symbol>"`, overview in `graphify-out/GRAPH_REPORT.md`.
* Run `graphify update .` after code changes (costs no tokens).
* Only open files when they need to be changed.

## Structure

```
crates/core    data model (show, patch, scenes, zones, groups) + engine – no I/O, with tests;
               replace.rs = replace a fixture and translate its programming, import.rs =
               import scenes from another show, engine/random.rs = random jump / step order,
               heads.rs = fixtures with several heads (layout, recognition, head fixtures)
crates/output  DmxOutput trait, output thread, backends: devices.rs = one interface per
               universe (own thread, driver from the key); open_dmx.rs, enttec_pro.rs,
               vm116.rs, udmx.rs = USB; network.rs = Art-Net / sACN; streamdeck.rs = Elgato
               Stream Deck driver; hid.rs = the only access to hidapi
crates/ofl     Open Fixture Library / QLC+ converters + embedded library (data/)
crates/mcp     MCP server (AI assistant): tools.rs, protocol.rs, server.rs, bridge.rs – docs/MCP.md
crates/app     user interface
  src/ui/        design system: theme.rs (tokens), widgets/ (Fader, SceneCard, …)
  src/views/     views, one type with `impl View` each (control/, setup/, windows.rs)
  src/titlebar.rs  custom title bar + main menu, titlebar/status.rs = status spot (output, load, links); src/settings.rs program settings
  src/state.rs   shared UI state (AppState)
  src/i18n/      translation: English source, German in de.rs
  src/viz/       3D visualizer (wgpu): render.rs, shader.wgsl, rig.rs, housing.rs (kind and size of a fixture), panels.rs, gltf_import.rs – docs/VISUALIZER.md
  src/sound.rs   playback of the SOUND tab (players, pads), view in views/sound.rs – docs/SOUND.md
  src/stream_deck.rs  Stream Deck pages on the devices; look.rs = key drawing, render.rs = off-screen
                 images; editor in views/touch/deck.rs – docs/STREAM-DECK.md
  src/obs.rs     OBS integration (obs-websocket 5): video blocks, OBS actions – docs/OBS.md
  src/discord.rs  Discord Rich Presence over the local Discord client – docs/DISCORD.md
  src/video_out.rs  video output page for an OBS browser source (follows the timeline clock)
  src/sync/      OSC input (osc.rs), Ableton Link tempo (link.rs), timecode listeners and
                 chase thread (mod.rs); decoding and chase logic in core/src/timecode.rs – docs/SYNC.md
  src/patch_export.rs  patch list as PDF (File menu): data preparation; patch_export/layout.rs = the two sheets, pdf.rs = PDF canvas
  src/scene_import.rs  "Import scenes" dialog (File menu); views/setup/replace_dialog.rs = "Replace fixture"
  src/views/control/timeline/  SUPER SCENE timeline parts: markers.rs (ruler markers), add_menu.rs ("Add block")
  src/updater.rs  update check and install; src/changelog.rs reads CHANGELOG.md (update dialog, Help → What's new)
  src/app.rs     frame: header, mode, layout, runtime
  src/ui/system_fonts.rs  system font fallback (color emoji first)
docs/UI-GUIDELINES.md  binding UI rules – read before UI work
```

## Rules

* The repository language is English (code, comments, docs, commit messages).
* UI changes follow `docs/UI-GUIDELINES.md` (tokens, components, no special
  glyphs, fill the space).
* **UI texts** always go through `t("…")` or `tr!("… {name}", name = x)`
  (English source); add the German translation to `crates/app/src/i18n/de.rs`
  – the test `all_texts_translated` checks this.
* **Colors** only via `theme::bg()`, `theme::text()` … (theme-dependent);
  fixed signal colors `theme::DANGER/OK/WARN`.
* Do not copy graphics, icons or fixture libraries from Daslight.
* Keep the show format backwards compatible (`#[serde(default)]` for new
  fields).
* **Changelog:** every change a user can notice gets a line under
  `## Unreleased` in `CHANGELOG.md` (`### Added` / `### Changed` / `### Fixed`,
  plain sentences, no Markdown inside the items). The release script dates
  that section; the release page and the update dialog in the app
  (`crates/app/src/changelog.rs`) show it.
* Before every commit: `cargo fmt --all`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`; push every state to `main`.
* Releases: `scripts/release.ps1 X.Y.Z` (bumps `Cargo.toml`, turns "Unreleased"
  in `CHANGELOG.md` into the version, tests, tags, pushes), or do the same by
  hand: bump the version in `Cargo.toml`, rename the changelog section to
  `## vX.Y.Z - YYYY-MM-DD` and push a `vX.Y.Z` tag
  (release.yml; macos-app.yml adds the macOS DMG and the install notes
  from .github/release-install.md to the release page).
