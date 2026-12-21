# Stream Deck

DMXCraft runs Elgato Stream Decks directly over USB: the keys start scenes and
trigger everything a touch button can, and their displays show name, color and
state. Elgato's own program is not needed.

## Setting up

1. Close Elgato's Stream Deck program (also in the tray). Both programs would
   draw on the keys.
2. In the **Touch** tab choose *Edit → + → Stream Deck page* and pick the grid.
   Connected devices are listed at the top.
3. Put something on the keys:
   * click an empty key, then “Choose target …” in the bar on the right,
   * **Alt + click** a control anywhere in DMXCraft (it goes to the first free
     key of the page shown in the Touch tab),
   * **Fill from bank** puts all scenes of a bank on the free keys.

As soon as the show has a Stream Deck page, connected devices show it. Without
one, DMXCraft leaves them alone. *Settings → Stream Deck* shows the state of
every device, sets its brightness and switches the support off completely.

Keys can be dragged to another place (two keys swap), moved with the arrow
keys, duplicated and deleted. A smaller grid hides the keys beyond it; they
come back when it grows again.

## Look of the keys

* **Off:** black with a strip in the color of the key.
* **On:** filled with the color. With an image: a frame in the color.
* **Flash keys** (“While held”) carry a lightning bolt.
* Label, text size, colors, icon and image are set as for touch buttons, also
  separately for the On state. The style *Image only* leaves out strip, frame
  and bolt.

Without a text size the label is as large as it fits.

## Pages

The target *Stream Deck page* of a key shows the next, the previous or a
certain page. It changes the page of the device it is pressed on; on a normal
touch page it changes all devices.

* A device only shows pages that fit on it. It starts with a page in exactly
  its size; a second device of the same kind starts with the next one.
* *Show on* in the bar on the right (nothing selected) puts a page on a device.
* Neo: the two touch sensors change the page, the window shows its name.
* Stream Deck + and + XL: swipe over the touch strip.

## Dials

Pages for the Stream Deck + have dials below the keys. They take the targets of
a fader or knob (master, sound volume, fixed channels, live tracking …). The
touch strip shows name and value. Turning while the dial is pressed changes the
value in fine steps.

## Web remote

The touch remote on phones and tablets does **not** show Stream Deck pages, so
the device and a tablet can have their own surfaces. Switch on *In web remote*
in the settings of a page (nothing selected) to offer it there too. Page keys in
the web remote only change the page on that phone or tablet.

## Devices

| Device | Keys | Extras |
|---|---|---|
| Stream Deck (2019, MK.2, 15-key module) | 3 × 5 | |
| Stream Deck XL (also 32-key module) | 4 × 8 | |
| Stream Deck Mini (also 6-key module) | 2 × 3 | |
| Stream Deck Neo | 2 × 4 | window, 2 sensors |
| Stream Deck + | 2 × 4 | 4 dials, touch strip |
| Stream Deck + XL | 4 × 9 | 6 dials, touch strip |
| Stream Deck Pedal | 1 × 3 | no displays |
| Stream Deck (2017) | 3 × 5 | |

**Linux:** your user needs access to the device. Add this rule and replug it:

```sh
sudo tee /etc/udev/rules.d/60-dmxcraft-streamdeck.rules <<'RULES'
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0fd9", MODE="0660", TAG+="uaccess"
RULES
sudo udevadm control --reload-rules
```

## Good to know

* The playback lock also blocks the keys. Releasing a flash key always works.
* Unplugging a device releases the keys held on it.
* While the DMXCraft window is minimized, keys react slightly later (about
  0.1–0.3 s). Covered by another window there is no difference.

## For developers

* `crates/output/src/streamdeck.rs` – USB protocol (from
  [Elgato's documentation](https://docs.elgato.com/streamdeck/hid/)), one
  thread per device. All HID access goes through `hid.rs`.
* `crates/core/src/touch.rs` – `DeckGrid`, `DeckSlot`: a Stream Deck page is a
  touch page with a grid.
* `crates/app/src/stream_deck.rs` – pages, keys and dials of the devices;
  `look.rs` paints a key (also in the Touch tab), `render.rs` draws the changed
  keys off screen.
* Look at real key images without a device:
  `DMXCRAFT_KEYS=<folder> cargo test -p dmxcraft draw_keys -- --ignored`
