"""Compose the group loan adapters against one archive, entirely in scratch."""
import difflib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

syntax = Path(__file__).resolve().parents[3]
work = Path.cwd()
assert work.is_relative_to(Path(os.environ["TMPDIR"]).resolve())
tree = Path(os.environ["RUST_TREE"]).resolve()
crate = Path("contract/syntax")
src = crate/"src"
stock = tree/src
dest = work/"work"/src
assert dest.is_dir() and not dest.is_symlink()
writers = {}


def tool(script, directory):
    subprocess.run([sys.executable, "-B", script], cwd=directory, check=True)


def amend(path, anchor, replacement):
    target = dest/path
    data = target.read_text()
    assert data.count(anchor) == 1, (path, anchor)
    target.write_text(data.replace(anchor, replacement))


def additions(old, new):
    before = old.splitlines(keepends=True)
    after = new.splitlines(keepends=True)
    for op, a, b, c, d in difflib.SequenceMatcher(None, before, after, autojunk=False).get_opcodes():
        if op == "equal":
            continue
        assert op == "insert", (op, before[a:b], after[c:d])
        yield before[a-1], "".join(after[c:d])


def install(name):
    path = syntax/name/"oracle/adapter"
    stage = work/"install"/name
    source = stage/"work"/src
    shutil.copytree(stock, source, dirs_exist_ok=True)
    if name == "decl":
        (stage/"joined.lsrk").write_bytes(Path("joined.lsrk").read_bytes())
    if name in ("tree", "expr"):
        tool(path/"codec.py", stage)
    tool(path/"install.py", stage)
    for f in sorted(source.rglob("*.rs")):
        rel = f.relative_to(source)
        p = str(rel)
        old = (stock/rel).read_text() if (stock/rel).exists() else ""
        code = f.read_text()
        # The members adapter wraps stock constructors only when the
        # owning K grammar is absent. Those constructors are replaced here.
        if (name == "members" and p.startswith("parser")) or (name == "tree" and p == "parser/collections.rs"):
            continue
        if code == old:
            continue
        if name == "view":
            code = re.sub(r"\bbridge\b", "view_bridge", code)
            if p == "parser/bridge.rs":
                p = "parser/view_bridge.rs"
        # The group audit probes are run by their own check. Preserve the
        # exact roster of the reference suites here.
        if name == "walk" and p == "spans.rs":
            code = code.removesuffix((path/"audit_tests.rs").read_text())
        if p == "lib.rs":
            assert code.startswith(old)
            with (dest/p).open("a") as output:
                output.write(code[len(old):])
        elif p in ("parser.rs", "parser/migration.rs"):
            for anchor, extra in additions(old, code):
                if "file.names = std::mem::take" in anchor:
                    anchor = anchor.replace("self.names);", "self.names).publish();")
                if anchor.strip() == 'source: "",' or 'source: &' in anchor:
                    anchor = "            lines: Vec::new(),\n"
                if "source:" in extra and 'source: "",' not in extra:
                    raise ValueError(extra)
                if anchor == old.splitlines(keepends=True)[-1]:
                    with (dest/p).open("a") as output:
                        output.write(extra)
                else:
                    amend(p, anchor, anchor+extra)
        else:
            assert p not in writers, (p, writers.get(p), name)
            writers[p] = name
            (dest/p).write_text(code)


tool(syntax/"oracle/adapter/install.py", work)
tool(syntax/"cursor/oracle/install.py", work)
for name in ("tree", "members", "walk", "expr", "decl", "view", "steps", "scope", "normalize"):
    print("installing", name, flush=True)
    install(name)

# The cursor uses packed span pairs and a single event log. The grammar
# adapters deliver absolute occurrence IDs and completed raw intervals.
with (dest/"parser.rs").open("a") as output:
    output.write((Path(__file__).parent/"transport.rs").read_text())
amend("parser/bridge.rs", "self.expression_ranges.resize(state[5] as usize,(Span::default(),Span::default()));",
      "self.expression_ranges.0.resize(state[5] as usize,[0;10]);")
amend("parser/bridge.rs", "self.expression_ranges[i as usize-1]=(stream.span(a[2]),stream.span(a[3]))",
      "self.expression_ranges.0[i as usize-1]=pair_words((stream.span(a[2]),stream.span(a[3])))")
amend("parser/expr.rs", "self.expression_ranges[id as usize-1]=pair",
      "self.expression_ranges.0[id as usize-1]=pair_words(pair)")
for f in dest.rglob("*.rs"):
    code = f.read_text()
    fixed = re.sub(r"\b(?:tree|members|view|steps|walk|norm|scope)_ffi\b", "syntax_ffi", code)
    if fixed != code:
        f.write_text(fixed)

for p in (tree/crate/"tests").rglob("*.rs"):
    assert p.read_bytes() == (work/"work"/p.relative_to(tree)).read_bytes(), p
for p in ("ast/extent_tests.rs", "parser/collections_tests.rs"):
    assert (stock/p).read_bytes() == (dest/p).read_bytes(), p
