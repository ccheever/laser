"""Exercise the unmodified test executables with the oracle expressions disabled."""
import re
from pathlib import Path

def suite(g, manifest, label, env=None):
    log = g.run(["cargo", "test", "--offline", "--locked", "--release",
                 "--manifest-path", manifest, "-p", "exact-gpu-vulkan", "--",
                 "--test-threads=1"], label, env=env)
    tests = sorted(re.findall(r"^test (.+?) \.\.\. ok$", log, re.M))
    assert tests and len(tests) == sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
    return tests

def compare(g, stage, s, bindings, expected):
    stock = suite(g, g.rust / "gpu/Cargo.toml", "stock")
    manifest = stage(False)
    tests = manifest.parent / "vulkan/tests"
    for name in ["admission.rs", "support/processor_tests.rs"]:
        assert (tests / name).read_bytes() == (g.rust / "gpu/vulkan/tests" / name).read_bytes()
    module = tests / "support/processor.rs"
    source = module.read_text()
    assert "fn original_" not in source and "fn held_to(" not in source
    # Preserve cfg and crate layout. The adapter sees the compiler's generated
    # bindings, without a copy of the original numeric implementations.
    g.run(["rustc","--edition=2024","-O","--crate-type=rlib","--crate-name","bridge",
           bindings,"-L",f"native={s}","-lstatic=observations","-o",s/"libadapter.rlib"],"adapter-binding")
    env = {"RUSTFLAGS":f'--extern bridge={s}/libadapter.rlib --check-cfg=cfg(harvest)'}
    actual = suite(g, manifest, "adapter", env)
    assert actual == stock
    cases = [t for t in actual if t.startswith("processor_tests::")]
    assert cases == sorted(expected)
    return dict(stock=len(stock), adapter=len(actual), processor=len(cases),
                tests=actual, dependent="No library edge to private test support. Linux gpu-census belongs to the root overlay.")
