"""Do the tests notice a mistake? This plants one at a time in a copy of the bridge and of `r/`, and runs them.

    python3 -B one/js/bridge/tests/mistakes.py [PART OF A NAME]

Each line says which test noticed. `nobody` is a mistake that got through, and then this ends with 1. The first line plants nothing, and there
all tests have to pass. Nothing here is written but `mistakes.txt`, and that only by a full run. It takes about an hour."""
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
R = HERE.parents[2] / "r"
IBEX = HERE.parents[3] / "ibex"

# What is wrong, where, what is there, and what is planted.
QUICK, READ, HELD, ASKS, BACK, LIB, JS_H, JS, GLUE, WASM_H, LOADER = "src/quick.rs", "src/read.rs", "src/held.rs", "src/asks.rs", "src/back.rs", "src/lib.rs", "r/js.h", "r/js.py", "r/js_glue.py", "r/js_wasm.h", "r/js_wasm.mjs"
MISTAKES = [
    # Values that go into Ibex, the quick way.
    ("-0 passes for a whole number", QUICK, "back == n && (n != 0.0 || n.is_sign_positive())", "back == n"),
    ("a small number below 0 passes for a u32", QUICK, "Kind::U32 => (SMALL, 1 << 31 | 7)", "Kind::U32 => (SMALL, 7)"),
    ("an i8 has a bit too many", QUICK, "Kind::I8 => ((-128i32 << 3) as u32 | SMALL, !(0xff << 3))", "Kind::I8 => ((-128i32 << 3) as u32 | SMALL, !(0x1ff << 3))"),
    ("a u8 has a bit too many", QUICK, "Kind::U8 => (SMALL, !(0xff << 3))", "Kind::U8 => (SMALL, !(0x1ff << 3))"),
    ("a u16 has a bit too many", QUICK, "Kind::U16 => (SMALL, !(0xffff << 3))", "Kind::U16 => (SMALL, !(0x1ffff << 3))"),
    ("true and false are not all that passes for a bool", QUICK, "Kind::Bool => (NO, !(YES - NO))", "Kind::Bool => (7, !0x38)"),
    ("the shape of the first object counts for all", QUICK, "head & 0xffff_ffff_0000_00ff != wanted ||", "head & 0xff != wanted & 0xff ||"),
    ("a field outside of the object is read inside", QUICK, "|| head as u32 >> 16 <= most", ""),
    ("the same for columns", QUICK, "|| header(vm, p).aux() as u32 <= look.most", ""),
    ("only the first field is looked at again", QUICK, "r.fields.iter().zip(&look.at).all(", "r.fields.iter().zip(&look.at).take(1).all("),
    ("a large u32 is cut at 2^31", QUICK, "unsafe { float(cage, x) as i64 as i32 } };\n    let real", "unsafe { float(cage, x) as i32 } };\n    let real"),
    ("where a typed array begins is forgotten", QUICK, "let at = unsafe { base.add(from) };", "let at = base;"),
    ("a resizable or shared buffer is lent", QUICK, "flags() & (FLAG_AB_RESIZABLE | FLAG_AB_SHARED) != 0", "flags() & 0 != 0"),
    ("a text passes for a list of i8", QUICK, "as_ascii_str(vm, v).filter(|_| k == Kind::U8)?", "as_ascii_str(vm, v)?"),
    ("records are written out for 127 of 128", QUICK, "to: n.min(from + 128)", "to: n.min(from + 127)"),
    ("a byte of 2 passes for a bool", QUICK, ".iter().fold(0, |all, x| all | x) > 1", ".iter().fold(0, |all, x| all | x) > 3"),
    ("columns may have different lengths", QUICK, "if i > 0 && a.n != n {", "if false {"),
    ("what may change is copied, changed and copied back", QUICK, "if change { vm.heap.ept.resolve_buffer_rw(ta.ept_handle).map(|(p, n)| (p as *const u8, n)) }", "if change { None }"),
    ("memory that can only be read is lent for a change", QUICK, "if change { vm.heap.ept.resolve_buffer_rw(ta.ept_handle).map(|(p, n)| (p as *const u8, n)) }", "if false { None }"),
    # The same, and the reasons, the other way.
    ("a bigint is cut to 64 bits", READ, "if size < low || size > high {", "if size < low && size > high {"),
    ("a bigint of more than 96 bits is one of 96", READ, "if x.limbs.len() > 3 { i128::MAX }", "if false { i128::MAX }"),
    ("a buffer that is gone is an empty list", READ, "        if ibex_vm::typed_array::is_typed_array_detached(self.vm, ta) {\n            return Err(No::new(GONE));\n        }\n", ""),
    ("shared memory is written and not read", READ, "raw_copy_from_shared(base.add(from), out, bytes)", "raw_copy_from_shared(out, base.add(from), bytes)"),
    ("shared memory may be lent for a change", READ, "if shared(self.vm, ta) {", "if false {"),
    ("a getter of an element is not seen", READ, "&& d.attrs & PROP_ACCESSOR != 0 {", "&& false {"),
    ("what an object inherits is not found", READ, "let next = ibex_vm::object::prototype_of(vm, now);", "let next = HeapPtr32::NULL;"),
    ("the fields of one record count for another of the same shape", READ, "s.shape == shape && std::ptr::eq(s.fields, all.as_ptr()) && !s.slots.is_empty()", "s.shape == shape && !s.slots.is_empty()"),
    ("half of a letter becomes a question mark", READ, "put(c.map_err(|_| No::new(HALF))?);", "put(c.unwrap_or('?'));"),
    ("a list with holes is as long as it says", READ, "if n * size > 1 << 26 && let", "if n * size > 1 << 60 && let"),
    ("an array may have any length", READ, "if array_len(self.vm, p) == n => {", "if array_len(self.vm, p) >= n => {"),
    ("arrays may lie over each other", READ, "x.from < y.to && y.from < x.to)", "x.from < y.to && y.from < x.to && x.from > y.from)"),
    ("columns that were made flat stay as they were", LIB, "read::unflat(r, &s.tables[i], s.args[i].n as usize, s.args[i].v as *const u8);", ""),
    ("what was copied for a change stays away", LIB, "let lost = s.copied.iter().fold(None, |lost, (v, k, a)| lost.or(read::back(vm, *v, *k, *a).err()));", "let lost = None;"),
    ("the names of the parts of a sum begin with the second", READ, "self.fields(p, v, &s.cases[i].1, out)", "self.fields(p, v, &s.cases[i.max(1)].1, out)"),
    # What JavaScript holds, and what it is asked for.
    ("a handle of another class passes", HELD, ".filter(|e| std::ptr::eq(e.class, class))", ""),
    ("a handle that has ended is used", HELD, "Some(e) if e.it == 0 =>", "Some(e) if e.it == 1 =>"),
    ("somebody makes up a handle", HELD, "e.token.as_ptr() == base && ", ""),
    ("a handle changes while somebody looks at it", HELD, "if e.busy < 0 || edit && e.busy > 0 =>", "if e.busy < 0 =>"),
    ("a handle ends while it is in use", HELD, "Some(e) if e.busy != 0 => return", "Some(e) if e.busy == 77 => return"),
    ("what nobody holds is never given back", HELD, "Arc::strong_count(&e.token) == 1", "Arc::strong_count(&e.token) == 0"),
    ("a stop leaves a handle half changed", LIB, "if code != 0 && !failed {", "if false {"),
    ("lists are lent while JavaScript runs", LIB, "let copy = !f.asks.is_empty();", "let copy = false;"),
    ("one thing is changed and read in the same call", LIB, "q.kind == p.kind && (p.edit || q.edit) &&", "q.kind == p.kind && false &&"),
    ("what JavaScript gave back is believed", ASKS, "got.map_err(|e| fail(vm, format!(\"what it gave: {}\", e.what)))", "Ok(got.unwrap_or(0))"),
    ("an error of JavaScript is swallowed", ASKS, "        Err(_) => 1,\n", "        Err(_) => 0,\n"),
    ("the arguments of a callback are not held", ASKS, "            vm.push_root(v);\n        }\n        let all: Vec<Value> = (0..a.takes.len()).map(|n| vm.root_at(top + 1 + n)).collect();", "            let _ = vm.push_root(Value::UNDEFINED); loose.push(v);\n        }\n        let all: Vec<Value> = loose.clone();"),
    # What comes out of Ibex.
    ("an object is not held while the next is made", BACK, "let (to, v) = (scope.get_ptr(made), scope.get(v));", "let (to, v) = (first, scope.get(v));"),
    ("a negative i32 comes out as a large one", BACK, "Kind::I32 => read!(i32) as u64,", "Kind::I32 => read!(u32) as u64,"),
    ("what a library gave is never given back", LIB, "unsafe { (f.lib.get().unwrap().done)() };", ""),
    # The C on both sides.
    ("a stop leaves its lists behind", JS_H, "if (js.blocks) js_over_(js.blocks);", ""),
    ("nobody looks how much stack is left", JS_H, "if (__builtin_expect((const char *)__builtin_frame_address(0) < js_.low, 0)) stops(at);", "(void)at;"),
    ("the library cuts a large u32", JS_H, ": (t)js_boxed_(cage, v); }", ": (t)(i32)js_boxed_(cage, v); }"),
    ("an f64 that is a small number is read as a float", JS_H, "if ((v & 7) == JS_SMALL) return (f64)((i32)v >> 3);", ""),
    ("a list that moves is not told to its neighbour", JS_H, "    if (b->next) b->next->back = &b->next;\n    return b + 1;", "    return b + 1;"),
    ("ending something forgets what it owns", JS_H, "js_drop_(js_owner_of_(v)->blocks); }", "}"),
    ("a method forgets what it has made", JS, "[f\"js_keep_({self.word(i)});\" for i in owners]", "[]"),
    ("a second list of an owner is not followed", JS, "L = [each(x, f\"a->{cid(n)}\") for n, x in self.fields(t)]", "L = [each(x, f\"a->{cid(n)}\") for n, x in self.fields(t)][:1]"),
    ("a list of objects is one too short", "r/js_laid.py", "goto {self.orelse}\" if self.orelse else self.stop(CUT, at)", "goto {self.orelse}\" if self.orelse else ';'"),
    ("a piece of columns moves all but the last", "r/js_laid.py", "[cid(n) for n, _ in self.g.heard(p.t[1])]", "[cid(n) for n, _ in self.g.heard(p.t[1])][:-1]"),
    # Node.
    ("WebAssembly: a product of large words is wrong", WASM_H, "n = a0 * b1 + (u32)m;", "n = a0 * b1;"),
    ("WebAssembly: a list that moves does not take all along", WASM_H, "memcpy(f + 2, p, 1ull << was->k)", "memcpy(f + 2, p, 1ull << was->k >> 1)"),
    ("WebAssembly: a stop leaves its lists behind", WASM_H, "JsBlock *b = js_blocks_; js_blocks_ = b->next; JS_BACK(b); }", "js_blocks_ = 0; }"),
    ("WebAssembly: a full stack in another C file", WASM_H, "(u64)UNIT << 32 | (u32)at", "(u32)at"),
    ("Node: the stack is not set back", LOADER, "stale = true\n  wasm.__stack_pointer.value = sp, ", "stale = true\n  "),
    ("Node: a full stack is an error of the engine", LOADER, "if (!code && (e instanceof RangeError", "if (false && (e instanceof RangeError"),
    ("Node: an array that is gone is empty", LOADER, "  if (!n) gone(v)\n", ""),
    ("Node: shared memory may be lent for a change", LOADER, "if (SHARED && bufferOf(v) instanceof SHARED)", "if (false)"),
    ("Node: arrays may lie over each other", LOADER, "x.from < y.to && y.from < x.to)", "x.from < y.to && y.from < x.to && x.from > y.from)"),
    ("Node: half of a letter becomes a question mark", LOADER, "if (!whole(s)) throw", "if (false) throw"),
    ("Node: a list with holes is as long as it says", LOADER, "if (n * size > 1 << 26)", "if (false)"),
    ("Node: a handle of another class passes", LOADER, "|| !(#at in v) || v.#kind !== kind) no(v, `a ${kind}`)", "|| !(#at in v)) no(v, `a ${kind}`)"),
    ("Node: a handle that has ended is used", LOADER, "if (!v.#at) throw new No(`this ${kind} has ended`, '')", ""),
    ("Node: a handle changes while somebody looks at it", LOADER, "if (v.#busy < 0 || edit && v.#busy) throw", "if (v.#busy < 0) throw"),
    ("Node: what nobody holds is never given back", LOADER, "net?.register(this, this.#at, this)", ""),
    ("Node: ending twice gives back twice", LOADER, "const at = v.#at; v.#at = 0; if (at) wasm.js_end(at)", "wasm.js_end(v.#at)"),
    ("Node: columns that were given back are used", LOADER, "if (!v.#at) throw new No('these columns were given back', '')", ""),
    ("Node: columns are not renewed", LOADER, "if (t) anew(t); else tables.delete(x)", "if (!t) tables.delete(x)"),
    ("Node: an array in memory does not begin with zeros", LOADER, "    u8.fill(0, at, at + n * T.BYTES_PER_ELEMENT)\n    arrays.set", "    arrays.set"),
    ("Node: an array is given back twice", LOADER, "    wasm.js_drop(known(xs, 'free').at)\n    arrays.delete(xs)\n", "    wasm.js_drop(known(xs, 'free').at)\n"),
    ("Node: -0 passes", GLUE, "|| {WHOLE[t].format(x=x)} || is({x}, -0)\"", "|| {WHOLE[t].format(x=x)}\""),
    ("Node: a bigint is cut to 64 bits", GLUE, "|| BigInt.as{'Uint' if t == 'u64' else 'Int'}N(64, {x}) !== {x}\"", "\""),
    ("Node: a large u32 comes out below 0", GLUE, "return f\"{r} >>> 0\"", "return r"),
    ("Node: a byte of 2 passes for a bool", GLUE, "odd = f\"bools(v, p, N); \" * (types[n] == \"bool\")", "odd = \"\""),
    ("Node: columns may have different lengths", GLUE, "if (N !== n) throw new No(", "if (false) throw new No("),
    ("Node: what was copied for a change stays away", GLUE, "back.append(f\"if (c{i} && ran) back({a}, '{kind}', p{i}, n{i})\")", "back.append(\"\")"),
    ("Node: a stop leaves a handle half changed", GLUE, "f\" heldEnd(a{i});\" for i in ends)", "\"\" for i in ends)"),
    ("Node: room for arguments is never given back", GLUE, "*([\"release(low_, many_)\"] if room else [])", "*([] if room else [])"),
    ("Node: what a library gave is never given back", GLUE, "finally {{ wasm.js_done() }}\"", "finally {{ }}\""),
    ("Node: lists are lent while JavaScript runs", GLUE, "f\"let p{i} = {-1 if copy else f'''here({a}, '{kind}')'''}, c{i} = false\"", "f\"let p{i} = {f'''here({a}, '{kind}')'''}, c{i} = false\""),
    # Types, and records from TypeScript.
    ("types: a handle is only a shape", "r/js_types.py", "export declare class {n} {{", "export declare interface {n} {{"),
    ("types: what is left out is not said", "r/js_types.py", "is not here: {x['why']}", "is here"),
    ("TypeScript: a field that may be missing is taken", "r/js_ts.py", "may be missing, and", "is there, and"),
    ("units: the place of a door is the one of its unit", JS, "stops({'AT_' * self.apart}{d[1] | HOST << 24});", "stops({d[1] | HOST << 24});"),
    ("a list that is too long is cut", JS, "if ({n} > MOST) {most}\")", "\")"),
]


