"""Mutate only the implementation. Compilation failure never counts as refusal."""
import csv
import json
from results import complete, validate
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess

d = Path(os.environ["d"])
laser = os.environ["LASER"]
library = (d/"num.lsrk").read_text()
src = (d/"literals.lsrk").read_text()
assert src.startswith(library)
original = [
    ("days+%719468", "days+%719467"),
    ("s: b\"February\"", "s: b\"Feb\""),
    ("s: b\"Thursday\"", "s: b\"Thu\""),
    ("c==69 or c==101", "c==101"),
    ("if first==45: sign=f.sign", "if first==45: sign=0"),
    ("if scale<0: return f64_to_bits(x/p)", "if scale<0: return f64_to_bits(x*p)"),
    ("let exponent=e+as_i64(top)+1", "let exponent=e+as_i64(top)+2"),
    ("scale: k-800, tail: true", "scale: k-800, tail: false"),
    ("if ratio>0.0", "if ratio>=0.0"),
    ("(v.bits&f.inf)==f.inf", "(v.bits&f.inf)!=f.inf"),
    ("let scaled=f32_to_f64(percent)*100.0", "let scaled=f32_to_f64(percent)*10.0"),
    ('text: b"invalid float literal"', 'text: b"invalid literal"'),
    ("if align==1: left=extra", "if align==1: left=0"),
    ("increment=cmp>=0", "increment=cmp>0"),
    ("if guard and (sticky or (a[0]&1)!=0)", "if guard"),
    ("var scientific=mode==2", "var scientific=false"),
    ("value<0.0001", "value<0.000001"),
    ("single: mode==1 or mode==6", "single: mode==6"),
    ('s: b"Fixed("', 's: b"Wrong("'),
    ("needed: pos, status: 1", "needed: 0, status: 1"),
    ("if js and place>=15", "if js and place>=17"),
    ("point<=-6 or point>21", "point<=-6 or point>20"),
    ("if js and mag==0", "if js and mag==1"),
    ("pos: as_u64(at), bits:, mode: 5", "pos: 0, bits:, mode: 5"),
    ("v: 0-%value", "v: value"),
    ("48+rest%10", "49+rest%10"),
    ('s: b"true"', 's: b"True"'),
    ("if tag==6 and value<=4294967295", "if tag==7 and value<=4294967295"),
    ("if tag==5: return num_float", "if tag==7: return num_float"),
    ("let start=as_u32(value>>32)", "let start=as_u32(value>>33)"),
    ("c: 240|(c>>18)", "c: 241|(c>>18)"),
    ("lead==244 and b>=144", "lead==244 and b>=145"),
    ("c<55296 or c>=57344", "c<55297 or c>=57344"),
    ("if token==1: skip=true", "if token==1: skip=false"),
    ("next=next+2", "next=next+0"),
    ("end: at, left: cap-at, needed: pos", "end: 0, left: cap-at, needed: pos"),
]
audit = {
    "fast-window": ("scale<=f.power:", "scale<=f.power+1:"),
    "medium-window": ("scale<=27:", "scale<=28:"),
    "civil-checked": ("days+%719468", "days+719468"),
    "digit-loop": ("for place in 0..<17:", "for place in 0..<16:"),
    "special-len": ("n!=3 and n!=8", "n<3"),
    "center-split": ("left=extra/2", "left=extra-extra/2"),
    "pad-width": ("width: u64=2", "width: u64=1"),
    "odd-args": (" or (args.len&1)!=0", ""),
    "utf8-f5": ("lead>244", "lead>245"),
    "utf8-f0-overlong": ("lead==240 and b<144", "lead==240 and b<128"),
    "debug32-large": ("large: f32=10000000000000000.0", "large: f32=1000000000000000.0"),
    "format32-high": ("certify no_alloc\n\tif mode>4 or (mode==1 and bits>4294967295):", "certify no_alloc\n\tif mode>4:"),
    "prefix-js": ("if not num_prefix(edit dst:, at:): return num_reject(cap: dst.len, at:)\n\tlet pos=num_float", "if at>dst.len: return num_reject(cap: dst.len, at:)\n\tlet pos=num_float"),
}
more = {
    "plan-ordinal": ("slot=arg\n", "slot=0\n"),
    "plan-missing": ("else if arg<argc:", "else if arg<=argc:"),
    "plan-escape": ("end=i+1\n\t\telse if arg<argc:", "end=i\n\t\telse if arg<argc:"),
    "plan-origin": ("i=i+2\n\t\tstart=i\n", "i=i+2\n\t\tstart=0\n"),
    "plan-utf8": ("if not num_utf8(template): return num_reject(cap: rows.len", "if false: return num_reject(cap: rows.len"),
    "plan-count": ("pos: as_u64(n)+1)", "pos: as_u64(n))"),

    "reject-fields": ("end: 0, left: cap, needed: 0, status: 2", "end: cap, left: 0, needed: 0, status: 2"),
    "segment-refusal-cursor": ("pos: 0, next: start, hole: false, status: 2", "pos: 0, next: 0, hole: false, status: 2"),
    "segment-origin": ("template.tail(start)", "template.tail(0)"),
    "css-sign-reset": ("\n\t\tsign=false\n\treturn digit", "\n\treturn digit"),
    "percent-multiply": ("f64_from_bits(v.bits)/100.0", "f64_from_bits(v.bits)*0.01"),
    "segment-short": ("part.pos>as_u64(dst.len)", "part.pos>=as_u64(dst.len)"),
    "segment-cursor": ("if start>template.len: return bad", "if start>=template.len: return bad"),
    "debug32-high": ("if mode==4: return num_format(edit dst:, bits:, mode:, frac: 0)\n\tif mode>4 or (mode==1 and bits>4294967295)", "if mode==4: return num_format(edit dst:, bits:, mode:, frac: 0)\n\tif mode>4"),
    "error-style": ("style>2 or align>2", "style>3 or align>2"),
    "error-align": ("style>2 or align>2", "style>2 or align>3"),
    "error-scalar": ("style>2 or align>2 or not num_scalar_valid(fill)", "style>2 or align>2"),
    "debug-precision": ("places=precision", "places=0"),
    "debug-plus": ("else if (flags&1)!=0: sign=43", "else if false: sign=43"),
    "debug-width": ("if size<as_u64(width)", "if false"),
    "debug-hex": ("let hex=(flags&48)!=0", "let hex=(flags&32)!=0"),
    "debug-zero": ("let zero=(flags&8)!=0", "let zero=false"),
    "debug-count": ("start=num_ascii(edit buf:, v: frac)", "start=num_ascii(edit buf:, v: frac&4294967295)"),
    "debug-indent": ("fill!=10 or (flags&4)==0", "fill!=10"),
    "debug-align": ("if align>2 or not num_scalar_valid(fill)", "if align>3 or not num_scalar_valid(fill)"),
    "debug-scalar": ("if align>2 or not num_scalar_valid(fill)", "if align>2"),
    "debug-tail": ("zeros=precision-1074", "zeros=0"),
}
seeds = {f"original-{i+1}": pair for i, pair in enumerate(original)}
seeds.update(audit)
seeds.update(more)


