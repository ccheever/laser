"""Separate offline replay of the hourly fixture with a local Chromium."""
import hashlib, json, os, shutil, subprocess, tempfile
from pathlib import Path

root = Path.cwd()
rust = Path(os.environ["RUST_TREE"]).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest = target/"exact3-proofs"/"painted"
playwright = Path(os.environ["PLAYWRIGHT_CORE"]).resolve(strict=True)
version = json.loads((playwright/"package.json").read_text())["version"]
assert version == json.loads((rust/"package.json").read_text())["devDependencies"]["playwright-core"]
report = json.loads((dest/"evidence.json").read_text())
assert report["compiler_pin"] == os.environ["K_PIN"]
assert report["sha256"] == hashlib.sha256((dest/"painted.lsrk").read_bytes()).hexdigest()
proof = dict(compiler=report["compiler"], sha256=report["sha256"], rust_pin=report["rust_pin"],
             playwright_core=version, bun=subprocess.check_output(["bun", "--version"], text=True).strip())
env = dict(os.environ, LANE_ABI=str(dest/"painted.rs"), PAINT_ORACLE=str(root/"oracle"),
           EXACT_ORACLE=str(root/"oracle"), TMPDIR=str(dest), BUN_CONFIG_NO_INSTALL="1")
# The original test compares scene and DOM directly. The second test
# lends the same applied snapshot to painted and records its entire Read.
probe = r'''mod support;
#[test]
fn bordered_projection() {
    let runner = support::source(support::BORDERED);
    let read = exact_painted::read(runner.snapshot()).unwrap();
    assert!(!read.display.is_empty());
    std::fs::write(std::env::var_os("PROJECTION").unwrap(),
        format!("{read:?}\n{}\n{}", read.display_text(), read.accessibility_text())).unwrap();
}
'''
cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-painted",
       "--test", "browser", "--test", "browser_projection", "--",
       "--include-ignored", "--nocapture", "--test-threads=1"]
proof["command"] = cmd
with tempfile.TemporaryDirectory(dir=target) as tmp:
    clone = Path(tmp)/"reference"
    shutil.copytree(rust, clone, ignore=shutil.ignore_patterns(".git", "target", "node_modules"))
    (clone/"node_modules").mkdir()
    (clone/"node_modules/playwright-core").symlink_to(playwright, target_is_directory=True)
    crate = clone/"painted"
    (crate/"tests/browser_projection.rs").write_text(probe)
    for mode in ["stock", "overlay"]:
        if mode == "overlay":
            source = crate/"src/lib.rs"
            prefix = source.read_text().split("fn accessible(")[0].replace("#![forbid(unsafe_code)]", "")
            source.write_text(prefix + Path("oracle/adapter/read.rs").read_text())
            (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='
                +str(dest)+'");println!("cargo:rustc-link-lib=static=painted");}')
        output = dest/(mode+".projection")
        output.unlink(missing_ok=True)
        p = subprocess.run(cmd, cwd=clone, env=dict(env, PROJECTION=str(output)), text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (dest/(mode+"-browser.log")).write_text(p.stdout)
        assert not p.returncode and p.stdout.count("test result: ok. 1 passed") == 2, p.stdout[-2500:]
        proof[mode] = dict(passed=2, bytes=output.stat().st_size,
                           projection_sha256=hashlib.sha256(output.read_bytes()).hexdigest())
        print(mode, proof[mode], flush=True)
    assert proof["stock"] == proof["overlay"]
(dest/"browser.json").write_text(json.dumps(proof,indent=2)+"\n")