def copy(to):
    """The crate and `r/`, with the paths to Ibex written out."""
    crate, r = to / "one/js/bridge", to / "r"
    shutil.copytree(HERE, crate, ignore=shutil.ignore_patterns("target", "*.csv", "node_modules"))
    shutil.copytree(R, r, ignore=shutil.ignore_patterns("control", "__pycache__", ".lake"))
    toml = crate / "Cargo.toml"
    toml.write_text(toml.read_text().replace("../../../../ibex", str(IBEX)))
    return crate


def tests(crate, target, where):
    """What failed, by name. A process that dies counts for the test that it was in."""
    r = crate.parents[2] / "r"
    env = {**os.environ, "CARGO_TARGET_DIR": str(target), "CARGO_BUILD_JOBS": "6", "LASER": str(r / "laser.py"), "LASER_CACHE": str(target / "cache"), "LISTS": "3000", "COLLECTING": "1000", "COUNT": "2000", "MallocNanoZone": "0"}
    failed = []
    if where != "ibex":
        for name, *cmd in (("js.py", sys.executable, "-B", r / "tests/js.py", "300"), ("node.mjs", "node", "--expose-gc", "tests/node.mjs")):
            out = run(cmd, 900, cwd=crate, env=env)
            if out.returncode:
                said = [x.strip() for x in re.findall(r"WRONG.*|.*Error.*|.*WRONG.*|.*should.*|.*does not end.*", out.stdout + out.stderr)]
                failed.append(f"{name} ({(said or ['ends'])[0][:90]})")
                break
    if where == "node" or failed:
        return failed
    for t in ("same", "stops", "table"):
        out = run(["cargo", "test", "--offline", "--features", "shared", "--test", t, "--", "--test-threads", "1"], 1800, cwd=crate, env=env)
        text = out.stdout + out.stderr
        if "could not compile" in text or "no matching package" in text:
            return [f"BAD: this does not compile {text[-1500:]}"]
        names = [m[1] for m in re.finditer(r"^    (\w+)$", text, re.M)]
        if out.returncode and not names:
            last = re.findall(r"^test (\w+) \.\.\.", text, re.M)
            died = re.search(r"signal: \d+, \w+[^)]*|panicked at .*", text)
            names = [f"{last[-1] if last else t} ({died[0] if died else 'ends'})"]
        failed += [n for n in dict.fromkeys(names)]
        if failed:
            break
    return failed


