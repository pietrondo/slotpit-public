# SlotPit

3D 1:32 digital slot-car racing in Rust, built with [Bevy](https://bevy.org) 0.20 and egui.
Thirty-five procedural spline tracks (six used by the career and GP), sixteen car classes
(including one you assemble from body blocks), three AI opponents, a 6-stage career,
a 6-round GP championship and a single-race mode. Several tracks are stunt layouts: vertical
loops, canyon ramps and crests.

## Requirements

- Rust stable (Bevy 0.20 needs Rust 1.97 or newer)
- Windows 10/11 with a Vulkan or DX12 GPU (64-bit)
- On Linux, the usual Bevy system packages (`libasound2-dev`, `libudev-dev`, X11/Wayland libs)

## Run, test, build

```powershell
cargo run                 # debug build, opens the paddock menu
cargo run --features fast # same, but Bevy is dynamic-linked: relinks take ~1 s
cargo test                # 57 unit tests (track, physics, AI, scoring, aero, jumps, saves, input)
```

`[profile.dev]` compiles our crate at `opt-level = 1` and the dependencies at `opt-level = 3`
with no debug info: Bevy at 0 renders a slideshow, and the dependency tree only compiles once.
Release builds strip symbols before shipping.

Release build with the version in the file name:

```powershell
.\tools\build-release.ps1
```

This reads `version` from `Cargo.toml`, runs `cargo build --release --locked --no-default-features`
(no dev harness in the shipped binary), and copies the binary to `dist/slotpit-v<version>.exe`,
printing its size and SHA-256. Upload that file to itch.io.

### Publish to itch.io (butler)

```powershell
.\tools\install-butler.ps1      # once, puts butler on your user PATH
butler login                      # once per machine
.\tools\butler-push.ps1         # builds if needed, then pushes
```

The push script reads the version from `Cargo.toml`, sends `dist/slotpit-v<version>.exe` to
`pietrondo/slotpit:windows` with `--userversion <version>`, and fails with a clear message when
butler is missing or not logged in. Override the target with `-Target user/game`, `-Channel linux`,
or the `ITCH_TARGET` / `ITCH_CHANNEL` environment variables. `-SkipBuild` uploads the existing exe.

The `Release` GitHub Actions workflow does the same on a `v*` tag using the `BUTLER_API_KEY` secret;
without the secret it still builds the exe and skips the upload.

### Flatpak (Linux)

```powershell
.\tools\build-linux.ps1      # dist\slotpit-v<version>-linux-x86_64.tar.gz
.\tools\build-flatpak.ps1    # dist\slotpit-v<version>-x86_64.flatpak
```

The bundle is built in Docker from `packaging/flatpak/` (manifest template, desktop entry, AppStream
metainfo). Install it with `flatpak install --user dist\slotpit-v<version>-x86_64.flatpak`.

## Android

The crate builds an APK with `cargo-apk` (NativeActivity backend). `src/lib.rs` holds the game and
generates `android_main`; `src/main.rs` is only the desktop entry point, so desktop builds and tests
are unchanged.

Prerequisites (install these yourself; the script only checks them):

- Android SDK with `platforms;android-34`, `build-tools;34.0.0`, `platform-tools`
- Android NDK (r26/r27), with `ANDROID_NDK_HOME` pointing at the NDK folder
- `ANDROID_HOME` pointing at the SDK
- JDK 17+ on `PATH` (used by `keytool` and the build-tools)
- `cargo install cargo-apk --locked`

Then:

```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\26.1.10909125"
.\tools\android-build.ps1          # release APK (adds the arm64 rustup target)
.\tools\android-build.ps1 -DebugBuild   # debug APK, easier to iterate on
```

Output: `target\release\apk\slotpit.apk` (debug: `target\debug\apk\slotpit.apk`); the script prints
size and SHA-256. Install with `adb install -r target\release\apk\slotpit.apk`.

### Google Play bundle (AAB)

Play only accepts App Bundles for new apps, so there is a small Gradle project in `android/` that
builds the same NativeActivity app (no Java, no dex) and packages the Rust `cdylib` produced by
`cargo-ndk`:

```powershell
cargo install cargo-ndk --locked     # once
.\tools\android-aab.ps1              # android\app\build\outputs\bundle\release\app-release.aab
```

`targetSdk` is 36 and `versionCode` is derived from the Cargo version
(`major*1_000_000 + minor*1_000 + patch`, so 0.23.0 becomes 23000) — it must grow on every upload.
The bundle is signed with the same upload key as the APK, so keep `slotpit-release.jks` safe.
Store assets for the listing live in `dist\play\` (512×512 icon).

Release builds must be signed: on first run the script creates
`%USERPROFILE%\.android\slotpit-release.jks` (password `slotpit-android`, override with
`-KeystorePassword`). Keep that file — Android refuses to update an app signed with another key.

Known limits:

- No on-screen touch controls yet: the APK boots to the menu, but racing still needs a keyboard or gamepad.
- Campaign progress/settings use the desktop data paths, so they are not persisted on Android.
- Only `aarch64-linux-android` is built: no 32-bit ARM and no x86_64 emulator APK.

## Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Throttle | `Space` / `W` / `Up` | `RT` / `A` |
| Brake | `S` / `Down` / `Left Shift` | `LT` |
| Pre-arm lane change | `A` / `Left`, `D` / `Right`, `E` / `Q` | D-pad / West / East / North |
| Camera chase / helicopter / overview | `C` | `Right stick click` |
| Debug beads overlay | `B` | - |
| Restart race | `F5` | `Start` |
| Force marshal reset when desloted | `R` | `D-pad down` |
| Back to menu | `Esc` | `Select` |

Throttle, brake, lane changes, camera and recover can be rebound in **CONFIGURAZIONE → TASTI**
(three slots per action, click and press). The pad can swap its triggers for two-hand driving,
and the trigger travel is calibrated there. Pause, restart, beads and fullscreen stay on fixed keys.

## Car setup and aero

In the paddock pick a class, then **assemble** the car in the Livery Studio: motor (Club Stock, Torque Pro,
Screamer), one of seven tyre compounds, ballast, the **rear-wing flap**, the **front-wing flap** (on models
that have one) and the **livery** for that model. The Studio is a 3D turntable where the real car mesh spins
while you change the setup and repaint body, details and rims with live material updates.

Both flaps are stored per class. The rear flap (`0.0` low drag, `1.0` max downforce) is the main grip lever:
it loads the rear axle and adds drag. The front flap loads the nose for turn-in, with a smaller downforce and
drag share; Rally Raid and Stock Car have no front wing, so the slider is hidden for them. The garage previews the combined
downforce and drag at 25 m/s, and the race HUD shows the live values. Both wings tilt on the car mesh.

The model follows the real thing in spirit: a 1:32 slot car gets its grip from tyres plus the magnet, and
aero only matters as speed squared, mostly as drag. The flaps are a game lever, tuned to be felt without
pretending a scale car has F1 downforce.

## Jumps

`CanyonJump` has two ramps. A car leaves the slot when the required centripetal pull `v^2 * k` at a crest
exceeds the hold limit; it then flies ballistically, keeps counting distance and lap time, and re-attaches
when the chassis meets the ribbon again (or after a 2.6 s timeout). Landing scrubs 8% of the speed.
Cars in the air fly over the ones below, so collisions are skipped.

## Saved files

All live in the per-user data folder, so the game works when installed in a read-only place:

- `progress.txt` - career stage and unlocked stages
- `tournament.txt` - Grand Prix round, standings and whether the championship is finished
- `setup.txt` - language, car class, body kit, engine, tyres, rims, ballast, gear, magnet, volumes, livery and wing flaps
- `input.txt` - trigger calibration, swapped triggers and the rebound keys
- `video.txt` - fullscreen, resolution, V-Sync, MSAA and shadows
- `race_telemetry.log` - per-race telemetry, appended so older sessions stay for comparison

On Windows the folder is `%LOCALAPPDATA%\SlotPit`, on Linux `$XDG_DATA_HOME/SlotPit` (or
`~/.local/share/SlotPit`), on macOS the same XDG fallback. Without a home directory it falls
back to the current directory.

## Layout

```
src/main.rs      app setup, game states, campaign/tournament scoring, logging
src/car.rs       car classes, tyres, aero data, procedural car meshes
src/physics.rs   slot-constrained physics, aero, deslots, collisions, standings
src/ai.rs        look-ahead AI driver and difficulty
src/track.rs     spline beads, procedural track and scenery meshes
src/ui/          paddock menu, race HUD, shared minimap
assets/ui/       embedded menu logo
tools/build-release.ps1
```

## License

All rights reserved. No `LICENSE` file has been added yet; choose and add one before
distributing the game outside itch.io.
