"""Collect test-only observations without modifying a library or test file."""
from pathlib import Path
import hashlib
import json
import os
import re
import struct
import check as c

oracle = Path(__file__).parent
work = c.WORK


def generate(package):
    tests = package / "tests"
    text = (tests/"fields_1246.rs").read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(", text)
    files = dict(re.findall(r'let (\w+) =\s*fs::read_to_string\(\s*root.join\("([^"]+)"\)',text))
    assert len(names) == len(files) == 6
    # The example executes the original cases, recording primitive requests
    # and answers, including the actual words seen after each session turn.
    text = text.replace("#[test]", "").replace("mod wire;", "mod observed_wire;")
    text = text.replace("use wire::Mirror;", "use observed_wire::Mirror;")
    text = re.sub(r'(\w+)\.contains\(',r'source_has("\1", &\1, ',text)
    text = re.sub(r'(\w+)\.lines\(\).count\(\)',r'source_lines("\1", &\1)',text)
    text = text.replace("result.is_err(),", "{refusal(&delta, result.as_ref().unwrap_err().as_ref()); result.is_err()},")
    helper = (oracle/"capture.rs").read_text()
    main = "".join(f'println!("case\\t{n}"); {n}();\n' for n in names)
    # The fourth inline case reads the scene catalogue directly.
    fields = (package/"src/fields.rs").read_text()
    tokens = re.findall(r'exact_scene::field_(\w+)\("([^"]+)"\)\.unwrap\(\)',fields)
    flags = re.findall(r'exact_scene::flag::(FIELD[A-Z]+)',fields)
    assert tokens and flags
    for table, token in tokens:
        main += f'println!("scene\\t{table}\\t{token}\\t{{}}",exact_scene::field_{table}("{token}").unwrap());\n'
    for name in flags:
        main += f'println!("scene\\tflags\\t{name}\\t{{}}",exact_scene::flag::{name});\n'
    wire = (tests/"wire/mod.rs").read_text().replace("exact_android::fields::unpack_traits(", "crate::unpack(")
    examples = package/"examples"
    (examples/"observed_wire").mkdir(exist_ok=True)
    (examples/"observed_wire/mod.rs").write_text(wire)
    (examples/"capture.rs").write_text(text+helper+"\nfn main() {\n"+main+"}\n")
    return files


def capture(tree):
    files = generate(tree/"android/hybrid")
    output = c.run(["cargo","run","--jobs","1","--profile","test","--offline","--locked","-p",
                    "exact-android",*c.FEATURES,"--example","capture"], tree,
                   env=dict(os.environ,RUSTFLAGS=c.FLAGS))
    headers = [f"file\t{k}\t{path}\t{hashlib.sha256((tree/path).read_bytes()).hexdigest()}\n"
               for k,path in sorted(files.items())]
    actual = "".join(headers) + output
    (work/"observations.tsv").write_text(actual)
    assert actual == (oracle/"observations.tsv").read_text(), "test observations changed"


def checked_tests(name, *args):
    cmd = [c.LASER,"test",name,*args,"--native-timeout-ms","3600000","--json"]
    report = json.loads(c.run(cmd))
    assert report["ok"] and not report["entry_errors"] and not report["fuel_exhausted"]
    assert report["arms"] == ["native-o3","native-asan-ubsan","pilot"]
    entry, = report["entries"]
    assert entry["path"] == name and entry["status"] == "complete"
    assert report["passed"] == len(entry["tests"]) > 0
    assert all(t["status"] == "passed" for t in entry["tests"])
    return report


def replay():
    sources = []
    catalogue = []
    calls = []
    seen = {}
    unpack = bytearray()
    for line in (oracle/"observations.tsv").read_text().splitlines():
        tag, key, *args = line.split("\t")
        if tag == "file":
            path, digest = args
            data = (Path(os.environ["RUST_TREE"])/path).read_bytes()
            assert hashlib.sha256(data).hexdigest() == digest
            sources.append(c.literal(key.upper(),data))
        elif tag == "scene":
            token, want = args
            expr = f'ah_fields_code(table: AH_FIELD_{key.upper()}, token: b"{token}")'
            if key=="flags":
                expr = f"(1<<{expr})"
            catalogue.append(f"if {expr}!={int(want)}: return false")
        elif tag == "case":
            case = key
            seen[case] = 0
        else:
            seen[case] += 1
            if tag == "lines":
                calls.append(f"ah_fields_lines(AH_{key.upper()})!={int(args[0])}")
            elif tag == "contains":
                needle, result = args
                calls.append(f'ah_fields_contains(s: AH_{key.upper()}, needle: b"{needle}")!={result}')
            elif tag == "mirror":
                sources.append(c.literal("PARTIAL",bytes.fromhex(key)))
                node, mask = re.fullmatch(r"unknown partial node (\d+) arrived without MASK_GEOM \(mask=(0x\w+)\)",args[0]).groups()
                calls.append(f"not ah_fields_missing_geometry(delta: AH_PARTIAL, node: {node}, mask: {mask})")
            elif tag == "unpack":
                unpack.extend(struct.pack("<11I",*map(int,key.split())))
            else:
                raise ValueError(tag)
    assert len(seen)==6 and all(seen.values()) and unpack
    sources.append(c.literal("OBSERVED",unpack))
    tests = (oracle/"contracts.lsrk").read_text()
    tests = tests.replace("// SOURCE", "".join(sources))
    tests = tests.replace("// ASSERTIONS", "\n\t".join(f"if {call}: return false" for call in calls))
    assert catalogue
    tests += (oracle/"catalogue.lsrk").read_text().replace("// SCENE","\n\t".join(catalogue))
    (work/"contracts.lsrk").write_text(tests)
    report = checked_tests("contracts.lsrk", "--pilot-fuel","200000000")
    c.run([c.LASER,"build","contracts.lsrk","--release","--lean","--target=wasm32","-o","cases.wasm"])
    c.run(["node",str(oracle.parent.parent/"oracle/group.js"),"fields","all"])
    return dict(observations=seen,scene=len(catalogue),tests=report["passed"],wasm=True)