def main():
    part = sys.argv[1] if len(sys.argv) > 1 else ""
    lines, bad = [], 0
    with tempfile.TemporaryDirectory(prefix="mistakes") as d:
        crate = copy(Path(d))
        at = lambda where: Path(d, where) if where.startswith("r/") else crate / where
        lost = [f"{what}: {where} has it {at(where).read_text().count(old)} times" for what, where, old, _ in MISTAKES if at(where).read_text().count(old) != 1]
        if lost:
            sys.exit("\n".join(["these have no place any more", *lost]))
        target = Path(d, "target")
        for what, where, old, new in [("nothing", LIB, "", ""), *MISTAKES]:
            if part not in what and what != "nothing":
                continue
            file = at(where)
            text = file.read_text()
            planted = text.replace(old, new) if old else text
            if "(first, scope" in new:
                planted = planted.replace("    let made = scope.root(Value::from_object(made));", "    let first = made;\n    let made = scope.root(Value::from_object(made));")
            if "loose.push" in new:
                planted = planted.replace("        for (n, k) in a.takes", "        let mut loose = vec![];\n        for (n, k) in a.takes")
            file.write_text(planted)
            try:
                failed = tests(crate, target, "both" if not old or where in (JS, JS_H, "r/js_laid.py") else "node" if where.startswith("r/") else "ibex")
            except subprocess.TimeoutExpired:
                failed = ["it does not end"]
            file.write_text(text)
            fine = bool(failed) == bool(old) and not any(x.startswith("BAD") for x in failed)
            bad += not fine
            lines.append(f"{'ok ' if fine else 'BAD'} {what}: {', '.join(failed) or 'nobody'}")
            print(lines[-1], flush=True)
    print(f"{len(lines) - 1} mistakes, {bad} lines are not as they should be")
    if not part:
        Path(__file__).with_name("mistakes.txt").write_text("\n".join(lines) + "\n")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main())
