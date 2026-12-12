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
Install `yt-dlp` and `ffmpeg`. See the ffmpeg section below for when it runs.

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
| `fplay`, `fvplay` | Same as play, but replaces the current song right away |
| `radio <link>` | Live or radio stream, nothing is downloaded |
| `playlist <link>`, `vplaylist <link>` | Adds a playlist, songs download one at a time as slots free up |
| `shuffle` | Shuffles the songs still waiting from a playlist |
| `search <name>`, `vsearch <name>` | Five results as buttons, bot mode only |
| `pause`, `resume` | Pause and resume |
| `skip` | Next song, leaves if there is none |
| `stop` | Clear everything and leave |
| `remove` | Drops the song queued next |
| `autoplay [on\|off]` | When the queue runs out, play a related YouTube song |
| `loop [on\|off]` | Repeat the current song |
| `seek 1:30`, `seek +30`, `seek -15` | Jump inside the song, needs ffmpeg |
| `volume 0-200` | Volume of the userbot in the call, as a reply it targets that user |
| `replay` | Restart the current song |
| `queue` | Current song, next song, loop, waiting playlist songs |
| `position` | Progress of the current song |
| `lyrics [name]` | Lyrics of the current song or the given name |
| `settings`, `adminonly [on\|off]`, `cleanmode [on\|off]`, `lang <code>` | Per chat settings, saved in `SETTINGS_FILE` |
| `auth`, `unauth`, `authlist` | Users allowed to play when admin only is on. Reply to a user or send an id |
| `active` | Number of active voice chats, owner only |
| `ping` | ntgcalls latency |

A caption of `.play` on an audio or video file works too.

## Queue

At most two songs per chat: the one playing and the next one, already downloaded.
Another request while both slots are used is refused before anything is downloaded.
When the queue runs out the account leaves the voice chat.

## Playlists and the two song limit

A playlist adds links only. The next song is downloaded when a slot is free, so two songs are on disk at most.

## Streaming mode

`STREAM=true` makes `play` start without downloading. yt-dlp pipes the audio into ffmpeg, which copies Opus as it is and converts anything else. The codec comes from yt-dlp, or from ffprobe when yt-dlp does not report one. Title, length, seek and loop still work. `vplay` always downloads, because video needs two streams merged.

## Assistant auto-join

In bot mode the bot creates a single use invite link and the userbot joins with it, so groups need no manual setup. The bot needs the invite users admin right.

## Now playing card

In bot mode the message is the video thumbnail with the title, duration and who requested it. It falls back to plain text when there is no thumbnail.

## Clean mode

`cleanmode on` deletes the bot's messages after `CLEAN_DELAY` seconds. The now playing message stays until the song changes.

## Languages

Replies come from `locales/<code>.yml`. Copy `en.yml` to a new code, translate the values, and restart. Missing keys fall back to English.

## Many chats

Every chat has its own queue and call. `MAX_CHATS` caps active calls and `MAX_DOWNLOADS` caps parallel downloads.

## Autoplay

`autoplay on` keeps the music going. While a YouTube song plays, the next one is picked at random from YouTube's mix for it, skipping songs already played in that chat, and downloaded into the free slot. It only follows YouTube links, so local files and radio do not trigger it. `stop` ends it.

## When ffmpeg runs

Files ntgcalls reads itself need no ffmpeg process. Opus (ogg, webm, mka) is passed through untouched. mp3, aac, flac, alac, vorbis, wav and mp2 are decoded by ntgcalls itself. h264, vp8, vp9, av1 and hevc video are read directly.

ffmpeg runs for:
- `seek`, on any file (`replay` restarts from zero and does not need it)
- `radio` and every other URL
- `STREAM=true`
- formats ntgcalls cannot read: WMA, raw AC-3, mpeg4 video

## Auto leave

The account leaves when the queue is empty, or when nobody else is in the voice chat for `ALONE_SECS`.

## Settings

`adminonly on` limits playback commands to chat admins. `lang` sets the language of the replies. Only admins can change them.

## Access

The userbot account always works. Add other user ids to `SUDO_IDS`, or set `PUBLIC=true` to let everyone use it.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
