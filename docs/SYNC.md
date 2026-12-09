# OSC, tempo and timecode

DMXCraft can be driven from other software, such as DJ software (Rekordbox,
Traktor, Serato via bridge tools like TimecodeLink or ShowKontrol), a DAW, a
video player, Bitfocus Companion or TouchOSC. Everything is switched on under
*Edit → Settings → Sync* and is off by default.

| What | Transport | Use |
|---|---|---|
| OSC input | UDP, port 8000 (adjustable) | trigger scenes, blackout, master, banks, tempo |
| OSC output | UDP, to one or more `host:port` | feedback: controller buttons and faders follow DMXCraft |
| Tempo | Ableton Link (listening) or OSC | chases and effects follow the DJ's BPM |
| Timecode | MIDI Timecode (MTC) or Art-Net timecode | SUPER SCENES play in sync with a song |

## OSC input

Turn on “Receive OSC commands” and send UDP packets to this computer on the
shown port (allow DMXCraft in the firewall when asked). Addresses ignore
case. Scenes and banks are given by **name** (case ignored) or **number**
(the scene ID).

| Address | Arguments | Effect |
|---|---|---|
| `/dmxcraft/scene/go` | name or number | start the scene (if it is not running) |
| `/dmxcraft/scene/stop` | name or number | stop it (with its fade-out) |
| `/dmxcraft/scene/toggle` | name or number | start or stop |
| `/dmxcraft/scene/flash` | name or number, value | runs while the value is above 0 |
| `/dmxcraft/scene/<name or number>/go` | (value) | path form of the above, also `stop`, `toggle`, `flash` – for buttons that only send a value |
| `/dmxcraft/blackout` | (0/1) | without argument: toggle |
| `/dmxcraft/master` | 0.0–1.0 | overall brightness |
| `/dmxcraft/stopall` | | stop all scenes |
| `/dmxcraft/bank` | name, number or `all` | show a bank in CONTROL |
| `/dmxcraft/bank/next`, `/dmxcraft/bank/prev` | | next / previous bank |
| `/dmxcraft/tempo` | BPM (20–999) | external tempo (see below) |
| `/dmxcraft/seek` | name or number, position | SUPER SCENE: jump to seconds; other scenes: to the fraction 0–1 |

Buttons usually send 1 on press and 0 on release. A trailing **0** on
`go`, `stop`, `toggle`, `stopall` and `bank/next|prev` is taken as the
release and ignored, so one press does one thing. Bundles are supported.
While DMXCraft is locked including playback, OSC commands are ignored.

A `/dmxcraft/refresh` (or `/dmxcraft/feedback`) makes the OSC output send
the full state again, for a controller that was started after DMXCraft.

## OSC output (feedback)

Turn on “Send feedback to controllers” and enter where to send, as
`host:port`, e.g. `192.168.1.20:9000` for TouchOSC on a tablet (its
“receive port”). Several targets are separated by commas; a broadcast address
such as `192.168.1.255:9000` reaches all devices in the network.

DMXCraft sends only changes (checked 25 times a second), and the full state
when the output is switched on, the targets change or `/dmxcraft/refresh`
arrives. Values are floats unless noted.

| Address | Arguments | When |
|---|---|---|
| `/dmxcraft/scene/<number>/active` | 1 / 0 | a scene starts or stops |
| `/dmxcraft/scene/<name>/active` | 1 / 0 | the same, by name (not for names that are a number or contain `/`) |
| `/dmxcraft/scene/active` | ID (int), name (string), 1 / 0 (int) | the same in one message, for Companion and scripts |
| `/dmxcraft/blackout` | 1 / 0 | blackout changes |
| `/dmxcraft/master` | 0.0–1.0 | overall brightness changes |
| `/dmxcraft/bank` | name (string), `all` for all scenes | the bank shown in CONTROL changes |
| `/dmxcraft/tempo` | BPM | the external tempo changes (only with “Follow external tempo”) |

Blackout, master and bank use the same addresses as the input, so a TouchOSC
fader on `/dmxcraft/master` both sets and shows the brightness. For a scene
button, give it a second message on `/dmxcraft/scene/<name>/active` to light
it while the scene runs.

### Example: Rekordbox with TimecodeLink

TimecodeLink can send OSC when a track goes on master, at a time in the track
or at a hot cue. Point its OSC output at this computer, port 8000, and send
for example `/dmxcraft/scene/go "Drop"` at the drop of a track and
`/dmxcraft/bank "Track 12"` when the track starts.

## Tempo

“Follow external tempo” makes scenes and effects run faster or slower with an
external tempo. At the **reference tempo** (default 120 BPM) they run as
programmed, at 128 BPM they run 128 / 120 = 1.07 times as fast, and so on.
The factor is limited to 0.25–4.

* **Ableton Link** – DMXCraft listens to the Link session on the local network
  (UDP multicast 224.76.78.75:20808) and takes its tempo. It only listens: it
  does not appear as a peer and never changes the tempo of the others.
  Rekordbox (Performance mode, Link button), Traktor, Ableton Live and most DJ
  and music apps can share their tempo over Link. The settings show the tempo
  and the number of peers. When all peers are gone for 5 s the tempo falls back
  to the reference.
* **OSC** – `/dmxcraft/tempo 128` sets the tempo directly; it stays until the
  next one.

SUPER SCENE timelines are **not** stretched – they run in real time (or
follow timecode), so music and light on a timeline stay together. Only the
tempo is followed, not the beat phase: a chase runs at the right speed but
does not land exactly on the downbeat.

## Timecode

A SUPER SCENE can follow an external clock, so a light show programmed on its
timeline runs in sync with a song, wherever the DJ or the player starts,
jumps or pauses.

1. Turn on the source under *Settings → Sync → Timecode*:
   * **MIDI Timecode** – from every MIDI input (quarter frames and full
     frames). Between programs on the same computer use a virtual MIDI port
     (loopMIDI on Windows, the IAC driver on macOS).
   * **Art-Net timecode** – OpTimeCode packets on UDP port 6454 (the port is
     shared with other programs on this computer).
2. In the properties of the SUPER SCENE, turn on **Timecode** and enter its
   start position (hours:minutes:seconds). The scene covers the range
   start … start + timeline length.
3. The settings show the received position, frame rate, source and which
   scenes currently follow it.

Behavior:

* When the timecode enters the range of a scene, the scene starts at the
  matching position. It follows jumps (more than 80 ms off), holds while the
  source holds (the same position repeated) and is paused when the signal is
  lost for more than 0.3 s. When the timecode leaves the range, the scene
  stops.
* Stopping a following scene by hand ends the following until the timecode
  enters its range again.
* Frame rates 24, 25, 29.97 drop frame and 30 fps are supported (taken from
  the signal).
* For a DJ set, give each song its own hour (song 1 at 01:00:00, song 2 at
  02:00:00, …) and let the bridge tool send the timecode of the track playing
  on the master deck.

Not supported yet: LTC (timecode as an audio signal) and sending timecode.
