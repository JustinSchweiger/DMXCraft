# Changelog

What changed in DMXCraft, newest first. Everything a user can notice gets a line
under "Unreleased"; `scripts/release.ps1` turns that section into the new version.
The release page and the update dialog in the app show these notes.

## Unreleased

## v1.10.0 - 2026-12-23

### Added
- Touch and web remote: new color wheels are round, with the hue around and white in the middle. The switch Round in the settings of the element turns it into the color field from before; existing pages keep their color field.
- Control: a new button next to live tracking switches the stage preview to the room. It shows the room from above with all fixtures at their place in the 3D view, with live colors and selection as usual. The button appears once a fixture is placed in 3D; the layout from Setup stays as it is.
- Effects: drag the value of a slider up or down to change it, or click it to type it in. For color and value mappings the angle of the zone on the stage is a setting too.
- SUPER SCENE: with several blocks selected, the sidebar edits their settings together, such as blend or cover, fades, length and pre-position. Only what you change goes to all of them; settings that differ are marked as mixed.
- Programmer: the Color and Gobo categories show a button for every color and gobo on the wheel of a moving head, next to the fader. Sections such as wheel rotation, gobo shake or rainbow get their own small fader that stays within its section. The buttons come from the value ranges of the fixture file.
- Alt + click on such a button or small fader adds it to the touch surface, and both can be mapped to MIDI and keys. They then control exactly these fixtures, even if they are not selected.
- Touch and web remote: the live tracking map has a bar on the right that sets the height of the target you touched last.

### Changed
- 3D visualizer: fixtures can be clicked anywhere on their housing, so also at the ends of a long LED bar.
- 3D visualizer: once fixtures are placed in 3D, the fixture list marks those that are not. A click on their number above the list selects them.
- 3D visualizer: fixtures look more like the real ones and have the size from their fixture file. LED bars are as long as in reality and show their LEDs, pixel panels show their fields as a grid, and strobes, flat PARs, theater spots, scanners, tilting battens and bars with several moving heads have shapes of their own. Position and rotation in existing shows do not change.
- 3D visualizer: moving heads with several LED rings show the color of each ring.
- Typing in the value of a fader or slider looks the same everywhere, with the number centered in its field.
- Mapping effects: the zone on the stage also has handles on its sides, and dragging a side or corner leaves the opposite one where it is. Hold Ctrl to scale both sides at once as before.
- SUPER SCENE: the sound of a video always comes on a new track right below the video. If DMXCraft cannot play the sound of a video, a message says so.
- MOVE FX: a line no longer sits in a frame. Its points can be dragged over the whole pan and tilt range, and dragging the line moves it. With the Points shape the frame no longer limits the points either. Existing effects move as before.
- Live tracking: targets can be raised up to the ceiling of the room instead of only 3 m, and the height slider shows the height in meters. A MIDI fader or touch fader on the height now covers this whole range.

### Fixed
- 3D visualizer: the haze follows the fog channel of a fog machine. Before, it followed another channel of the machine or did not react at all.
- Live tracking: thin objects of the room no longer draw stray bands across the map.
- The stage plan, the programmer and the other areas keep their size when the window was minimized.
- SUPER SCENE: music in a slowed-down or sped-up scene plays cleanly and stays in sync. Before, it kept jumping and came from the wrong place in the song as soon as the speed was not 100 %.
- SUPER SCENE: the sound of some videos, for example from WhatsApp, was missing because DMXCraft could not read the file. It is read now, also in shows that already contain such a video.
- SUPER SCENE: a video dropped onto a track with music no longer lies on top of the music, it gets a track of its own.
- SUPER SCENE: changing the start or length of a video block in the sidebar now also changes its linked sound block.
- 3D visualizer: fixtures placed automatically from the stage plan are no longer mirrored front to back. Moving a fixture up in the plan moves it away from you in the 3D view. Shows that already have fixtures placed in 3D stay exactly as they are.
- Touch: dragging past the edge of a color field or XY pad now reaches the edge instead of stopping short of it, and the marker no longer jumps from the right edge to the left.

## v1.9.0 - 2026-12-21

### Added
- Discord: DMXCraft can show in your Discord status what you are doing (open tab, number of running scenes, elapsed time). It is off by default; switch it on under Edit, Settings, Discord. The name of the show is only shown if you allow it with a second switch.
- Stream Deck: DMXCraft runs Elgato Stream Decks directly over USB, without Elgato's program. The keys show name, color and state of their scenes and everything else a touch button can trigger. Supported are the Stream Deck, XL, Mini, Neo, +, + XL and the Pedal; several devices at once show their own pages. State and brightness are under Edit, Settings, Stream Deck.
- Touch: Stream Deck pages with a fixed key grid (2 x 3, 2 x 4, 3 x 5, 4 x 8 or your own). Click an empty key to add a button, drag keys to swap them, or fill the page with the scenes of a bank. Keys can change to another page, and the dials of the Stream Deck + control master, volume and other faders.
- Touch remote: Stream Deck pages are not offered on phones and tablets unless you switch on In web remote in the settings of the page.

