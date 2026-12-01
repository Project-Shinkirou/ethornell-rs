# MPEG-1/2 decoder notices

The package includes project code under MPL-2.0 and Rust adaptations of
FFmpeg code under LGPL-2.1-or-later. See `LICENSE-MPL-2.0` and
`LICENSE-LGPL-2.1`.

The FFmpeg-derived material includes the Simple IDCT (`src/video/idct.rs`),
MPEG-1/2 tables and VLC code (`src/video/tables.rs`, `src/video/vlctables.rs`,
`src/video/vlc.rs`), and edge emulation (`src/video/videodsp.rs`). The
corresponding upstream notices are in FFmpeg's `libavcodec` sources:

- `simple_idct_template.c`: Copyright (c) 2001 Michael Niedermayer <michaelni@gmx.at>.
  Based upon some commented-out C code from mpeg2dec (`idct_mmx.c`, written by
  Aaron Holtzman <aholtzma@ess.engr.uvic.ca>).
- `mpeg12.c`, `mpeg12data.c`, and `mpeg12dec.c`: Copyright (c) 2000, 2001
  Fabrice Bellard; Copyright (c) 2002-2004 and 2002-2013 Michael Niedermayer
  <michaelni@gmx.at>.
- `vlc.c`: Copyright (c) 2000, 2001 Fabrice Bellard; Copyright (c) 2002-2004
  Michael Niedermayer <michaelni@gmx.at>; Copyright (c) 2010 Loren Merritt.
- `videodsp_template.c`: Copyright (c) 2002-2012 Michael Niedermayer;
  Copyright (C) 2012 Ronald S. Bultje.

Upstream reference: https://github.com/FFmpeg/FFmpeg/tree/n7.1.1/libavcodec

## Corresponding source and Linux x86-64 relinking

The standalone Ethornell core links this decoder into its shared library.
The corresponding source, including the rest of the core and its locked
build inputs, is in the [Ethornell producer repository](https://github.com/Project-Shinkirou/ethornell-rs)
at the Producer commit linked from the release and recorded as
`identity.adapter.commit` in the package's `core.json`. Check out that exact
commit and make your decoder changes under `crates/na_mpeg2_decoder`.
You may modify the core for your own use and reverse engineer it to debug
those modifications under LGPL 2.1, section 6.

On Linux x86-64, use the Rust toolchain pinned in `rust-toolchain.toml`,
a C toolchain, CMake, Java, `pkg-config`, and the ALSA, Wayland, and
xkbcommon development packages. From the checkout root, run:

```sh
build_dir=$(mktemp -d)
mkdir "$build_dir/tmp"
export CARGO_TARGET_DIR="$build_dir/target"
export SHINKI_EMU_WORK_ROOT="$build_dir/native"
export TMPDIR="$build_dir/tmp"
cargo build --manifest-path crates/shinki-emu-ethornell-rs/Cargo.toml \
  --locked --release --lib -p shinki-emu-ethornell-rs \
  --no-default-features --features diagnostic-bridge \
  --target x86_64-unknown-linux-gnu
```

The rebuilt core is at
`$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/libshinki_emu_ethornell_rs.so`.
Keep it separate from the original release ZIP, whose manifest and receipt
hashes identify the original bytes.
