"""Collect actual calls, including dynamic fixtures and interpolation origins."""
import csv
from collections import Counter, defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import sys

here = Path(__file__).resolve().parent
tree = Path(os.environ["RUST_TREE"]).resolve()
work = Path("work")
src = work/"contract/syntax/src"


def setup():
    target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    def ignore(directory, names):
        return [n for n in names if n in (".git", "target") or (Path(directory)/n).resolve() == target]
    shutil.copytree(tree, work, symlinks=True, ignore=ignore)
    with (src/"lib.rs").open("a") as f:
        f.write((here/"capture.rs").read_text())
    for file, signature, op, origin in [
        ("lexer", "fn tokenize_with_raw(", "0", "origin"),
        ("parser/migration", "fn parsed_with_edits_mode(", "if normalize {1} else {2}",
         "crate::Span::at(1, 1, 1, source_id)"),
        ("fmt", "fn format(", "3", "crate::Span::point(1, 1)"),
        ("fmt_slate", "fn format_slate(", "4", "crate::Span::point(1, 1)"),
        ("migrate", "fn migrate(", "5", "crate::Span::point(1, 1)"),
        ("lex_raw", "fn scan_raw(", "6", "crate::Span::point(1, 1)"),
    ]:
        path = src/(file+".rs")
        body = path.read_text()
        assert body.count(signature) == 1
        at = body.index("{", body.index(signature)) + 1
        path.write_text(body[:at]+f"\n    crate::cases_capture({op}, src, {origin});"+body[at:])


def roster():
    owners = {}
    with (here.parent/"coverage.csv").open() as f:
        for row in csv.DictReader(f):
            path = row["rust_path"]
            files = [tree/path]
            if path.endswith("/it/main.rs"):
                files = [tree/path.replace("main.rs", mod+".rs") for mod in ("fmt","migrate")]
            for file in files:
                tests = re.findall(r"#\[test\]\s*fn (\w+)\(", file.read_text())
                assert tests, file
                for name in tests:
                    if "/it/" in str(file):
                        name = file.stem+"::"+name
                    if file.stem == "extent_tests":
                        name = "ast::extent_tests::"+name
                    if file.stem == "collections_tests":
                        name = "parser::collections::tests::"+name
                    assert name not in owners
                    owners[name] = path
    return owners


def split():
    owners = roster()
    by_test = defaultdict(Counter)
    sources = defaultdict(set)
    lex, queries = set(), set()
    with open("capture.bin", "rb") as f:
        while h := f.read(24):
            op,n,k,l,c,i = struct.unpack("<6I",h)
            test = f.read(n).decode()
            raw = f.read(k)
            assert len(raw)==k
            if test == "-":
                # These are the only unnamed workers of the selected tests.
                assert raw.startswith(b"component App\n  view\n") and k>65536
                which = "match" if b"match some(1)" in raw else "parse"
                test = "declaration_ranges_fit_the_existing_"+which+"_stack"
            if test not in owners:
                continue
            by_test[test][op] += 1
            sources[test].add((op,raw,l,c,i))
            if op in (0,6):
                lex.add((raw,l,c,i))
            else:
                queries.add((op,raw,l,c,i))
    assert owners.keys()==by_test.keys(), sorted(owners.keys()-by_test.keys())
    focus = set()
    for test, samples in sources.items():
        for op,raw,l,c,i in samples:
            if test.startswith("parser::collections::") and op==0:
                focus.add((0,raw,i))
            if test.startswith("ast::extent_tests::") and op==1:
                focus.add((1,raw,i))
    with open("focus.bin","wb") as f:
        for op,raw,i in sorted(focus):
            f.write(struct.pack("<3I",op,len(raw),i)+raw)
    rows = {}
    for test,counts in sorted(by_test.items()):
        rows[test] = dict(file=owners[test], calls=dict(sorted(counts.items())),
                          unique=len(sources[test]))
    Path("producers.json").write_text(json.dumps(rows,sort_keys=True,indent=2)+"\n")
    # Add valid combinations, empty input and neighboring malformed cases.
    seed = 0x1254
    for i in range(64):
        seed = (1664525*seed+1013904223) & 0xffffffff
        k = seed % 9
        expr = "("*k+str(i)+(k-(i%4==0))*")"
        s = f"component App\r\n  derive x = {expr}\r\n  view\r\n    text x\r\n".encode()
        queries.add((1,s,1,1,seed))
        lex.add((s,1,1,seed))
    for raw in (b"",b"\0",b"\r\n",b"bad\n"*21,b"\xef\xbb\xbf",b"component A\n  view\n"):
        queries.add((2,raw,1,1,0))
        lex.add((raw,1,1,0))
    with open("inputs.bin","wb") as f:
        for raw,l,c,i in sorted(lex):
            f.write(struct.pack("<4I",len(raw),l,c,i)+raw)
    with open("queries.bin","wb") as f:
        for op,raw,l,c,i in sorted(queries):
            f.write(struct.pack("<3I",op,len(raw),i)+raw)
    print(len(rows),"producers",len(lex),"lexer inputs",len(queries),"requests")


if __name__ == "__main__":
    {"setup":setup,"split":split}[sys.argv[1]]()
