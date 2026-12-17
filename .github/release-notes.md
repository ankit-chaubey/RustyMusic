## Download and run

No Rust toolchain needed. Pick the archive for your system, extract it and start the binary. You also need `yt-dlp` and `ffmpeg` installed, they are not bundled.

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `rustymusic-@SHORT@-x86_64-unknown-linux-gnu.tar.gz` |
| Linux arm64 | `rustymusic-@SHORT@-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Apple silicon | `rustymusic-@SHORT@-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `rustymusic-@SHORT@-x86_64-pc-windows-msvc.zip` |

Get `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org). For bot mode also set `BOT_TOKEN` from [@BotFather](https://t.me/BotFather).

### Linux and macOS

```bash
curl -LO https://github.com/@REPO@/releases/download/@TAG@/rustymusic-@SHORT@-x86_64-unknown-linux-gnu.tar.gz
tar -xzf rustymusic-*.tar.gz
cd rustymusic-*/

cp .env.example .env
nano .env
./rustymusic
```

Replace the archive name in the `curl` line with the one for your platform. If the file will not start, run `chmod +x rustymusic`. On macOS, run `xattr -d com.apple.quarantine rustymusic` if the download is blocked.

### Windows (PowerShell)

```powershell
Invoke-WebRequest https://github.com/@REPO@/releases/download/@TAG@/rustymusic-@SHORT@-x86_64-pc-windows-msvc.zip -OutFile rustymusic.zip
Expand-Archive rustymusic.zip .
cd rustymusic-*

Copy-Item .env.example .env
notepad .env
.\rustymusic.exe
```

The first run asks for your phone number and login code. The session file `user.session` holds the login, so keep it private.

### Termux

Native Android builds are not published, because ntgcalls ships no Android library. Use the Linux arm64 archive inside `proot-distro` with Debian or Ubuntu, or build from source.

### Verify the download

Download `SHA256SUMS` from the assets below and run `sha256sum -c --ignore-missing SHA256SUMS` next to the archive.

## Changes