def followups():
    # Replay the survivors of the exploratory sweep at their exact source lines.
    with open("mutation-survivors.tsv") as f:
        equivalent = {tuple(row[:4]) for row in list(csv.reader(f, delimiter="\t"))[1:] if row[4]}
    with open("oracle/kmutate.tsv") as f:
        for i, row in enumerate(list(csv.reader(f, delimiter="\t"))[1:], 1):
            file, line, was, became, result = row
            if result == "refused":
                continue
            if tuple(row[:4]) in equivalent:
                equivalent.remove(tuple(row[:4]))
                continue
            module = Path(file).read_text()
            lines = module.splitlines(keepends=True)
            # num_token now shares brace classification with the action plan.
            # Relocate original Piece survivors while retaining the archived seed IDs.
            if file == "piece.lsrk":
                current = {48: 43, 52: 46, 80: 88, 82: 90}.get(int(line), int(line))
            else:
                current = int(line)
            n = current-1
            # Two > tokens on this line. The mode 4 case already failed.
            if (file, n+1, was) == ("text.lsrk", 112, ">"):
                was, became = "bits>4294967295", "bits>=4294967295"
            # The same line also has a shift operator.
            if (file, n+1, was) == ("digits.lsrk", 134, "<"):
                was, became = "t+1<n", "t+1<=n"
            assert library.count(module) == 1 and lines[n].count(was) == 1, row
            lines[n] = lines[n].replace(was, "" if became == "(removed)" else became)
            yield f"sweep-{i}-{file[:-5]}-{line}", library.replace(module, "".join(lines))
    # Remaining equivalences must belong to the separately verified text sweep.
    with open("oracle/text-sweep.tsv") as f:
        current = {tuple(row[:4]) for row in list(csv.reader(f, delimiter="\t"))[1:] if row[4]=="SURVIVED"}
    assert equivalent <= current
    with open("oracle/plan-sweep.tsv") as f:
        for file, line, was, became, result in list(csv.reader(f, delimiter="\t"))[1:]:
            if result == "refused":
                continue
            module = Path(file).read_text()
            lines = module.splitlines(keepends=True)
            n = int(line)-1
            assert library.count(module) == 1 and lines[n].count(was) == 1
            lines[n] = lines[n].replace(was, became)
            yield f"plan-sweep-{line}", library.replace(module, "".join(lines))


