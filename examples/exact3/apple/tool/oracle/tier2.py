"""Run the opt-in app build in an existing joined checkout. No simulator launch."""
import hashlib
import json
import os
from pathlib import Path
from adapter import overlay

joined = overlay.work / "joined"
products = overlay.work / "tier-products"
case = "selection::tests::tier2::auto_promoted_tier2_builds_without_stress_lab"
flags = ["--exact", "--ignored", case]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def evidence():
    src = Path("apple/tool/src/tier2_selection_tests.rs")
    original = Path(os.environ["RUST_TREE"]) / src
    assert original.read_bytes() == (overlay.tree / src).read_bytes()
    active = [line.split()[1] for line in (joined / "tool.log").read_text().splitlines()
              if line.startswith("test selection::tests::tier2::") and line.endswith(" ... ok")]
    assert len(set(active)) + 1 == original.read_text().count("#[test]")
    output = (joined / "tier-app.log").read_text()
    assert f"test {case} ... ok" in output and "test result: ok. 1 passed; 0 failed" in output
    binary, = products.glob("*/Hello.app/Hello")
    image = binary.read_bytes()
    assert b"GlyphTextView" in image and b"Tier2StressLabView" not in image
    return dict(compiler=os.environ["K_PIN"], source_sha256=digest(original),
                archive_sha256=digest(joined / "libat.a"), active=active,
                command="cargo test --offline --locked -p exact-apple-tool --lib -- --test-threads=1 " + " ".join(flags),
                ignored_explicitly_passed=1, binary_bytes=len(image),
                glyph_text_view=True, stress_lab_view=False, simulator_launched=False)


if __name__ == "__main__":
    os.environ.update(AT_WORK=str(joined), EXACT_HOURLY_PRODUCTS=str(products))
    result = overlay.test("exact-apple-tool", flags, "joined/tier-app.log")
    if result["exit"]:
        raise SystemExit(result)
    print(json.dumps(evidence(), indent=2))
