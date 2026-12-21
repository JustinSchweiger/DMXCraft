# Discord status

DMXCraft can show in your Discord status what you are doing (Rich Presence).
It is off by default; switch it on under *Edit → Settings → Discord*.

| Shown | Example |
|---|---|
| Open tab | Controlling lights |
| Running scenes | 3 scenes running |
| Name of the show, only with its own switch | Show: Summer festival |
| Time since DMXCraft was started | 01:24:10 |

The texts are in the language of the interface. *Others see* in the settings
shows the current text.

## Requirements

* The Discord app runs on the same computer. Discord in the browser does not
  offer the connection.
* Sharing your activity is allowed in the privacy settings of Discord.

If Discord is started later or restarted, DMXCraft connects again by itself
within a minute. With several Discord apps open (Stable, PTB, Canary),
the one that was started first is used; the settings show the connected user.

## For developers

`crates/app/src/discord.rs` talks to the local Discord client over its named
pipe or Unix socket (`discord-ipc-<n>`); DMXCraft itself sends nothing over
the network for this. Name and icon come from the application behind
`APPLICATION_ID` in the
[Discord developer portal](https://discord.com/developers/applications). The
ID is public, no secret is needed. Forks should use their own application.
