# SPDX-License-Identifier: MPL-2.0
"""Synthetic system.arc for the Manager Web lifecycle test. No game assets."""

from struct import pack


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
