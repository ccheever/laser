import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
from install import install
from build_check import compare_build, whole_fonts
from mutations import negative_cases, seeds

env = os.environ
d = Path(env["TMPDIR"]).resolve()
tree = Path(env["RUST_TREE"]).resolve() if env.get("RUST_TREE") else None
laser = env["LASER"]
evidence = dict(compiler=env.get("K_PIN") or env["LASER_PIN"], host=platform.platform(),
                commands=[])

def run(*args, cwd=None, reject=False):
    label = " ".join(map(str, args)).replace(str(d), "$TMPDIR").replace(laser, "laser")
    label = label.replace(env["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if tree: label=label.replace(str(tree),"$RUST_TREE")
    print(label, flush=True)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, cwd=cwd)
    evidence["commands"].append([label, p.returncode])
    if bool(p.returncode) != reject:
        try:  # a laser test report: name the failures, not the tail
            report = json.loads(p.stdout)
            raise RuntimeError(report.get("failures"), report.get("entry_errors"))
        except json.JSONDecodeError:
            raise RuntimeError(p.stdout[-2000:])
    return p.stdout


def sources():
    files = ["vendor/base/fields","vendor/base/number","vendor/base/radix",
             "vendor/base/text","vendor/base/order","vendor/base/libm/integral","vendor/base/libm/roots",
             "types","keys","keymap","remote","glyphs","font","frame","typing",
             "pointer","host","paint","answer","bdf"]
    def joined(name):
        src=Path(name+".lsrk").read_text().expandtabs(2)
        if name=="vendor/base/number":
            src=src.removeprefix('from "fields.lsrk" import base_Decimal, base_Width\n')
        return src
    # Bring in the plan ABI and wire conversion unchanged. The engine
    # lends one native value at a time, without exporting an arena.
    plan=[]
    for path,name in [("types","PlanValue"),("values/scalar","plan_value_tag"),
                      ("values/encode","plan_values_wire_tag")]:
        match=re.search(r"^(?:fn|record) "+name+r"\b.*\n(?:  .*\n)*",
                        joined("vendor/plan/"+path),re.M)
        plan.append(match[0])
    return "\n".join(plan+list(map(joined,files)))

def literal(token):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(token[1:]))+'"'