### Changed
- Title bar: one status dot replaces the load bar and the OBS label. Hover over it to see output, load and every connected feature (OBS, Stream Deck, MIDI, touch remote, OSC and so on); click it to keep the list open and get to the settings of a feature. It turns amber when something that is switched on does not work and red when the output fails.
- What's new: additions, changes and fixes have their own colored mark, and the part of the program an entry is about stands out. The window is larger and shows one version at a time, the newest first; the others are in a list on the left.

### Fixed
- MIDI, touch remote and OSC keep working while the DMXCraft window is minimized.
- Touch and sound pads: the color swatches in the properties no longer touch the Icon row below them.
- The window no longer opens tiny after DMXCraft was closed while minimized.

## v1.8.0 - 2026-12-09

### Added
- Fixtures with several heads or segments (multi-head bars, pixel bars) can be controlled head by head. In the stage plan the heads sit as cells in the fixture's frame: click a cell for one head, the frame for the whole fixture. The programmer always shows all channels of the fixture; with a single head selected, the channels of the other heads are grayed out. Groups, effects, scenes and the 3D visualizer work on single heads.
- Heads are recognized from numbered channel names (Pan 1, Red 1 and so on). The new Heads tab in the Profile builder sets them by hand: a grid of columns and rows, heads dragged into its cells, and the channels of each head.

- OSC output: DMXCraft can send its state back to controllers such as TouchOSC or Companion (running scenes, blackout, master, shown bank, tempo), so their buttons and faders follow it. Switch it on under Edit, Settings, Sync and enter where to send.
- OSC input: /dmxcraft/refresh sends the full state to the OSC output again.
- Touch: buttons can look different when they are on. The Off and On tabs in the properties set label, text size, colors, icon and image for each state; parts left alone in On stay as in Off. The touch remote shows it too.
- Touch: the new button style Image only draws just the color, image and text, without frame or marks, and images can be fitted whole instead of filling the element.
- Sound pads: Edit pad in the right-click menu opens a dialog with a preview, where label (with icons), text size, colors and a background image are set, separately for ready and while playing. Dropping an image file onto a pad makes it its background.
- Stage plan: subgroups in a sidebar on the right. Select fixtures and click + to save them as a subgroup of the last clicked group, double-click to rename, click to select its fixtures again. The sidebar shows in EDIT and BLIND, can be collapsed, and a setting under Display shows it in LIVE too.

### Changed
- Sound pads show their name centered and larger, with status and length in a line at the bottom.

### Fixed
- Stage plan: the outline of a selected fixture stays on top when fixtures overlap.
- Stage plan: a selection box only picks rotated fixtures it really touches (a bar turned by 90 degrees was picked up along its unturned outline).
- AI assistant: adding an effect with invalid parameters no longer leaves a half-configured effect in the scene.

## v1.7.0 - 2026-11-30

### Added
- Scenes: play the steps in random order, or jump to one random scene at the end (shuffle button next to "Jump to").
- SUPER SCENES: named markers on the timeline ruler. M drops one at the play position, comma and period jump to the previous and next marker.
- SUPER SCENES: one "Add block" menu for audio, video and OBS blocks. With OBS connected it lists the scenes and sources OBS has.
- Replace a fixture with another model or mode and keep its programming (right-click a fixture in Setup).
- Import chosen scenes or whole banks from another show file (File menu).
- Export the patch list as a PDF, as a designed sheet or a plain table (File menu).
- Time fields: click a number to type it, Tab moves to the next number.
- The update notice shows what is new before installing, and Help has a "What's new" entry.

### Changed
- A show has as many universes as its patch uses instead of a fixed eight. Step past the last universe in the patch to open a new one.
- Settings, Outputs lists only the universes that are in use or have a device.
- Selecting a fixture on the stage plan shows its universe in the patch.

### Fixed
- A key mapped to the loop mode of a scene no longer changes a locked scene.
- Timeline: paste, add and grid entries of the track menu are disabled in LIVE mode and while locked.

## v1.6.0 - 2026-11-30

### Added
- OSC input, for example from DJ software.
- Tempo from Ableton Link.
- SUPER SCENES can chase MIDI timecode and Art-Net timecode.

## v1.5.1 - 2026-11-21

### Fixed
- macOS: crash when several USB HID interfaces were accessed at the same time.

## v1.5.0 - 2026-11-21

### Added
- Outputs: Enttec DMX USB Pro and compatibles, uDMX, Art-Net and sACN.
- Outputs: Velleman VM116 / K8062.

Earlier versions: see the [release pages](https://github.com/JustinSchweiger/DMXCraft/releases).
