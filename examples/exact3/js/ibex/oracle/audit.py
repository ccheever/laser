"""Deny known silent miscompilations before invoking Laser on each join."""
import collections
import re

STACK = 1 << 20
# Only intrinsics used in this crate, exercised on nonzero operands.
BUILTINS = set("""
as_slice as_mut_slice tail_mut take eq_at tail at as_u64 read_u64_le read_u16_le
fixed_new f64_from_bits as_u32 as_u8 read_u32_le as_i64 f64_to_i64_sat
""".split())


def scan(source):
    s = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', lambda m: 'b""' if m[0][0]=='b' else '', source)
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', s, re.M)
    duplicates = [k for k,v in collections.Counter(names).items() if v != 1]
    assert not duplicates, duplicates
    calls = set(re.findall(r'\b([a-zA-Z_]\w*)\s*\(',s))-{'if','or','and','not','while','return'}
    # Update 6 checks operator types and statically binds each caller.
    ops = set(re.findall(r"\b(\w+): fn\(", s))
    missing = calls-set(names)-BUILTINS-ops-{"fn"}
    assert not missing, missing
    for line in s.splitlines():
        if '.eq_at(' in line:
            assert line.count('.eq_at(')==len(re.findall(r'\.eq_at\([^,]+,\s*b""\s*\)',line)),line
    assert not re.search(r'\bf32\b|Slice\[i64\]|arena_new\(|edit \w+: Arena\[',s)
    largest = 0
    for fn in re.split('(?m)^(?:pub )?fn ',s):
        frame = sum(int(bits)//8 * int(n) for bits,n in
                    re.findall(r'FixedArray\[[iuf](\d+),\s*(\d+)\]',fn))
        frame += sum(12*int(n) for n in re.findall(r"FixedArray\[IbxName,\s*(\d+)\]",fn))
        largest=max(largest,frame)
    assert largest < STACK//2, largest
    return dict(names=len(names),call_names=len(calls),max_local_array_bytes=largest)


def self_test():
    for bad in ['fn a():\n\treturn x.eq_at(0, word)', 'fn a():\n\treturn missing()',
                'const A: u32=1\nconst A: u32=2', 'fn a(x: f32)', 'fn a(x: Slice[i64])',
                'fn a():\n\tvar t: FixedArray[u64, 100000]=fixed_new()']:
        try:
            scan(bad)
        except AssertionError:
            continue
        raise ValueError(bad)


def coverage(rust, overlay, required):
    """Check the roster against the pin and all original tests against the overlay."""
    import csv
    from pathlib import Path
    with Path("coverage.csv").open() as f:
        rows = list(csv.DictReader(f))
    crate = rust/"js/ibex"
    actual = {file.relative_to(rust).as_posix()
              for part in ("src", "tests") for file in (crate/part).rglob("*.rs")}
    assert len(rows) == len(actual) and {r["rust_path"] for r in rows} == actual
    total = tests = 0
    claims = set()
    for row in rows:
        path = Path(row["rust_path"])
        original = (rust/path).read_bytes()
        lines = original.count(b"\n")
        assert lines == int(row["rust_lines"]), path
        total += lines
        if row["kind"] == "test":
            assert row["status"] in ("untouched","replayed")
            assert original == (overlay/path).read_bytes(), path
            tests += 1
        elif row["rung"] == "3":
            claims.add(path.relative_to("js/ibex/src").as_posix())
        for module in row["k_paths"].split():
            assert Path(module).is_file(), module
    assert claims == set(required), claims ^ set(required)
    return dict(rows=len(rows), lines=total, unchanged_test_files=tests)
