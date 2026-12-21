# RL Tracker – native client

Reads Rocket League's Stats API (TCP, port 49123), follows each online match and
uploads the result to the RL Tracker website. Three programs share one core;
friends pick the small app or the full client:

- `rl-tracker-app`: the app. It lives in the system tray: left-click the icon
  for a small window (account and linking, server, game status, upload queue;
  the menu at the top right has the dashboard on the website, data folder,
  settings, updates and Quit); right-click the icon for Open / Quit. Closing
  the window keeps it running in the tray; launching it again shows the
  window. The icon gets a green dot while connected to the game and an amber
  one when it needs attention. With *Start with Windows* it starts hidden
  (`--background`). Logs go to `client.log` in the data folder.
- `rl-tracker-full`: the full client. The same tray app (it shares the code
  in `src/bin/app`), but its window is the website's pages: dashboard,
  matches, playlists, friends and profiles, and settings, with the tray app's
  own controls (linking, game status, its settings) under *This PC*. The pages
  read everything from the website's `/api/client/*` routes, so the website
  has to be on a version that has them. Pick this or `rl-tracker-app`: they
  share the data folder and link, and only one of them runs at a time.
- `rl-tracker`: the same as the app from a terminal, plus `link` / `unlink` / `status`.

All three use the same data folder, so linking in one links the others. Run
one of them, not two (both would upload the same matches; the server ignores the
duplicates).

## Build

Requires Rust (GNU toolchain) and MinGW-w64 on `PATH` (installed with
`winget install BrechtSanders.WinLibs.POSIX.UCRT`).

```sh
cargo test
cargo build --release      # target/release/rl-tracker.exe, rl-tracker-app.exe and rl-tracker-full.exe
cargo install --path .     # put both on PATH (%USERPROFILE%\.cargo\bin)
```

## Releases and updates

`.github/workflows/release-desktop.yml` builds and publishes a release when a
version tag is pushed.

### How to release

Example for version 0.5.0; use the next version number each time.

1. **Set the version.** In `apps/desktop/Cargo.toml`, change
   `version = "0.4.0"` to `version = "0.5.0"`.
2. **Update `Cargo.lock`.** From `apps/desktop`, run `cargo check` (or any
   build). This writes the new version into `Cargo.lock`.
3. **Commit everything.** The commit message is always exactly `Release X.Y.Z`:

   ```sh
   git add .
   git commit -m "Release 0.5.0"
   ```

4. **Tag the commit.** The tag is the version with a `v` in front:

   ```sh
   git tag v0.5.0
   ```

5. **Push the commit and the tag:**

   ```sh
   git push
   git push origin v0.5.0
   ```

6. **Watch the build.** On GitHub, the *Actions* tab shows a run named
   "Release 0.5.0". It takes about 5 minutes.
7. **Check the release.** When the run is green, *Releases* has
   "RL Tracker 0.5.0", with `rl-tracker-app.exe`, `rl-tracker-full.exe`,
   `rl-tracker.exe` and `SHA256SUMS.txt`.

Running apps then find the update on their own: at startup, every 6 hours, or
right away with *Check for updates* in the menu. New friends download
`rl-tracker-full.exe` or `rl-tracker-app.exe` from the latest release.

**If the run fails:**

- *"Tag v0.5.0 doesn't match version …"*: the tag and `Cargo.toml` disagree.
  Delete the tag with `git tag -d v0.5.0 && git push origin :refs/tags/v0.5.0`,
  fix the version, commit, then tag and push again.
- *Tests or build fail*: fix the code, commit, then move the tag to the new
  commit in the same way (delete the tag, `git tag v0.5.0`, push it again).
  No release is published until a run succeeds.

Never reuse a version number that is already released. A running app only
updates to a *higher* version, so a re-released 0.5.0 would never reach
anyone who already has 0.5.0.

Running the workflow by hand (*Actions → Release desktop client → Run
workflow*) only builds: the exes are an artifact on that run, and no release
is made.

### What a release contains

The release has `rl-tracker-app.exe` and `rl-tracker-full.exe` (friends
download one of them), `rl-tracker.exe` and `SHA256SUMS.txt`. Releases are built with the live
server as the default (repository variable `RL_TRACKER_DEFAULT_SERVER`
overrides it).

Copies built by the workflow update themselves from that repository's
releases (the repository has to be public). They check at startup and every
6 hours, and from *Check for updates* in the menu. A new version is only
announced: *Update and restart* in the window installs it (it's disabled while
a match waits to upload). The download is checked against `SHA256SUMS.txt`,
swapped in for the running exe, and the new version is started. Each program
updates to its own exe, so the small app stays small. Local builds
don't update (the menu says "development build"); to point one at a
repository, build with `RL_TRACKER_UPDATE_REPO=owner/name`.

