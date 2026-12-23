# SPDX-License-Identifier: MPL-2.0
"""Package a wasm-bindgen build and exercise the pinned Manager Worker offline."""

import argparse
import hashlib
import http.server
import json
import shutil
import subprocess
import sys
import tempfile
import threading
from functools import partial
from pathlib import Path
from zipfile import ZipFile

from playwright.sync_api import sync_playwright
from lifecycle_fixture import audible_lifecycle, lifecycle, probe_only


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("manager", type=Path, help="Manager checkout")
    parser.add_argument("pkg", type=Path, help="wasm-bindgen output")
    parser.add_argument("font", type=Path, help="local test font")
    parser.add_argument("output", type=Path)
    parser.add_argument("--release-target", help="stage and test the final standalone asset")
    args = parser.parse_args()
    tests = Path(__file__).resolve().parent
    manager = args.manager.resolve() / "Platforms/Web"
    sys.path.insert(0, str(manager))
    import web

    args.output.mkdir(parents=True, exist_ok=True)
    entry = web.package_core(
        tests.parents[3], tests.parent / "web.json", args.pkg, args.output,
        "http://127.0.0.1",
    )
    archive = args.output / "v2/ethornell-rs-web.zip"
    assert hashlib.sha256(archive.read_bytes()).hexdigest() == entry["sha256"]
    print(archive, entry["sha256"])
    if args.release_target:
        repo = tests.parents[3]
        sys.path.insert(0, str(repo / "target/CoreKit/tools/core-ci"))
        from stage_web import stage

        staged = args.output / "staged"
        commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
        stage(repo, "https://github.com/Project-Shinkirou/ethornell-rs", commit,
              "ethornell-rs", args.release_target, archive, staged,
              attribution=Path(".shinki/release-attribution.json"))
        archive, = staged.glob("*.zip")
        print(archive, hashlib.sha256(archive.read_bytes()).hexdigest())
    with tempfile.TemporaryDirectory() as tmp:
        site = Path(tmp)
        with ZipFile(archive) as z:
            manifest = json.loads(z.read("core.json"))
            for item in manifest["files"]:
                assert hashlib.sha256(z.read(item["path"])).hexdigest() == item["sha256"]
            for name in ("bindings.js", "adapter.js", "shinki_emu_core.wasm"):
                (site / name).write_bytes(z.read(name))
        for name in ("worker.js", "gpu.js", "core-loader.js"):
            shutil.copyfile(manager / name, site / name)
        shutil.copyfile(args.font, site / "font.ttf")
        (site / "index.html").write_text("<!doctype html>")
        (site / "probe.arc").write_bytes(probe_only())
        (site / "lifecycle.arc").write_bytes(lifecycle())
        (site / "tone.arc").write_bytes(audible_lifecycle())
        handler = partial(http.server.SimpleHTTPRequestHandler, directory=tmp)
        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
            threading.Thread(target=server.serve_forever, daemon=True).start()
            try:
                with sync_playwright() as pw:
                    browser = pw.chromium.launch(
                        channel="chrome", args=["--enable-unsafe-swiftshader", "--disable-audio-output"]
                    )
                    page = browser.new_page()
                    origin = f"http://127.0.0.1:{server.server_port}/"
                    page.route("**/*", lambda r: r.continue_()
                               if r.request.url.startswith(origin) else r.abort())
                    page.goto(origin)
                    print(browser.version, page.evaluate((tests / "worker.js").read_text()))
                    browser.close()
            finally:
                server.shutdown()


if __name__ == "__main__":
    main()
