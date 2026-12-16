"""Only replace rows in a scratch copy. Keep the reference suites byte-identical."""
import re
import shutil
from pathlib import Path


def overlay(tree, d):
    root = d / "workspace"
    root.mkdir(exist_ok=True)
    for path in tree.iterdir():
        if path.name in {"target", ".git", "store"}:
            continue
        dest = root / path.name
        if not dest.exists() and not dest.is_symlink():
            if path.is_file():
                shutil.copyfile(path, dest)
            else:
                dest.symlink_to(path, target_is_directory=True)
    store = root / "store"
    for package in ["web", "web-host"]:
        shutil.copytree(tree/"store"/package, store/package, dirs_exist_ok=True)
    for path in (tree / "store").iterdir():
        dest = store / path.name
        if not dest.exists():
            dest.symlink_to(path, target_is_directory=path.is_dir())
    src = store/"web/src"
    shutil.copyfile("oracle/adapter/rows.rs", src/"rows.rs")
    shutil.copyfile("oracle/adapter/build.rs", src.parent/"build.rs")
    with (src / "lib.rs").open("a") as out:
        out.write('\n#[allow(unsafe_code, dead_code)]\nmod k { include!(env!("ROW_BINDINGS")); }\n')
    for package in ["web", "web-host"]:
        for path in (tree/"store"/package).rglob("*.rs"):
            rel = path.relative_to(tree)
            if str(rel) not in ["store/web/src/rows.rs", "store/web/src/lib.rs"]:
                assert path.read_bytes() == (root/rel).read_bytes(), rel
    return root


def integrated(tree, d, run, env):
    env.update(ROW_LIB=str(d), ROW_BINDINGS=str(d/"rows.rs"))
    root = overlay(tree, d)
    args = ["cargo", "test", "--offline", "--locked", "--release", "-p", "exact-store-web", "-p", "exact-store-web-host"]
    log = run("rung3", *args, "--", "--test-threads=2", cwd=root)
    (d / "integration.log").write_text(log)
    results = re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored", log)
    assert len(results) == 4 and all(int(n) for n, _ in results[:3]), results
    targets = {name: dict(passed=int(n), ignored=int(i))
               for name, (n, i) in zip(["store", "allocations", "web_host", "docs"], results)}
    hourly = run("rung3", *args, "--", "--ignored", "--exact", "checks::replay_law::hourly_replay_stage_table", cwd=root)
    (d / "hourly.log").write_text(hourly)
    cases = re.findall(r"test (checks::(?:rows|replay_law)::\w+) \.\.\. ok", log + hourly)
    expected = []
    for suite in ["rows", "replay_law"]:
        text = (tree/f"store/web/tests/checks/{suite}.rs").read_text()
        expected.extend(f"checks::{suite}::{name}" for name in re.findall(r"#\[test\]\s+(?:#\[ignore.*\]\s+)?fn (\w+)", text))
    assert sorted(cases) == sorted(expected) and cases, cases
    print("Integrated", targets, len(cases), "group cases", flush=True)
    return dict(targets=targets, cases=sorted(cases))


def controls(d, run, env):
    import subprocess as sp
    # Mutate generated Rust in scratch only. Avoid a non-advancing
    # successful cursor by using the ABI's actual exhaustion result.
    text = (d/"rows.rs").read_text()
    entries = re.findall(r"^pub fn (sw_rows_\w+)\(", text, re.M)
    adapter = Path("oracle/adapter/rows.rs").read_text()
    assert set(entries) == set(re.findall(r"k::(sw_rows_\w+)\(", adapter))
    result = []
    for entry in [None] + entries:
        binding = d / "control.rs"
        source = text
        if entry:
            value = "u32::MAX" if entry in ["sw_rows_at", "sw_rows_next", "sw_rows_seek"] else "Default::default()"
            start = text.index("{", text.index("pub fn " + entry + "("))
            end = text.index("\n}", start)
            source = text[:start] + "{ Ok(" + value + ")" + text[end:]
        binding.write_text(source)
        env["ROW_BINDINGS"] = str(binding)
        exe = d / "control"
        run("rung3", "rustc", "--edition=2021", "--test", "oracle/adapter/control.rs",
            "-Lnative="+str(d), "-lstatic=rows", "-o", exe)
        if entry is None:
            assert "test agreement ... ok" in run("rung3", exe)
        else:
            p = sp.run([exe], capture_output=True, timeout=30)
            assert p.returncode and b"test agreement ... FAILED" in p.stdout, entry
            result.append(entry)
    print("Refused adapter bypasses", len(result), flush=True)
    env["ROW_BINDINGS"] = str(d/"rows.rs")
    return result


def answers(log):
    # The ignored table also prints timings. Keep all deterministic lines,
    # including work counts, refused laws and measured live/peak bytes.
    return "\n".join(line for line in log.splitlines()
                     if re.match(r"^(?:test checks::(?:rows|replay_law)::|ordering |replay |commits )", line)
                     and not re.search(r"^replay \w+ ms[:,]", line)) + "\n"


def comparison(tree, d, run, env):
    args = ["cargo", "test", "--offline", "--locked", "--release", "-p", "exact-store-web",
            "--lib", "--", "--include-ignored", "--test-threads=1", "--nocapture",
            "checks::rows::", "checks::replay_law::"]
    stock = run("rung2", *args, cwd=tree)
    expected = answers(stock)
    (d / "stock.txt").write_text(expected)
    assert expected == Path("oracle/answers.txt").read_text()
    actual = run("rung3", *args, cwd=d/"workspace")
    got = answers(actual)
    (d / "actual.txt").write_text(got)
    if got != expected:
        from difflib import unified_diff
        raise AssertionError("\n".join(unified_diff(expected.splitlines(), got.splitlines())))
    n = len(re.findall(r"^test checks::", got, re.M))
    assert n and f"test result: ok. {n} passed" in stock and f"test result: ok. {n} passed" in actual
    return dict(cases=n, lines=len(got.splitlines()))