## Use

```sh
rl-tracker link            # once: opens the site, you approve the code
rl-tracker                 # track and upload (leave it running while you play)
rl-tracker status          # link, your in-game IDs, upload queue
rl-tracker unlink          # revoke this PC's token
```

From the repo root, `npm run client -- link` and `npm run client` do the same.

`link` takes `--server <url>` (default `http://localhost:3000`, or
`RL_TRACKER_SERVER`) and `--name <device name>` (default: the PC's name).

**Stats API switch (app only):** a fresh Rocket League install has the Stats
API off (`PacketSendRate=0` in `TAGame\Config\DefaultStatsAPI.ini`). The app
finds the game (Steam libraries, and the Epic launcher's list) and, while the
API is off, shows *Turn on Stats API*. That sets `PacketSendRate=30` (and
`Port=49123` if it is 0), keeping the rest of the file. Where the game folder
isn't writable (Epic's default under Program Files) Windows asks for
permission and the app reruns itself as administrator with
`--enable-stats-api <ini>` for just that change. The game reads the file at
start, so restart it afterwards. `RL_TRACKER_GAME_DIR` points the check at one
game folder instead (for testing).

**Screenshots (app only):** a finished match waits 30 s before it uploads
(*Upload after* in the window). Press the screenshot key (default F8, works
while the game has focus) on the post-match/MMR screen to capture the Rocket
League window; it's saved as `screenshots\<match>-<n>.png` in the data folder
and attached to the waiting match. Nothing is uploaded yet; reading the MMR
from them comes next. Capture uses Windows Graphics Capture (like OBS); use
borderless or windowed mode. The key is taken system-wide while the app runs.

Matches are queued even before the PC is linked, and uploaded once it is.
Every finished match is first written to `queue\` in the data folder and then
uploaded, so matches survive a server outage, no internet or closing the client;
they're retried with backoff (5 s up to 5 min). Matches the server refuses for
good (invalid data) are moved to `queue\rejected\`. Offline/private matches
without a match GUID are not tracked.

The client identifies you by the in-game IDs on your account (fetched from
`/api/me` at start: your Steam ID after signing in with Steam), and otherwise by
the team the game streams live car data for.

### Which website it uploads to

The server is saved in `config.json` when linking. A fresh install uses the
built-in default: `http://localhost:3000`, or whatever `RL_TRACKER_DEFAULT_SERVER`
was set to at build time. Build the copies you hand out with:

```powershell
$env:RL_TRACKER_DEFAULT_SERVER = "https://your-domain"; cargo build --release
```

To use another server, change it under *Server* in the app window (only while
not linked; unlinking resets it to the default), or run
`rl-tracker link --server https://your-domain`.

Data folder: `%APPDATA%\rl-tracker` (`config.json` with the server and token,
`queue\`); set `RL_TRACKER_HOME` to use another.

| Option (tracking) | Default | |
|---|---|---|
| `--host` / `RL_STATS_HOST` | `127.0.0.1` | |
| `--port` / `RL_STATS_PORT` | `49123` | `Port=` in `TAGame\Config\DefaultStatsAPI.ini` |
| `--me <name or PrimaryId>` | – | extra ID that is you |
| `--offline` | off | don't upload |
| `--log <file>` | – | append each finished match as a JSON line |
| `--json` | off | also print each match as JSON |

`RUST_LOG=debug` gives more output.

## Testing without the game

With Rocket League closed, or on another port as here:

```sh
RL_STATS_PORT=49200 npm run simulate -- --matches 3 --size 2   # from the repo root
RL_STATS_PORT=49200 npm run client
```

## Layout

- `src/decoder.rs`: splits the TCP stream into JSON messages
- `src/protocol.rs`: Stats API message types
- `src/tracker.rs`: match state machine
- `src/statsapi.rs`: finds Rocket League and turns its Stats API on
- `src/summary.rs`: the finished-match record (upload format, `schemaVersion` 1)
- `src/config.rs`: data folder and `config.json`
- `src/api.rs`: website API (linking, `/api/me`, uploads)
- `src/queue.rs`: on-disk upload queue and the upload loop
- `src/engine.rs`: game connection loop, uploader, link flow (shared)
- `src/icon.rs`: the icon, drawn in code (tray and, via `build.rs`, the .exe)
- `src/main.rs`: command-line client
- `src/bin/app/`: the app: `window.rs` (egui window and tray), `worker.rs`
  (background tracking/uploading/linking), `platform.rs` (single instance,
  Start with Windows), `update.rs` (updates from GitHub releases)