def replay(data):
    cases = []
    for row in data.splitlines():
        kind, *a = row.split()
        if kind == "bit":
            expr=f"lx_bit({a[0]})=={a[1]}"
        elif kind=="held":
            expr=f"lx_held({a[0]})=={a[1]} and lx_types({a[1]})=={a[2]}"
        elif kind=="chord":
            expr=f"lx_chord(chord: {literal(a[0])}, name: {literal(a[1])}, mask: {a[2]})=={a[3]}"
        elif kind=="key":
            expr=" and ".join(f"lx_match(code: {a[0]}, col: {c}, s: {literal(s)})"
                              for c,s in [(0,a[2]),(a[1],a[3])])
        elif kind=="name":
            if a[0]=="6": expr="lx_name(6)==0xffffffff"
            else: expr=f"lx_match(code: lx_name({a[0]}), col: 1, s: {literal(a[1])})"
        elif kind=="contains":
            expr=(f"lx_empty(w: {a[0]},h: {a[1]})=={a[4]} and "
                  f"lx_contains(l: 1,t: 2,w: {a[0]},h: {a[1]},x: {a[2]},y: {a[3]})=={a[5]}")
        elif kind=="progress":
            expr=f"lx_progress(w: {a[0]},value: {a[1]})=={a[2]}"
        elif kind=="atlas":
            expr=f"lx_test_atlas(src: {literal(a[0])},expected: {literal(a[1])})"
        elif kind=="font":
            ok="true" if a[1]=="1" else "false"
            expr=f"lx_test_font(src: {literal(a[0])},ok: {ok},expected: {literal(a[2])})"
        elif kind=="fontcap":
            ok="true" if a[2]=="1" else "false"
            expr=(f"lx_test_font_cap(src: {literal(a[0])},limit: {a[1]},ok: {ok},"
                  f"expected: {literal(a[3])})")
        elif kind=="painted":
            # Whole frames need the Rust host; the integration stage
            # compares these rows with the K-backed tree. The placeholder
            # keeps each later row's test number equal to its line number.
            expr="true"
        elif kind=="session":
            body=["  var state: FixedArray[u64,13]=fixed_new()",
                  "  var receipt: FixedArray[u64,1]=fixed_new()"]
            calls=["lx_boot(edit state: state.as_mut_slice(),w: 256,h: 144)",
                   None, "lx_present(edit state: state.as_mut_slice(),edit receipt: receipt.as_mut_slice())!=2",
                   "lx_focus_by(edit state: state.as_mut_slice(),node: 4294967296,source: 0)",
                   "lx_focus_by(edit state: state.as_mut_slice(),node: 0,source: 0)",
                   "lx_present(edit state: state.as_mut_slice(),edit receipt: receipt.as_mut_slice())!=2",
                   "lx_resize(edit state: state.as_mut_slice(),w: 300,h: 200)"]
            assert len(a)==len(calls)*4
            for j,call in enumerate(calls):
                w,h,stale,focus=a[4*j:4*j+4]
                if call: body.append(f"  if not ({call}): return false")
                body.append(f"  if lx_size(state.as_slice())!={(int(h)<<32)+int(w)} or lx_stale(state.as_slice())!={stale} or lx_focus(state.as_slice())!={focus}: return false")
            cases.append("\n".join(body+["  return true"]))
            continue
        elif kind=="focusing":
            # Rust's set_focus is source 0; dropping a focus whose node
            # is gone is source 3 (oracle/install.py).
            go,ringed,stale,focus=a
            node=4294967296+int(go)
            st="edit state: state.as_mut_slice()"
            rc="edit receipt: receipt.as_mut_slice()"
            body=["  var state: FixedArray[u64,13]=fixed_new()",
                  "  var receipt: FixedArray[u64,1]=fixed_new()",
                  f"  if not lx_boot({st},w: 64,h: 32): return false",
                  f"  if lx_present({st},{rc})==2: return false",
                  f"  if not lx_focus_by({st},node: {node},source: 0): return false",
                  f"  if (lx_indicators(state: state.as_slice(),field: false,keyboard: false)&1)!={ringed}: return false",
                  f"  if lx_present({st},{rc})==2: return false",
                  f"  if not lx_focus_by({st},node: {node+999},source: 0): return false",
                  f"  if lx_present({st},{rc})==2: return false",
                  f"  if not lx_focus_by({st},node: 0,source: 3): return false",
                  f"  return lx_stale(state.as_slice())=={stale} and lx_focus(state.as_slice())=={focus}"]
            cases.append("\n".join(body))
            continue
        elif kind=="scale":
            expr=f"lx_pixels({a[0]})=={a[1]} and lx_scale({a[0]})=={a[2]}"
        elif kind=="width":
            expr=f"lx_width({literal(a[0])})=={a[1]}"
        elif kind=="glyph":
            rows="x"+b"".join(int(x).to_bytes(2,"little") for x in a[2:]).hex()
            expr=f"lx_test_glyph(c: {a[0]},advance: {a[1]},expected: {literal(rows)})"
        elif kind=="wrap":
            expr=f"lx_test_wrap(s: {literal(a[0])},limit: {a[1]},mode: {a[2]},expected: {literal(a[3])})"
        elif kind=="colour":
            expr=f"lx_opaque({a[0]})=={a[2]} and lx_faded(rgba: {a[0]},alpha: {a[1]})=={a[3]}"
        elif kind=="review":
            expr=f"lx_test_review({a[0]})=={a[1]}"
        elif kind=="guard":
            expr=f"lx_test_guard({a[0]})=={a[1]}"
        elif kind=="snap":
            expr=f"lx_test_snap(v: {a[0]},x: {a[1]},y: {a[2]},w: {a[3]},h: {a[4]})"
        elif kind in ("draw","inner"):
            op=a[0] if kind=="draw" else 6
            expr=f"lx_test_draw(op: {op},args: {literal('x'+a[-2])},expected: {literal('x'+a[-1])})"
        elif kind=="ppm":
            expr=f"lx_test_ppm(k: {a[0]},w: {a[1]},h: {a[2]},expected: {literal(a[3])})"
        elif kind=="reply":
            expr=f"lx_test_reply(kind: {a[0]},payload: {a[1]},text: {literal(a[2])},expected: {literal(a[3])})"
        elif kind=="edit":
            expr=f"lx_test_edit(before: {literal(a[0])},name: {literal(a[1])},after: {literal(a[2])})"
        elif kind=="hit":
            n=len(a)-3
            body=f"  var v: FixedArray[i32, {max(1,n)}]=fixed_new()\n"
            body+="".join(f"  v[{i}]={x}\n" for i,x in enumerate(a[3:]))
            expr=f"lx_hit(x: f32_from_bits({a[0]}),y: f32_from_bits({a[1]}),controls: v.as_slice().take({n}))=={a[2]}"
            cases.append(body+"  return "+expr)
            continue
        elif kind=="remote":
            n=len(a)-6
            body=f"  var v: FixedArray[i32, {max(1,n)}]=fixed_new()\n"
            body+="".join(f"  v[{i}]={x}\n" for i,x in enumerate(a[6:]))
            expr=f"lx_nearest(d: {a[0]}, x: {a[2]}, y: {a[3]}, w: {a[4]}, h: {a[5]}, stops: v.as_slice().take({n}))=={a[1]}"
            cases.append(body+"  return "+expr)
            continue
        else:
            raise ValueError(row)
        cases.append("  return "+expr)
    return "".join(Path("oracle/"+n+".lsrk").read_text() for n in ("private","pixel_tests","state_tests"))+"".join(
        f"\npub fn test_lx_{i}() -> bool:\n{c}\n" for i,c in enumerate(cases))

