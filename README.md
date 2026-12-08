# rustymusic

Telegram voice chat music player in Rust. Built on [ferogram](https://github.com/ankit-chaubey/ferogram) and [tgcalls](https://github.com/ankit-chaubey/tgcalls).

## Modes

- Userbot (default): one account listens to commands and streams audio.
- Userbot + bot (`BOT_MODE=true`): the bot listens to commands and posts the messages in the group. The userbot only streams.

The userbot account must be a member of the supergroup, and a voice chat must be running.

## Setup

```
cp .env.example .env
```

Fill `API_ID` and `API_HASH` from my.telegram.org. For bot mode also set `BOT_TOKEN`.
Install `yt-dlp` and `ffmpeg`. ffmpeg is only used for files ntgcalls cannot read itself.

```
cargo run --release
```

The first run asks for the phone number and login code. The session is saved after that.
`SESSION_STRING` can replace the session file.

## Commands

Default prefix is `.` for userbot and `/` for bot mode. Change it with `PREFIXES`.

| Command | What it does |
|---|---|
| `play <name or link>` | Audio from yt-dlp, opus preferred |
| `vplay <name or link>` | Same with video |
| `play` / `vplay` as a reply to an audio or video file | Plays that file |
| `radio <link>` | Live or radio stream, nothing is downloaded |
| `playlist <link>`, `vplaylist <link>` | Adds a playlist, songs download one at a time as slots free up |
| `shuffle` | Shuffles the songs still waiting from a playlist |
| `search <name>`, `vsearch <name>` | Five results as buttons, bot mode only |
| `pause`, `resume` | Pause and resume |
| `skip` | Next song, leaves if there is none |
| `stop` | Clear everything and leave |
| `loop [on\|off]` | Repeat the current song |
| `seek 1:30`, `seek +30`, `seek -15` | Jump inside the song, needs ffmpeg |
| `volume 0-200` | Volume of the userbot in the call, as a reply it targets that user |
| `queue` | Current song, next song, loop, waiting playlist songs |
| `lyrics [name]` | Lyrics of the current song or the given name |
| `settings`, `adminonly [on\|off]`, `lang en\|hi\|es` | Per chat settings, saved in `SETTINGS_FILE` |
| `ping` | ntgcalls latency |

A caption of `.play` on an audio or video file works too.

## Queue

At most two songs per chat: the one playing and the next one, already downloaded.
Another request while both slots are used is refused before anything is downloaded.
When the queue runs out the account leaves the voice chat.

## Playlists and the two song limit

A playlist adds links only. The next song is downloaded when a slot is free, so two songs are on disk at most.

## Auto leave

The account leaves when the queue is empty, or when nobody else is in the voice chat for `ALONE_SECS`.

## Settings

`adminonly on` limits playback commands to chat admins. `lang` sets the language of the replies. Only admins can change them.

## Access

The userbot account always works. Add other user ids to `SUDO_IDS`, or set `PUBLIC=true` to let everyone use it.
