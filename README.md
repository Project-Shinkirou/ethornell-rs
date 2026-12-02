# ethornell-rs

`ethornell-rs` is a reimplementation of the Ethornell / BURIKO General Interpreter (a.k.a. "BGI") visual novel engine.

## ShinkiEMU core CI

CI tests and builds the locked `shinki-emu-ethornell-rs` adapter with `diagnostic-bridge` for Windows, Linux, macOS (Arm64 and x64), Android (Arm64 and x64), and iOS (Arm64 device, Arm64 and x64 simulators). Android and iOS tests run on the desktop build host; the target core itself is linked for Android API 28 or the appropriate Xcode SDK.

Local builders need Java on the host `PATH` to compile Ruffle's ActionScript library. Linux hosted CI installs OpenJDK 17.

To stage one target, manually dispatch **ShinkiEMU core CI** with a reviewed, Git-tracked attribution JSON and the target triple. Desktop and Android stage standalone inputs; iOS stages an unsigned composition input. The workflow does not allocate a release sequence or upload binaries on a public repository.

Use the tracked [release attribution](.shinki/release-attribution.json) for staging. It records the existing Manager upstream pin and sequence and does not reserve a Git tag.

<table>
  <tr>
    <td width="50%" align="center">
      <img src="./images/desktop-title.jpg" width="100%"><br>
      <b>Desktop</b><br>
      <sub>千の刃濤、桃花染の皇姫 体験版 (BGI 1.622), title screen.</sub>
    </td>
    <td width="50%" align="center">
      <img src="./images/desktop-scene.jpg" width="100%"><br>
      <b>Desktop</b><br>
      <sub>Character sprites, face window and message window.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="./images/web.jpg" width="100%"><br>
      <b>Web</b><br>
      <sub>The same game in Chrome (WebAssembly, WebGL2).</sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

The runtime detects the native game identifier from the comparison in
`system.arc:ipl._bp`. If detection is unavailable, the identifier falls back to
`Tayutama2TV`. For example:

```sh
cargo run -p ethornell-cli -- run --game /path/to/game
```

`--game` locates the resource archives, loose files, and user data.

Without arguments (a double-click), `ethornell` asks for the game folder;
`ethornell /path/to/sun_flower` plays it directly.