def rust_literals():
    # Rust constants with no public observer, compared with K's bytes.
    src=(tree/"host/linux/src/answer.rs").read_text()
    text=re.search(r'let message = "([^"\\]+)"\.to_string\(\);',src)[1].encode()
    return f"""
pub fn test_lx_abandoned_text() -> bool:
  var msg: FixedArray[u8,{len(text)+8}]=fixed_new()
  let n=lx_abandoned(edit dst: msg.as_mut_slice())
  return n=={len(text)} and msg.as_slice().eq_at(0,{literal("x"+text.hex())})
"""

def check(code, data, reject=False):
    path = d/("probe.lsrk" if "probe" in sys.argv else "cases.lsrk")
    extra = rust_literals() if tree else ""
    path.write_text(code+replay(data)+extra)
    r = json.loads(run(laser,"test",path,"--json",reject=reject))
    # Report version 2 counts files that did not run as entry errors.
    assert not r.get("entry_errors"), r.get("entries")
    assert r["failed"] > 0 if reject else r["ok"] and r["passed"] > 0
    return r

def stock():
    # A clean copy keeps both the oracle and the original integration tests intact.
    root = d/"tree"
    assert tree and tree.is_dir() and root.resolve()!=tree and root.resolve() not in tree.parents
    if root.exists():
        shutil.rmtree(root)
    # Cargo may still have the previous adapted build.rs and library in
    # this target. Refresh just the files we replace, leaving the pinned
    # dependencies cacheable. The reference tree is never touched.
    shutil.copytree(tree,root,symlinks=True,
                    ignore=shutil.ignore_patterns(".git","target"))
    host = root/"host/linux"
    for file in host.rglob("*.rs"):
        if not file.is_symlink(): file.touch()
    examples = host/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copy("oracle/harvest.rs",examples)
    return root, examples

def cargo(root, *args):
    return run("cargo",*args,"--offline","--locked",
               "--config",'profile.dev.package.exact-linux.strip="debuginfo"',
               "--config",'profile.dev.package.exact-windows.strip="debuginfo"',cwd=root)

def executable(log, name):
    return next(row["executable"] for row in map(json.loads, log.splitlines())
                if row.get("executable") and row["target"]["name"]==name)

def test_results(root, name):
    log=cargo(root,"test","-p","exact-"+name,"--message-format=json")
    lines=log.splitlines()
    artifacts="\n".join(line for line in lines if line.startswith("{"))
    results="\n".join(line for line in lines if not line.startswith("{"))
    print(results,flush=True)
    actual=sorted(re.findall(r"^test (\w+) \.\.\. ok$",results,re.M))
    tests=root/"host"/name/"tests"
    wanted=sorted(case for f in tests.glob("*.rs") for case in
                  re.findall(r"#\[test\]\s*fn (\w+)",f.read_text()))
    assert wanted and actual==wanted,(actual,wanted)
    def contents(path):
        return {f.relative_to(path):f.read_bytes() for f in path.rglob("*") if f.is_file()}
    assert contents(tests)==contents(tree/"host"/name/"tests")
    return actual,artifacts

