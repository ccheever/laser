"""Harvest actual build invocations, then replay every input document in K."""
import json
import re
import struct
from pathlib import Path

from group_runner import evidence, laser, oracle, repo, run, rust, rustc, target, work

syntax = repo / "vendor/syntax"


def build_harness():
    tests = rust / "contract/cli/tests/it/account_cli.rs"
    source = tests.read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(\)", source)
    assert len(names) == 7
    source = source.replace('#[test]', '').replace('.output()', '.observe()')
    source = source.replace('env!("CARGO_BIN_EXE_contract")', 'std::env::var_os("ACCOUNT_BIN").unwrap()')
    source = source.replace('include_str!("../../../tests/', 'include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/')
    source = re.sub(r'(include_str!\(concat!.*)\);', r'\1));', source)
    assert source.count(".observe()") == source.count('var_os("ACCOUNT_BIN")') == 7
    # Keep every original assertion. Only the scratch observer sees the argv.
    main = "".join(f'println!("case {n}"); {n}();\n' for n in names)
    (work / "account.rs").write_text(source + (oracle / "account.rs").read_text() + "\nfn main(){\n" + main + "}\n")
    rustc("account", "account", deps=("serde_json", "exact_plan"))
    return names


def observe(binary, label, names):
    output = run(2, label, ["./account"], ACCOUNT_BIN=str(binary))
    calls = {}
    for line in output.splitlines():
        if not line or line.startswith("not executed: the build's TypeScript driver lookup found none:"):
            continue
        if line.startswith("case "):
            name = line[5:]
            calls[name] = []
        else:
            calls[name].append(json.loads(line))
    assert list(calls) == names and all(calls.values())
    rows = [r for case in calls.values() for r in case]
    assert len(rows) == 11 and {("--dev" in r["argv"]) for r in rows if r["ts"]} == {True, False}
    step = evidence["rungs"]["2"][-1]
    step.update(cases=list(calls), invocations=len(rows), driver_missing=sum(r["driver_missing"] for r in rows),
                successful_builds=sum(r["exit"] == 0 for r in rows))
    return calls


def lex_join():
    production = repo.parent / "vendor/contract/syntax"
    base = repo.parent / "vendor/base"
    parts = []
    paths = [base / (n+".lsrk") for n in ("fields", "text", "radix", "number")]
    paths.append(production / "shared.lsrk")
    paths.extend(production / "lex" / f for f in (syntax / "lex/sources.txt").read_text().split())
    for path in paths:
        body = path.read_text()
        if path.name == "fields.lsrk":
            body = body.replace("pub record ", "record ")
        if path.name == "number.lsrk":
            header, body = body.split("\n", 1)
            assert header == 'from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(re.sub(r"^\t+", lambda m: "  "*len(m[0]), body, flags=re.M))
    return "\n".join(parts)


def replay_documents(calls, replay):
    docs = [(case, field, row[field]) for case, rows in calls.items() for row in rows
            for field in ("source", "watch") if row[field] is not None]
    # JSON's non-ASCII spelling is valid inside a Rust UTF-8 string.
    (work / "account_sources.rs").write_text(json.dumps([s for _, _, s in docs], ensure_ascii=False))
    vectors = (syntax / "oracle/vectors.rs").read_text()
    defs = vectors[:vectors.index("fn collect(")] + vectors[vectors.index("fn push("):vectors.index("fn main()")]
    (work / "account_vectors.rs").write_text(defs + (oracle / "account_vectors.rs").read_text())
    rustc("account_vectors", "account_vectors", deps=("contract_syntax",))
    raw = run(2, "account_vectors", ["./account_vectors"])
    blobs = [bytes.fromhex(line) for line in raw.splitlines()]
    assert len(blobs) == len(docs)
    tests = []
    for i, (blob, (case, field, src)) in enumerate(zip(blobs, docs)):
        n, nt, ne, nb = struct.unpack_from("<4I", blob, 16)
        assert 5*n <= 4096 and 11*nt <= 8192 and ne <= 20 and nb <= 4096
        assert blob[32:32+len(src.encode())] == src.encode()
        literal = "".join(f"\\x{x:02x}" for x in blob)
        tests.append(f'pub fn test_cli_account_{i}_{field}_{case}() -> bool:\n  facets fuel\n  return cs_verify_vector(b"{literal}")\n')
    evidence["rungs"]["2"][-1].update(documents=len(docs))
    assert raw == (oracle / "account.tokens").read_text(), "Rust account tokens changed"
    # Notebook exceeds the upstream replay's fixed raw token buffer.
    verify = (syntax / "oracle/replay.lsrk").read_text()
    verify = verify.replace("u32, 4096", "u32, 8192").replace("u32, 1720", "u32, 4096").replace("u8, 2048", "u8, 4096")
    entry = "accounts_test.lsrk"
    (work / entry).write_text(lex_join() + "\n" + verify + "\n".join(tests))
    replay("accounts")
    exports = re.findall(r"^pub fn (test_cli_\w+)\(", "\n".join(tests), re.M)
    args = [arg for test in exports for arg in ("--wasm-export", "laser_" + test)]
    run(1, "build_accounts", [laser, "build", entry, "--release", "--lean", "--target=wasm32",
                              "--wasm-ld-arg", "-zstack-size=1048576", *args, "-o", "accounts.wasm"])
    out = run(2, "wasm_accounts", ["node", repo.parent/"shared/oracle/wasm.js", "accounts.wasm", *exports])
    assert out.splitlines() == exports and len(exports) == len(docs)
    evidence["rungs"]["2"][-1].update(passed=len(exports), tests=len(exports), target="wasm32")


def check(replay):
    names = build_harness()
    artifacts = [json.loads(x) for x in (work / "cargo.log").read_text().splitlines() if x.startswith("{")]
    binary, = [a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"] == "contract"]
    calls = observe(binary, "account_stock", names)
    (work / "account.json").write_text(json.dumps(calls, indent=2, ensure_ascii=False)+"\n")
    expected = json.loads((oracle / "account.json").read_text())
    for case, rows in calls.items():
        for r, old in zip(rows, expected[case]):
            if r["ts"] and not r["driver_missing"] and old["driver_missing"]:
                # Successful native builds were checked by the original export assertions.
                assert all(r[k] == old[k] for k in ("source", "manifest", "watch", "ts", "argv"))
                assert r["exit"] == 0 and r["published"]
            else:
                assert r == old, (case, r, old)
    assert list(expected) == names and all(len(expected[k]) == len(calls[k]) for k in names)
    replay_documents(calls, replay)
    stats = run(2, "account_grants", ["./app_cases", "accounts"])
    counts = {k:int(v) for k,v in re.findall(r"(\w+) (\d+)", stats)}
    assert counts["builds"] == sum(map(len, calls.values())) and counts["lookups"] > 0
    assert counts["documents"] == len((oracle / "account.tokens").read_text().splitlines())
    evidence["rungs"]["2"][-1].update(counts)
    return calls


def compare_adapter(calls):
    binary = target / "contract-check/tree/target/debug/contract"
    assert observe(binary, "account_adapter", list(calls)) == calls
