"""Compare outputs from two successful, unchanged plant_life_world runs."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys


def compare(stock, linked, stock_log, linked_log):
    roots = [Path(stock).resolve(), Path(linked).resolve()]
    test = Path("apple/tool/tests/plant_life_world.rs")
    expected = (Path(os.environ["RUST_TREE"]) / test).read_bytes()
    for root, log in zip(roots, [stock_log, linked_log]):
        if (root / test).read_bytes() != expected:
            raise ValueError("simulator test differs from Rust")
        text = Path(log).read_text()
        if "plant_life_builds_embedded_hud_with_metal_world_and_hello_links_zero_world" not in text or not re.search(
            r"^test result: ok\. 1 passed; 0 failed; 0 ignored;", text, re.M
        ):
            raise ValueError("missing successful simulator test")
    result = dict(exact3_pin=os.environ["EXACT3_PIN"],
                  compiler_pin=os.environ["K_PIN"],
                  test_sha256=hashlib.sha256(expected).hexdigest(),
                  bun=subprocess.check_output(["bun", "--version"], text=True).strip(),
                  command="cargo test --offline --locked -p exact-apple-tool --test plant_life_world -- --test-threads=1 --ignored")
    for app in ("plant-life", "hello"):
        dirs = [r / "target/skelios" / ("simulator-" + app + "-core-release") for r in roots]
        files = ["Links.h", "Links.swift", "Scene.h", "Bridge.h"]
        if app == "plant-life":
            files += ["world-table/" + name for name in (
                "lib.rs", "Cargo.lock", "world-0.assets", "world-0.shaders",
                "world-0.meta.json", "Cargo.toml")]
            files += ["Hello.app/haptics/plant.ahap", "Hello.app/haptics/harvest.ahap"]
        hashes = {}
        for name in files:
            pair = [(d / name).read_bytes() for d in dirs]
            if name == "world-table/Cargo.toml":
                pair = [s.replace(bytes(r), b"$TREE") for s, r in zip(pair, roots)]
            if pair[0] != pair[1]:
                raise ValueError("different " + app + " " + name)
            hashes[name] = hashlib.sha256(pair[0]).hexdigest()
        programs = [d / "Hello.app/Hello" for d in dirs]
        libs = [subprocess.check_output(["xcrun", "otool", "-L", p]).splitlines()[1:] for p in programs]
        if not libs[0] or libs[0] != libs[1]:
            raise ValueError("different libraries in " + app)
        item = result[app] = dict(matched_sha256=hashes, libraries=len(libs[0]),
                                  identical_executables=programs[0].read_bytes() == programs[1].read_bytes(),
                                  identical_symbol_lists=(dirs[0]/"symbols.txt").read_bytes() == (dirs[1]/"symbols.txt").read_bytes())
        if app == "plant-life":
            symbols = [sorted(subprocess.check_output(["xcrun", "nm", "-gUj",
                       d / "world-table-isolated.o"], text=True).splitlines()) for d in dirs]
            if not symbols[0] or symbols[0] != symbols[1]:
                raise ValueError("different world exports")
            item["exports"] = symbols[0]
    return result


def repeat():
    work = Path(os.environ["TMPDIR"])
    linked = work.parent / ("linked-" + work.name) / work.name
    stock = work / "stock"
    source = Path(os.environ["RUST_TREE"])
    if not (linked / "plant.json").exists():
        raise ValueError("run the linked integration check first")
    if not stock.exists():
        shutil.copytree(source, stock, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
        subprocess.run(["git", "init", "-q"], cwd=stock, check=True)
    for name in ("world.rs", "world_target.rs", "world_audit.rs"):
        rel = Path("apple/tool/src/build") / name
        if (source / rel).read_bytes() != (stock / rel).read_bytes():
            raise ValueError("modified stock source " + name)
    env = dict(os.environ, CARGO_TARGET_DIR=str(work / "stock-target"),
               CARGO_PROFILE_DEV_DEBUG="0", CARGO_NET_OFFLINE="true")
    for key in ("CARGO_PROFILE_RELEASE_LTO", "CARGO_PROFILE_RELEASE_PANIC", "CARGO_MANIFEST_DIR"):
        env.pop(key, None)
    log = work / "stock-plant.log"
    with log.open("w") as f:
        subprocess.run(["cargo", "test", "--offline", "--locked", "-p", "exact-apple-tool",
                        "--test", "plant_life_world", "--", "--test-threads=1", "--ignored"],
                       cwd=stock, env=env, stdout=f, stderr=subprocess.STDOUT, check=True)
    return compare(stock, linked / "tree", log, linked / "plant.log")


if __name__ == "__main__":
    result = compare(*sys.argv[1:]) if len(sys.argv) > 1 else repeat()
    print(json.dumps(result, indent=2))