# These entries have direct public outputs in the stock harvest. A normal
# success with a changed value must reach the corresponding comparison.
# Select the output row too, so an unrelated later failure cannot count.
values = {
    "lx_chord": ("!out_ret","chord"), "lx_held": ("out_ret ^ 1","held"),
    "lx_bit": ("out_ret ^ 1","bit"), "lx_types": ("!out_ret","held"),
    # A refused search (high word 2) becomes no stop at all.
    "lx_nearest": ("if out_ret >> 32 > 1 { 0 } else { out_ret ^ 1 }","remote"), "lx_width": ("out_ret ^ 1","width"),
    "lx_scale": ("out_ret ^ 1","scale"), "lx_pixels": ("out_ret ^ 1","scale"),
    "lx_glyph": ("out_ret ^ 1","glyph"), "lx_opaque": ("out_ret ^ 1","colour"),
    "lx_fade_checked": ("out_ret ^ 1","colour"), "lx_empty": ("!out_ret","contains"),
}

# Outputs that are working space, not results. Perturbing them after the
# call tells nothing about whether the adapter uses K's answer.
SCRATCH = {"work", "stack"}

# A count whose low bit only grows the table needs a change that drops a byte.
# A paragraph's wrap limit moved by one pixel rarely moves a break: halve
# it, and change the scale in the high word.
CHANGED = {"lx_word_count": "out_ret - 1",
           "lx_paragraph": "(((out_ret >> 32) ^ 1) << 32) | u64::from(out_ret as u32 / 2)"}
# Bindings whose Rust original is a constant no public API shows: the
# private replay compares K's bytes with the Rust literal instead.
CONSTANT = {"lx_abandoned": "the message of a dropped Answer is a Rust string literal; "
            "the plan sees only that the call failed (test_lx_abandoned_text compares K's "
            "bytes with the literal read from the Rust tree)"}

def outputs(sig):
    return [n for n,_ in re.findall(r"(\w+): &mut \[(\w+)\]",sig) if n not in SCRATCH]

def vary_result(match):
    # Every binding can be told to return a changed answer: LX_ALTER=name
    # changes the return value, LX_ALTER=name:out flips a bit in every
    # element of each output slice after K wrote it.
    name, text = match[1], match[0]
    sig = text.split("{",1)[0]
    ret = re.search(r"-> Result<(\w+),",sig)[1]
    if name in values: changed = values[name][0]
    elif name in CHANGED: changed = CHANGED[name]
    elif ret == "bool": changed = "!out_ret"
    elif ret in ("f32","f64"): changed = "out_ret + 1.0"
    else: changed = "out_ret ^ 1"
    flip = "".join(f"for x in {n}.iter_mut() {{ *x ^= 1; }} " for n in outputs(sig))
    return text.replace("Ok(out_ret)", f"""
    // LX_TRACE marks each call on stdout, between the harvest rows.
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *TRACE.get_or_init(|| std::env::var("LX_TRACE").as_deref() == Ok("{name}")) {{
        println!("LX_CALL");
    }}
    static ALTER: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    match *ALTER.get_or_init(|| match std::env::var("LX_ALTER").as_deref() {{
        Ok("{name}") => 1, Ok("{name}:out") => 2, _ => 0 }}) {{
        1 => return Ok({changed}),
        2 => {{ {flip} }}
        _ => {{}}
    }}
    Ok(out_ret)""")