Builds for Windows (x86_64), Linux (x86_64 and AArch64), FreeBSD (x86_64),
macOS (a universal `Ethornell.app`), Android (APK), iOS (unsigned IPA), the
web (a static page), Nintendo Switch (NRO) and PS Vita (VPK) are published on
[GitHub Releases](https://github.com/xmoezzz/ethornell-rs/releases).
The `pre-release` entry follows `main`; `v*` tags publish versioned releases.
See [`platform/`](platform/README.md) for building and using each platform,
including the Android and iOS apps and the console ports.

The window uses the game's icon from `icon.png`, an `.ico` file, or the icon
resources embedded in its Windows executable, in that order.

## Game configuration

An optional `config.toml` sits beside the game's ARC files. For a translation
with GBK scenario strings and CP932 system files, use:

```toml
[game]
system_nls = "sjis"
nls = "gbk"
```

- `system_nls` is the default code page for system script strings and archive
  entry names. It defaults to `sjis` (CP932).
- `nls` is the code page for the BCS string pool. It inherits `system_nls` when
  omitted. A game with scripts in different encodings can override it for
  individual BCS resources under `[game.script_nls]`.

For example, `"side-story" = "sjis"` in that table selects CP932 for the
archive entry named `side-story`. Use the full resource name as stored in the
archive, including its extension if present. Names are ASCII case-insensitive.

All settings accept `sjis`, `gbk`, and `utf8`. On Android and iOS, the launcher's
GBK preference supplies a per-game fallback when `nls` is omitted. A value in
`config.toml` takes precedence. See [ADR 0009](src/adr/0009-game-text-encodings.md)
for details.

When an executable cannot identify the native API set, the engine can use
BP scripts to select one. After a successful VM startup, the engine saves
the result as `api-profile-<fingerprint>.toml` in the writable user data
directory. The filename identifies the analyzed BP scripts and the analysis
revision. The file contains the selected `api-set` ID. See
[ADR 0010](src/adr/0010-bp-api-set-detection-cache.md) for platform paths.

## Claims
<p align="center">
  <img src="icon/crysirror.svg" width="160" height="160" alt="CrySirror logo">
</p>

This project belongs to `CrySirror` [project](https://github.com/xmoezzz/CrySirror), which is a unified engine backend for visual novels and 3D games. 

1. Bug fixes and improvements for the original Ethornell / BURIKO General Interpreter (a.k.a. "BGI") engine is acceptable in this repository. 

2. If you want to support a new platform (e.g. game console), please create an issue or pull request in the `CrySirror` repository instead of this one. 

## Shinki embedded adaptation

The `shinki` branch incorporates the Shinki adapter replay onto upstream
`main` at `3ee43dab43854e2f9c614dd1d26213e17911d877`.
`crates/shinki-emu-ethornell-rs` (package
`shinki-emu-ethornell-rs`, library `shinki_emu_ethornell_rs`, plugin id
`ethornell-rs`) is a thin ABI adapter around the
original BGI VM, native media/audio/save implementation and GPU compositor.
The standalone and embedded frontends share graph, text, ruby and modeless-UI
composition. Embedded rendering reads the final offscreen GPU target; it does
not create a window or present.

The ABI exports `shinki_emu_query`; static registration uses `QUERY`.
The descriptor and probe share the format identifier `bgi-bp-arc`. This is a
machine-readable ABI symbol, not a display label with spaces or slashes.
The probe requires a readable `ipl._bp` in a direct `system.arc` (case
insensitive); it does not search child directories.
`diagnostic-bridge` is for dynamically loaded modules. Static builds reuse the
host tracing subscriber. Startup-only configuration fields are `trace` and
`fail_on_stub` (advanced) plus the display localization fields; no text/resource
hooks, live configuration or render-extent control are advertised, and open
rejects any nonzero requested render extent.

ShinkiEMU's Android ARM64 and x86-64 packages use the dynamic ABI with the
host-driven frontend. On activation, the Manager supplies its JavaVM and
Application global reference through `shinki.emu.android_context` v1 before
core initialization. The product wrapper selects Oboe's shared C++ runtime.

Logical size L is the script's native screen size. Raster R equals L. Output O
is the host's actual client size and does not resize R. Pointer coordinates
already refer to the displayed raster; the adapter applies no second host
scaling. Primary/secondary/middle ABI buttons 1/2/3 map to native 1/2/4.
Keyboard semantics retain the original arrow/Enter/Space mapping and native
edit-text handling. Wheel values retain fractional line detents.

Each session owns a native worker, scheduler, GPU device and audio backend.
Pause/suspend freezes engine time and playing audio channels; focus loss
clears held input. Cancellation invalidates host window requests before join.
CPU frame leases own immutable pixels independently of session shutdown.
Close/reopen does not recreate an OS event loop. Native file/folder chooser
requests and desktop-wallpaper changes currently fail explicitly in embedded
mode because the host has no cancellable service for them; message, text and
bounded item dialogs use the typed host modal service.
Host failures retain the requested operation, flags and coordinates together
with the Host error code and message; failed window operations are not acknowledged.
Only native void cursor motion retains the fixed upstream
`6550460beb2012781cdaffdf18da59780de422ef` frontend policy
(`crates/ethornell-app/src/window.rs:389-397`): an execution failure is warned
and gameplay continues, without acknowledging a successful warp or updating
actual Host cursor state. Cancellation, stale context, malformed protocol and
other window/modal operations remain errors.

Dependencies are exact git revisions: `shinki-emu-abi` (C ABI v3) and
`shinki-emu-build` from
`Project-Shinkirou/ShinkiEMU-CoreKit@58d00070ebe02030de1cde9e3d91abd696201067`,
and Kira 0.8.7 from
`Project-Shinkirou/kira@da8668fcd5e543eec2e9ea9871b310276e09fdc5`. The Kira fix
is separate from the adapter, based on upstream
`f46857e121872416fba0d539ff3d59aa99876fb8`, retaining its MIT/Apache-2.0 files.
It joins the desktop device watcher and adds an explicit gameplay-thread
decoder owner. Native audio shutdown drops the manager/device first, then
cancels and joins all registered movie-audio decoders. No joins run in the
realtime callback and dropping a playback handle still leaves playback alone.
The root patches CPAL 0.15.3 to
`Project-Shinkirou/cpal@ecfda841a9140d60bbec1630d47ca91f1a77b8f3` (upstream
`ac6cbb2ba55e61665a35ab88ae136a83380d1354`, original Apache-2.0 license).
Its WASAPI stream destructor also joins when the Terminate channel is already
disconnected. Integrating workspaces must repeat this root-level patch because
Cargo ignores dependency-local patches.

Build the Windows adapter from the fork checkout with Rust 1.99 or newer
and MSVC build tools:

```sh
cargo build --manifest-path Cargo.toml --locked --release --target x86_64-pc-windows-msvc -p shinki-emu-ethornell-rs --features diagnostic-bridge
```

`build.rs` writes target/profile, `LICENSE-MPL-2.0` and `MODIFICATIONS.md` into
`OUT_DIR/core-build.json`. No core Resources are required; archives and optional
font overrides come from the user's game tree.

For manual acceptance, load `target/x86_64-pc-windows-msvc/release/shinki_emu_ethornell_rs.dll`
in the integrated Shinki Manager using an authorized game copy and isolated user
files. Exercise title/menu, dialogue, native save/load, pause/resume and
close/reopen through the real Manager window. Run acceptance manually, without
automated input or screenshot drivers.

The engine crates linked by the Shinki adapter and the adapter itself inherit
upstream's workspace `MPL-2.0` declaration. The adapter ships the full
[Mozilla Public License 2.0 text](LICENSE-MPL-2.0). The MPEG-1/2 decoder has
separate [license terms and attributions](crates/na_mpeg2_decoder/NOTICE.md).