def mutations():
    for name, (old, new) in seeds.items():
        assert library.count(old) == 1 and old != new, old
        yield name, library.replace(old, new)
    yield from followups()


def failures(path, program):
    path.write_text(program)
    p = subprocess.run([laser, "test", path, "--target=native64", "--json"], capture_output=True, text=True)
    report = json.loads(p.stdout)
    if p.returncode:
        tests = complete(path, report)
        failed = [t["name"] for t in tests if t["status"] == "failed"]
        assert not report["ok"] and failed and len(failed) == report["failed"], (path, p.stderr)
        return f"FAIL {failed[0]}: {len(failed)} failing tests"
    validate(path, report)
    return None


def run(item):
    name, mutated = item
    path = d/(name+".lsrk")
    wasm = d/(name+".wasm")
    if name == "sweep-272-writer-54":
        # Removing num_pad's capacity check turns the u32::MAX width test
        # into billions of writes. The one-byte guard case fails first.
        helpers = Path("oracle/refusals.lsrk").read_text()
        small = ""
        for fn in ("fn num_rejected(", "fn num_bad_format(", "pub fn test_num_invalid_modes_and_size("):
            fragment = fn + helpers.split(fn, 1)[1].split("\n\n", 1)[0] + "\n"
            assert fragment in src
            small += fragment
        assert failures(d/"pad-control.lsrk", library+small) is None
        early = failures(d/"pad-guard.lsrk", mutated+small)
        if early:
            return name, early
    failure = failures(path, mutated + src[len(library):])
    if not failure:
        # The two decimal window mutants need the generated binary stream.
        path.write_text(mutated + (d/"tests.lsrk").read_text()[len(library):])
        subprocess.run([laser, "build", path, "--target=wasm32", "--lean", "--release", "-o", wasm],
                       check=True, stdout=subprocess.DEVNULL)
        result = subprocess.run(["node", Path("oracle/replay.mjs").resolve(), wasm], cwd=d,
                                capture_output=True, text=True)
        assert result.returncode == 3 and result.stdout.startswith("refused binary case "), (name, result)
        failure = result.stdout.strip()
    return name, failure


with ThreadPoolExecutor(max_workers=2) as pool:
    for name, failure in pool.map(run, mutations()):
        print(name, failure)