def require_results(harvest, tests, entries, bindings):
    rows=Path("oracle/vectors.txt").read_text().splitlines()
    sigs={m[1]:m[0] for m in re.finditer(r"^pub fn (lx_\w+)\(.*$",bindings.read_text(),re.M)}
    # A changed answer that makes a test hang is a changed outcome too.
    def altered(cmd, alter, var="LX_ALTER"):
        try:
            return subprocess.run(cmd,cwd=harvest[1],capture_output=True,text=True,timeout=60,
                                  env={**env,var:alter})
        except subprocess.TimeoutExpired:
            return subprocess.CompletedProcess(cmd,"timeout","","")
    # The harvest rows computed with at least one call to the binding.
    # A row may be printed in pieces, so a marker can fall inside it:
    # remove each marker and count the newlines before it.
    def called(name):
        parts=altered(harvest[0],name,"LX_TRACE").stdout.split("LX_CALL\n")
        seen,lines=set(),0
        for part in parts[:-1]:
            lines+=part.count("\n")
            seen.add(lines)
        assert "".join(parts).splitlines()==rows,name
        return sorted(seen)
    witnesses={}
    every={}
    # The direct public outputs: every row that calls the binding must
    # change when its answer changes, so an adapter that keeps Rust's
    # answer for some inputs fails here.
    for name,(_,kind) in values.items():
        actual=altered(harvest[0],name).stdout.splitlines()
        assert len(actual)==len(rows),name
        # Rows of its own kind; other kinds may call it on the way.
        visits=[i for i in called(name) if rows[i].startswith(kind+" ")]
        kept=[i for i in visits if actual[i]==rows[i]]
        every[name]=dict(rows=len(visits),unchanged=kept[:20],kind=kind)
        if visits and not kept:
            witnesses[name]=("harvest row",visits[0])
    # Every other visited binding: its output slices when it writes any,
    # otherwise its return value. The harvest must change, or a stock
    # test that compares against Rust's answer must fail.
    for name in sorted(set(entries)-set(values)-set(CONSTANT)):
        alter=name+":out" if outputs(sigs[name]) and name not in CHANGED else name
        r=altered(harvest[0],alter)
        visits=called(name)
        actual=r.stdout.splitlines()
        if r.returncode!="timeout" and len(actual)==len(rows):
            every[name]=dict(rows=len(visits),unchanged=[i for i in visits if actual[i]==rows[i]][:20])
        if r.returncode=="timeout" or actual!=rows:
            witnesses[name]=("harvest",alter)
            continue
        first=entries[name][1]
        for cmd in [first]+[c for c in tests if c!=first]:
            code=altered(cmd,alter).returncode
            if code:
                witnesses[name]=(Path(cmd[0]).name,alter,"hang" if code=="timeout" else "fail")
                break
    missing=sorted((set(entries)|set(values))-set(CONSTANT))
    missing=[n for n in missing if n not in witnesses]
    witnesses.update({n:("constant",why) for n,why in CONSTANT.items()})
    print("Changed results witnessed",len(witnesses),"discarded",missing,flush=True)
    evidence["result_rows"]=every
    print("Direct rows",{n:(every[n]["rows"],every[n]["unchanged"]) for n in values},flush=True)
    direct=[n for n in values if every[n]["unchanged"] or not every[n]["rows"]]
    assert not direct,("direct rows that kept the old answer",direct)
    assert not missing,("adapter discarded K result",missing)
    return witnesses

