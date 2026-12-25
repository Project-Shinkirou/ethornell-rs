# ShinkiEMU integration

The adapter is based on upstream [7ec662df](https://github.com/xmoezzz/ethornell-rs/tree/7ec662dfe3c7b134d5021cffb1dd7281e3cc5cf5). The host-driven frontend reuses the original runtime scheduler, CPU presenter, archive reader and audio system. It provides direct-root probing, a bounded frame handoff, host dialogs, cancellation and display configuration. Dropping the embedded frontend calls upstream stop_all before releasing its audio system.

The adapter shares the native root-completion check with HostRuntime. It continues pumping a returned root while child threads remain live. A child interpreter termination uses the upstream scheduler report. Bootstrap replacement remains distinct from game termination.

Compatibility changes for legacy window text, active display modes, scaled sprites, DSC/LZARI and native user files are kept independently of the ABI. The history below records earlier integration stages.

## Consolidated VM

The native adapter enables the VM's shinki-host feature. The browser adapter
uses the VM's web feature. Both reuse the upstream per-group dispatch tables,
Legacy163 text and window composition, display initialization and WaveMaster II
runtime. The integration keeps the embedded window callbacks, original child
thread completion rules and the 13-operand scaled sprite implementation.

## Replay record

The original adapter started at upstream `6550460beb2012781cdaffdf18da59780de422ef`.
Its integration merge `4671406df1ea61164862e2d1c7e139dac4dc5afb` incorporated
the previous base `b5de417e`; that commit is also the merge base of the
previous default and the adapter replay.

Directly replaying `d308520` conflicted in `.gitignore`, `Cargo.toml`,
`README.md`, `crates/ethornell-app/src/{host_dialog,lib,native_graph_sys92,snapshot,user_files,window}.rs`,
`crates/ethornell-audio/src/lib.rs`, `crates/ethornell-render/src/lib.rs` and
`crates/ethornell-vm/src/lib.rs`. That attempt was aborted. The manual replay
uses the already resolved adapter delta of `4671406` against its upstream
second parent (`cherry-pick -m 2`), preserving these five earlier commits
together with their integration resolutions:

- `d308520`: C ABI v3 adapter, offscreen rendering, host services, display
  localization, per-runtime fonts and session-owned audio shutdown.
- `dee3d09`: rename to `shinki-emu-ethornell-rs` and core build manifest.
- `f159d60`: pin the ShinkiEMU ABI/build helper.
- `24af94e`: accept Linux x64 GNU for the embedded adapter.
- `4671406`: adapt those hooks to upstream's shared compositor and renderer.

The manual replay conflicted only in `README.md`. The merge retains the
upstream Claims section, the adapter documentation, and the previous default
branch's description of desktop auto-detection, which the replay still
supports. Upstream VM, archive, native call and resource fixes from the new
base remain intact; the adapter adds no title whitelist. The upstream
`DEFAULT_GAME_ID = "Tayutama2TV"` fallback is unchanged upstream code.

The remaining commits replayed individually and cleanly:

- `b42f0b5`: retain upstream restart dispatch.
- `32f56dd`: adapt current native frontend APIs.
- `0ce023b`: retain display settings on restart.
- `3275052`: pass fixture display encoding in the runtime regression.
- `61e63d9`: carry detected display encoding.
- `700d9ba`: Apple core integration and static query registration.
- `f8362be`: relocatable Mach-O install identities.

Save and configuration paths retain the upstream behavior; this replay adds
no managed save root or title-specific configuration.


# Native display localization

The Shinki ABI exposes three per-game fields:

- `text_encoding`: `cp932` (default) or `gbk`, applied only at native graph-text presentation boundaries through the existing VM graph-text decoding option.
- `font_path`: game-root-relative font file, empty by default to retain existing font selection. Declared with `CONFIG_FLAG_FILE_PATH | CONFIG_FLAG_GAME_RELATIVE`.
- `font_index`: zero-based SFNT/TTC face index, default `0`; a nonzero index requires an explicit font file. Declared as advanced with step `1`.

All fields carry Chinese labels, descriptions and groups (`语言`, `高级`); `text_encoding` choices are labelled `Shift-JIS（日文原版）` and `GBK（简体中文）`. The ABI v3 descriptor reports display name `ethornell-rs` and family name `Ethornell / BGI`.

The selected face is shared by GPU text rendering, CPU text composition, bitmap-text rasterization and glyph measurement. Missing files, invalid faces and missing required presentation glyphs fail explicitly instead of substituting a system font. Graph92 direct bitmap text uses the selected display encoding for byte-cell layout and glyph decoding.
Default CPU font discovery is lazy and owned by each runtime, replacing the process-global cache. The standalone native CLI's existing snapshot-font environment setting remains a default discovery input; an explicit ABI font overrides it. GPU default system-font discovery is unchanged.

Resource names, archive lookup/order, VM opcode decoding, internal string operations and choice/file targets keep their existing behavior. No archive decoder, protector runtime, Lua display hook or game-specific offset is added. Existing native archive and image readers continue to own standard resources, including BMP.

Public tests cover typed configuration/defaults, invalid font paths/faces, an original synthetic square-glyph SFNT fixture, selected-font CPU measurement/rasterization/coverage and GBK double-byte cells. Existing VM tests exercise GBK display decoding while preserving CP932 resource names and raw memory. These tests do not execute commercial games or protected binaries.

The HD external private-container consumer and additional archive ownership, and Sakura's protected private-resource consumer, remain separate conversion prerequisites. These display options do not establish complete localization support for either installation.

# Shinki adapter package

`crates/shinki-emu-ethornell-rs` is the ShinkiEMU C ABI v3 adapter: package
`shinki-emu-ethornell-rs`, library `shinki_emu_ethornell_rs`, plugin id
`ethornell-rs`. The ABI and build helper are pinned to
`Project-Shinkirou/ShinkiEMU-CoreKit@58d00070ebe02030de1cde9e3d91abd696201067`.
The build script records the target and license inputs in `core-build.json`;
the fork's Cargo workflow builds and tests the adapter.

The windowless frontend in `ethornell-app` handles typed host dialogs and game-local font discovery. The audio runtime is unchanged from upstream.

The adapter accepts both macOS architectures and the iOS device/simulator triples. Its `rlib` exposes the Rust-path `QUERY` for static registration without an unmangled export; `diagnostic-bridge` enables the dynamic `shinki_emu_query` symbol for the `cdylib`. License inputs stay in `core-build.json`.

On Android ARM64 and x86-64, the product builds a dynamic adapter with the
host-driven `Embedded` frontend. It uses the same key mapping and game icon
loader as the other native targets without linking the desktop window backend.
On activation, `shinki.emu.android_context` v1 binds the host's process JavaVM
and Application global reference to the core's `ndk-context` before core
initialization. Kira audio retains CPAL/Oboe and the adapter selects the shared
NDK C++ runtime independently of the product wrapper.

The adapter probe checks the candidate directory's own `system.arc` for a
readable `ipl._bp`. The archive name is matched case-insensitively so the
scanner can reject a library folder and still recognize its child game roots.
Runtime archive discovery remains recursive.

# License text

The adapter and its first-party engine library dependencies inherit the
upstream root `[workspace.package]` license declaration, `MPL-2.0`. The fork
ships the [canonical license text](LICENSE-MPL-2.0), which upstream does not
include. This does not change the [separate MPEG-1/2 decoder terms](crates/na_mpeg2_decoder/NOTICE.md).

## Experimental CoreKit v4

The Shinki adapter adds a browser target under crates/shinki-emu-ethornell-rs/web. It delegates engine execution to upstream ethornell-web, uses the cooperative pump, explicit pause and CPU leases, and ships its own browser binding. The original VM and native save format are unchanged.

The browser binding also negotiates CoreKit v4's optional patch transform
extension in an isolated worker. The native adapter's patch_transform.rs is
compiled unchanged for both targets. The browser descriptor maps patch font
and encoding settings to the existing upstream browser inputs.
