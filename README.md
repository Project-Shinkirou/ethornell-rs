# ethornell-rs

A Rust implementation of the Ethornell / BURIKO General Interpreter (BGI)
for playing visual novels.

[Download a release](https://github.com/xmoezzz/ethornell-rs/releases) ·
[Platform setup and build instructions](platform/README.md)

| Desktop · Title screen | Desktop · Dialogue | Web · Chrome |
|:---:|:---:|:---:|
| ![千の刃濤、桃花染の皇姫 体験版 title screen](images/desktop-title.jpg) | ![Character sprites and message window](images/desktop-scene.jpg) | ![The same game running in Chrome](images/web.jpg) |

## Play a game

On Windows, macOS, Linux or FreeBSD, open Ethornell and select the game
folder containing the `.arc` files. You can also pass the folder directly
from a terminal.

```sh
ethornell "/path/to/game"
```

To build and run from source, run this command in the repository root.

```sh
cargo run --release -p ethornell-cli -- "/path/to/game"
```

See the [platform guide](platform/README.md) for Android, iOS, web,
Nintendo Switch and PS Vita.

## Game configuration

If text appears garbled, create `config.toml` beside the game's `.arc` files.
This example uses GBK for translated dialogue and CP932 for the original
Japanese system files.

```toml
[game]
system_nls = "sjis"
nls = "gbk"
```

`system_nls` controls system text and archive filenames. `nls` controls
BCS scenario text. Both accept `sjis` (CP932), `gbk`, `big5` and `utf8`.

## Contributing

<p align="center">
  <img src="icon/crysirror.svg" width="120" height="120" alt="CrySirror logo">
</p>

This project is part of [CrySirror](https://github.com/xmoezzz/CrySirror).
Open issues and pull requests here for BGI fixes and improvements.
For new platform ports, use the CrySirror repository.

## License

[Mozilla Public License 2.0](LICENSE)

## ShinkiEMU core CI

CI tests and builds the locked `shinki-emu-ethornell-rs` adapter with `diagnostic-bridge` for Windows, Linux, macOS (Arm64 and x64), Android (Arm64 and x64), and iOS (Arm64 device, Arm64 and x64 simulators). Android and iOS tests run on the desktop build host; the target core itself is linked for Android API 28 or the appropriate Xcode SDK.

Local builders need Java on the host `PATH` to compile Ruffle's ActionScript library. Linux hosted CI installs OpenJDK 17.

To stage one target, manually dispatch **ShinkiEMU core CI** with a reviewed, Git-tracked attribution JSON and the target triple. Desktop and Android stage standalone inputs; iOS stages an unsigned composition input. The workflow does not allocate a release sequence or upload binaries on a public repository.

Use the tracked [release attribution](.shinki/release-attribution.json) for staging. It records the existing Manager upstream pin and sequence and does not reserve a Git tag.

## Shinki embedded adaptation

The `shinki` branch integrates [upstream main at 07138371](https://github.com/xmoezzz/ethornell-rs/tree/07138371512d10b6d66002707d64cd20af51ba20).
The `shinki-emu-ethornell-rs` crate uses the host-driven frontend on desktop
and mobile. It calls the BGI runtime scheduler, reads the upstream CPU
presenter and leases a copy of each published frame. The core uses the
original audio system and releases it on the session thread.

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

Each session owns a native worker, scheduler, CPU presenter and audio backend.
Focus loss clears held input without pausing the native player. Cancellation invalidates host window requests before join.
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

The ABI and build helper use ShinkiEMU-CoreKit at
`58d00070ebe02030de1cde9e3d91abd696201067`. The audio backend uses crates.io
Kira 0.8.7 (MIT or Apache-2.0) and CPAL 0.15.3 (Apache-2.0).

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
files. Exercise title/menu, dialogue, native save/load, focus changes and
close/reopen through the real Manager window. Run acceptance manually, without
automated input or screenshot drivers.

The engine crates linked by the Shinki adapter and the adapter itself inherit
upstream's workspace `MPL-2.0` declaration. The adapter ships the full
[Mozilla Public License 2.0 text](LICENSE-MPL-2.0). The MPEG-1/2 decoder has
separate [license terms and attributions](crates/na_mpeg2_decoder/NOTICE.md).