def integrate(root, examples):
    shutil.rmtree(examples)
    env["LX_CHECK_DIR"]=str(d)
    install(root,d)
    # The test-only copy of each generated binding has an early-return
    # fault selected by name. A normal run traces the first visit.
    bindings=examples.parent/"src/k.rs"
    def instrument(m):
        return m[0]+'''
    static REFUSE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *REFUSE.get_or_init(|| {
        eprintln!("LX_ENTRY @");
        std::env::var("LX_REFUSE").as_deref()==Ok("@")
    }) { return Err(LaserError::ContractViolation); }
'''.replace("@",m[1])
    raw=re.sub(r"^pub fn (lx_\w+)\(.*?^\}",vary_result,bindings.read_text(),flags=re.M|re.S)
    assert raw.count("static ALTER:")==len(re.findall(r"^pub fn lx_",raw,re.M))
    bindings.write_text(re.sub(r"^pub fn ((?:lx_|base_)\w+)\(.*\{$",instrument,
                               raw,flags=re.M))
    env.pop("LX_REFUSE",None)
    env.pop("LX_ALTER",None)
    # Run the stock build script from the pinned tree. Check the K build
    # machine separately, then use that same executable inside Cargo.
    evidence["build_script"]=compare_build(d,tree/"host/linux",bindings,run)
    counts={}
    for name in ["linux","windows"]:
        actual,log=test_results(root,name)
        if name=="linux":
            assert actual==evidence["stock_tests"]
            artifacts=log
        counts[name]=len(actual)
    evidence["integration"]=dict(**counts,passed=sum(counts.values()))
    examples.mkdir()
    shutil.copy("oracle/harvest.rs",examples)
    args=("-p","exact-linux","--message-format=json")
    builds=[cargo(root,"build","--example","harvest",*args),
            artifacts]
    witnesses={}
    harvest=None
    tests=[]
    for log in builds:
        for line in log.splitlines():
            row=json.loads(line)
            if not row.get("executable"): continue
            target=row["target"]
            if target["kind"]==["example"]:
                cmd=[row["executable"]]
            elif target["kind"]==["test"]:
                cmd=[row["executable"],"--nocapture","--test-threads=1"]
            else:
                continue
            r=subprocess.run(cmd,cwd=examples.parent,capture_output=True,text=True,check=True)
            if len(cmd)==1:
                assert r.stdout==Path("oracle/vectors.txt").read_text()
                harvest=(cmd,examples.parent)
            else:
                tests.append(cmd)
            for entry in re.findall(r"LX_ENTRY (\w+)",r.stderr):
                witnesses.setdefault(entry,(target["name"],cmd))
    assert witnesses
    for entry,(_,cmd) in sorted(witnesses.items()):
        r=subprocess.run(cmd,cwd=examples.parent,capture_output=True,text=True,
                         env={**env,"LX_REFUSE":entry},timeout=30)
        assert r.returncode and "ContractViolation" in r.stderr,(entry,cmd,r.stderr[-400:])
    called={n:witnesses[n][0] for n in sorted(witnesses)}
    evidence["result_use"]=require_results(harvest,tests,
        {n:w for n,w in witnesses.items() if n.startswith("lx_")},bindings)
    used=set()
    for path in (examples.parent/"src").rglob("*.rs"):
        if path!=bindings:
            used.update(re.findall(r"k::((?:lx_|base_)\w+)\(",path.read_text()))
    # Keep the obligation even if an adapter body is replaced with
    # a constant. Three internal helpers run through their K caller.
    exports=set(re.findall(r"^pub fn (lx_\w+)\(",bindings.read_text(),re.M))
    # lx_compile_font_within is the build's compiler at a smaller output
    # limit, called only by oracle/fonts.rs; the build calls lx_compile_font.
    oracle_only={"lx_compile_font_within"}
    assert oracle_only<=exports and not oracle_only&used
    expected=exports-set(evidence["build_script"]["bypass"])-{"lx_bdf","lx_held_codes","lx_physical","lx_pass"}-oracle_only
    missing=sorted((expected|used)-set(called))
    print("Bypass refusals",len(called),"unexercised",missing,flush=True)
    evidence["bypass"]=dict(refused=called,unexercised=missing,oracle_only=sorted(oracle_only))
    assert not missing,missing

