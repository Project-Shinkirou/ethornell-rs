# SPDX-License-Identifier: MPL-2.0
"""Synthetic system.arc for the Manager Web lifecycle test. No game assets."""

import io
import math
from struct import pack
import wave


def archive(payload: bytes) -> bytes:
    # Same single-entry layout as probe_root_tests::archive_with_entry.
    return b"PackFile    " + pack("<I16sII8x", 1, b"ipl._bp", 0, len(payload)) + payload


def probe_only() -> bytes:
    """Negative control. No script handles the default WM_CLOSE event."""
    return archive(b"12345")


def lifecycle() -> bytes:
    """Write a real BGI.gdb and yield until the host requests close."""
    # HostRuntime::request_close permits immediate close in nonzero mode.
    # The yield loop follows the parent thread in host_runtime.rs tests.
    return archive(
        bytes.fromhex(
            "02 01 00 00 00 80 68 "  # SetNativeCloseMode(1)
            "80 81 "  # SaveGlobalUserData
            "80 5f 06 fe ff 14"  # yield, push relative -2, jump
        )
    )


def audible_lifecycle() -> bytes:
    """Play a generated 500 Hz mono tone through LoadSe and PlaySe."""
    output = io.BytesIO()
    with wave.open(output, "wb") as wav:
        wav.setparams((1, 2, 48000, 0, "NONE", ""))
        period = b"".join(pack("<h", round(8000 * math.sin(2 * math.pi * i / 96)))
                          for i in range(96))
        wav.writeframes(period * 1500)
    tone = output.getvalue()

    def integer(value):
        return pack("<Bi", 2, value)

    script = lifecycle()[48:]  # strip the single-entry archive header
    start, save_and_yield = script[:7], script[7:]
    names = b"system.arc\0tone.wav\0"
    play = integer(0) + integer(128) + integer(64) + b"\xa0\x24"
    tail = b"\xa0\x20" + play + save_and_yield
    # Push literal offsets relative to each 3-byte instruction.
    refs = pack("<BhBh", 5, 6 + len(tail), 5, 3 + len(tail) + names.index(b"tone.wav"))
    code = start + integer(0) + refs + tail + names
    return (b"PackFile    " + pack("<I", 2)
            + pack("<16sII8x", b"ipl._bp", 0, len(code))
            + pack("<16sII8x", b"tone.wav", len(code), len(tone))
            + code + tone)
