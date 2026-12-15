"""Use only in a disposable APFS copy, after applying the game patches."""
from pathlib import Path
import shutil
import sys

game, libs = (Path(x).resolve() for x in sys.argv[1:])
bridge = game / "game-k"
bridge.mkdir()
(bridge / "Cargo.toml").write_text("""[package]
name = "game-k"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
modules = sorted(p.stem.split(".")[0] for p in libs.glob("*.verify.json"))
crates = ["core", "data"] if "digest" in modules or "game" in modules else []
if "shape" in modules:
    crates.append("spatial")
if "exm1" in modules:
    crates.append("music")
if "geometry" in modules or "game" in modules:
    crates.append("math")
if "game" in modules:
    crates.append("fixtures/drift")
with (bridge / "lib.rs").open("w") as out:
    if "game" in modules:
        print("pub use game as digest; pub use game as codec; pub use game as geometry;", file=out)
    for module in modules:
        shutil.copy(libs / module / (module + ".rs"), bridge)
        print(f"pub mod {module};", file=out)
        for arch, suffix in [("aarch64", "arm"), ("x86_64", "x86"), ("wasm32", "wasm")]:
            print(f'#[cfg(target_arch = "{arch}")]', file=out)
            print(f'#[link(name = "game_{module}_{suffix}", kind = "static")]', file=out)
            print('unsafe extern "C" {}', file=out)
for crate in crates:
    with (game / crate / "Cargo.toml").open("a") as out:
        rel = "../" * len(Path(crate).parts)
        print(f'\n[dependencies.game-k]\npath = "{rel}game-k"', file=out)