def main():
    code = sources()
    if "probe" in sys.argv:
        rows = Path("oracle/vectors.txt").read_text().splitlines()
        limits = dict(session=1,atlas=1,progress=4,contains=125,bit=48,held=16,key=6,name=7,chord=80,remote=15,scale=10,
                      width=4,glyph=2,wrap=4,colour=6,snap=7,draw=6,inner=4,ppm=4)
        keep = []
        for row in rows:
            kind = row.split()[0]
            if limits.get(kind,0)>0 or row.startswith(("key 159 ","key 160 ","remote 3 ","bit 126 ","glyph 126 ","glyph 127 ")):
                keep.append(row)
                limits[kind]-=1
        check(code, "\n".join(keep))
        return
    fonts = Path("oracle/fonts.txt").read_text()
    if "replay" in sys.argv:
        check(code, Path("oracle/vectors.txt").read_text()+fonts)
        return
    evidence["mode"]="bench" if "bench" in sys.argv else "check"
    evidence["laser_sha256"]=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    evidence["source_sha256"]=hashlib.sha256(code.encode()).hexdigest()
    src = d/"linux.lsrk"
    src.write_text(code)
    build = json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",d,
                           "--static-lib",d/"liblx.a","--json"))
    evidence["rung1"] = dict(approved=build["lean_approved"],
                             residual=build["lean_total"]-build["lean_approved"])
    if "standalone" in sys.argv:
        print(evidence["rung1"])
        return
    evidence["rust"]=env["EXACT3_PIN"]
    evidence["rustc"]=run("rustc","--version").strip()
    assert evidence["rustc"].startswith("rustc 1.100.1 ")
    root, examples = stock()
    evidence["stock_tests"],_=test_results(root,"linux")
    artifacts = cargo(root, "build","-q","-p","exact-linux","--example","harvest","--message-format=json")
    libs = [json.loads(line) for line in artifacts.splitlines()]
    libm = next(path for row in libs if "libm@0.2.16" in row.get("package_id","")
                for path in row.get("filenames",[]) if path.endswith(".rlib"))
    data = run(executable(artifacts,"harvest"))
    vectors = Path("oracle/vectors.txt")
    assert vectors.read_text()==data
    if "integrate" in sys.argv:
        integrate(root,examples)
        return
    # Font vectors come from the verbatim stock build.rs body (checked
    # against the committed file below, once the font driver is built).
    evidence["rung2"] = check(code,data+fonts)
    evidence["vectors"] = len(data.splitlines())
    bad = d/"negative.lsrk"
    bad.write_text(negative_cases(code,replay,data+fonts))
    result = json.loads(run(laser,"test",bad,"--json",reject=True))
    assert result["failed"]==len(seeds) and not result["passed"],result
    assert not result.get("entry_errors"), result.get("entries")
    evidence["mutations"] = dict(refused=result["failed"],seeds=seeds)
    # Exercise the same replay in freestanding Wasm. Some distro Clangs
    # search only for the driver with their own major version suffix.
    major = re.search(r"version (\d+)",run("clang","--version"))[1]
    for name in ["wasm-ld", "wasm-ld-"+major]:
        if not shutil.which(name):
            shutil.copy("oracle/ld.py",d/name)
    env["PATH"]=str(d)+os.pathsep+env["PATH"]
    wasm = d/"linux.wasm"
    run(laser,"build",d/"cases.lsrk","--release","--lean","--target=wasm32","-o",wasm)
    evidence["wasm"] = int(run("node","oracle/wasm.js",wasm))
    assert evidence["wasm"]==evidence["rung2"]["passed"]
    for name in ["atlas","math"]:
        shutil.copy("oracle/"+name+".rs",d)
        extra=["--extern","libm="+libm] if name=="math" else []
        run("rustc","--edition=2021",d/(name+".rs"),"-L",d,"-l","static=lx",*extra,"-o",d/name)
    evidence["fonts"]=json.loads(whole_fonts(d,tree/"host/linux",run))
    assert run(d/"fonts","vectors")==fonts,"oracle/fonts.txt differs from the stock build.rs"
    evidence["font_vectors"]=len(fonts.splitlines())
    evidence["atlas"]=json.loads(run(d/"atlas",examples.parent/"fonts/born2bsportyv2-16.bdf"))
    evidence["math"]=json.loads(run(d/"math"))
    shutil.copy(d/"linux.rs",examples)
    shutil.copy("oracle/generated.rs",examples)
    log=run("cargo","rustc","--message-format=json","--offline","--locked","-p","exact-linux",
        "--config","profile.dev.package.exact-linux.opt-level=3",
        "--example","generated","--","-Copt-level=3","-L",d,cwd=root)
    evidence["generated"]=json.loads(run(executable(log,"generated")))
    # Frame drawing, inner, rectangle arithmetic, snap and the D-pad
    # search on generated inputs, Rust panics compared as refusals.
    shutil.copy("oracle/geometry.rs",examples)
    log=run("cargo","rustc","--message-format=json","--offline","--locked","-p","exact-linux",
        "--config","profile.dev.package.exact-linux.opt-level=3",
        "--example","geometry","--","-Copt-level=3","-L",d,cwd=root)
    evidence["geometry"]=json.loads(run(executable(log,"geometry")))
    if "bench" in sys.argv:
        shutil.copy("oracle/bench.rs",examples)
        with (examples/"bench.rs").open("a") as f:
            f.write('\n#[link(name="lx",kind="static")] unsafe extern "C" {}\n')
        log = run("cargo","rustc","--message-format=json","--offline","--locked","-p","exact-linux",
                  "--config","profile.dev.package.exact-linux.opt-level=3",
                  "--example","bench","--","-Copt-level=3","-L",d,cwd=root)
        samples = run(executable(log,"bench"))
        print(samples)
        assert len(samples.splitlines())==10
        (d/"oracle").mkdir(exist_ok=True)
        (d/"oracle/bench.txt").write_text(samples)
        evidence["bench"] = "oracle/bench.txt"

    integrate(root,examples)
    print("Evidence",d/"evidence.json",flush=True)
    (d/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main()
