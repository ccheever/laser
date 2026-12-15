"""Run in the crate directory. All transient files live below CARGO_TARGET_DIR."""
import collections
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

env = os.environ
laser = env["LASER"]
d = Path(env["S"])
target = Path(env["CARGO_TARGET_DIR"])
mode = sys.argv[1]
commands = []


def run(*args, cwd=None):
    command = list(map(str, args))
    commands.append(" ".join(command).replace(str(d), "$S").replace(laser, "laser").replace(str(target), "$CARGO_TARGET_DIR"))
    print(commands[-1][:160], flush=True)
    result = subprocess.run(command,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if result.returncode:
        if "bad_" not in command[-1]:
            print(result.stdout)
        raise subprocess.CalledProcessError(result.returncode,command,output=result.stdout)
    return result.stdout


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def replay(line):
    kind, *args = line.split(' ')
    if kind == 'adler':
        answer, data = args
        return f'return ab_adler32({literal(bytes.fromhex(data))})=={answer}'
    if kind == 'wav':
        rate, channels, data, answer = args
        return f'return ab_wav_case(src: {literal(bytes.fromhex(data))}, rate: {rate}, channels: {channels}, expected: {literal(bytes.fromhex(answer))})'
    if kind in ("solid", "block", "unblock", "image"):
        tag = ["solid","block","unblock","image"].index(kind)+1
        w, h, data, answer = args if tag==4 else [0,0,*args]
        return f'return ab_astc_case(kind: {tag}, w: {w}, h: {h}, src: {literal(bytes.fromhex(data))}, expected: {literal(bytes.fromhex(answer))})'
    if kind=="zlib":
        size, ok, data, answer=args
        return f'return ab_zlib_case(src: {literal(bytes.fromhex(data))}, n: {size}, success: {str(ok=="1").lower()}, expected: {literal(bytes.fromhex(answer))})'
    if kind in ("png","header"):
        seed,w,h,data,answer=args
        return f'return ab_png_case(src: {literal(bytes.fromhex(data))}, seed: {seed}, w: {w}, h: {h}, expected: {literal(bytes.fromhex(answer))}, header: {str(kind=="header").lower()})'
    def raw(arg):
        return literal(bytes.fromhex(arg))
    if kind=="near":
        index,word,names,offsets=args
        return f'return ab_near_case(word: {raw(word)}, names: {raw(names)}, offsets: {raw(offsets)}, want: {index})'
    if kind=="place":
        share,items,coords,used=args
        return f'return ab_place_case(data: {raw(items)}, coords: {raw(coords)}, counts: {raw(used)}, share: {share})'
    if kind=="resolved":
        return f'return ab_resolved_case(tags: {raw(args[0])}, expected: {raw(args[1])})'
    if kind=="facts":
        return f'return ab_facts_case(src: {raw(args[0])}, expected: {raw(args[1])})'
    if kind in ("json","uri","glb"):
        code,src,words,text,data=args
        return f'return ab_document_case(src:{raw(src)}, json:{str(kind=="json").lower()}, code:{code}, words:{raw(words)}, text:{raw(text)}, bytes:{raw(data)})'
    raise ValueError(kind)


def emit(rows):
    cases = {}
    for i, line in enumerate(rows):
        name = f"test_ab_{line.split()[0]}_{i}"
        cases[name] = f'@export_abi\npub fn {name}() -> bool:\n\t{replay(line)}\n'
    return cases


def rust(name):
    root = Path(env["RUST_TREE"]) / "game/asset-bake"
    profile = "release" if name == "bench" else "debug"
    flags = ["--release"] if profile == "release" else []
    run("cargo", "build", "--locked", "--offline", "-p", "exact-game-asset-bake", *flags, cwd=root)
    lib = target / profile
    shutil.copy(root / "tests/common/encode.rs", d)
    shutil.copy("oracle/zlib.rs",d)
    for part in ["gltf_json","gltf_document","gltf_accessor"]:
        shutil.copy(root/f"src/{part}.rs",d)
    shutil.copy("oracle/document.rs",d)
    table=Path("oracle/adapter/document.rs").read_text()
    (d/"messages.rs").write_text(table[table.index("pub const MESSAGES"):])
    f=(root/"src/facts.rs").read_text()
    (d/"other.rs").write_text(Path("oracle/other.rs").read_text()+f[f.index("fn make_pcm16_wav"):f.index("fn read_plant_life_barrel_glb")])
    png=(root/"tests/png.rs").read_text()
    body=png[png.index("const W:"):png.index("#[test]")]+png[png.index("fn rechunk"):png.index("#[test]\nfn every_hostile")]
    (d/"png.rs").write_text(Path("oracle/png.rs").read_text()+body)
    test = (root / "tests/astc_z1.rs").read_text()
    (d / "astc.rs").write_text(Path("oracle/astc.rs").read_text()+test[test.index('pub fn canonical_z1_image'):test.index('#[test]')])
    test = (root / 'tests/wav.rs').read_text()
    test = test[test.index('fn formats()'):].replace('#[test]', '')
    (d / 'wav.rs').write_text(Path('oracle/wav.rs').read_text()+test)
    shutil.copy(f"oracle/{name}.rs", d)
    (d/"adapter").mkdir(exist_ok=True)
    for f in ["wav","inflate","png"]:
        shutil.copy(f"oracle/adapter/{f}.rs",d/"adapter")
    deps = []
    for folder in [lib / "deps", *lib.glob("build/*/*/out")]:
        deps += ["-L", "dependency=" + str(folder)]
    run("rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes",
        d / (name + ".rs"), "--extern", f"exact_game_asset_bake={lib}/libexact_game_asset_bake.rlib",
        *deps, "-L", d, "-l", "static=bake", "-o", d / name)
    return run(d / name)


src = '\n'.join(re.sub(r'(?m)^from "fields.lsrk" import .*$', '', Path(p).read_text()) for p in Path('modules').read_text().split())
unit = d / "bake.lsrk"
unit.write_text(src)
helpers = "\n"+Path("oracle/replay.lsrk").read_text()
if mode == "replay":
    rows = gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode().splitlines()
    unit.write_text(src + helpers + '\n' + '\n'.join(emit(rows).values()))
    print(run(laser, "test", unit))
    sys.exit()
run(laser, "build", unit, "--release", "--lean", "--emit-abi", d / "abi",
    "--static-lib", d / "libbake.a")
if mode == 'k':
    sys.exit()
if mode == 'bench':
    print(rust("bench"))
    sys.exit()
report = dict(exact3=env["EXACT3_PIN"], laser=env["K_PIN"], host=platform.platform(),
              rustc=run("rustc", "--version").strip(), source_sha256=hashlib.sha256(src.encode()).hexdigest())
lean = {}
for arch in ["native64", "wasm32"]:
    v = json.loads(run(laser, "verify", unit, "--lean", "--target="+arch, "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n = v["lean_approved_sites"]
    lean[arch] = dict(functions=v["total_fns"], approved=n, residual=v["lean_total_sites"]-n)
report["1"] = dict(commands=commands[:], **lean)
commands.clear()
vectors = rust("vectors")
fixture = Path("oracle/vectors.gz")
if mode in ("harvest","portable"):
    fixture.write_bytes(gzip.compress(vectors.encode(), mtime=0))
assert gzip.decompress(fixture.read_bytes()) == vectors.encode(), "oracle drift"
cases = emit(vectors.splitlines())
suite = d / "suite.lsrk"
suite.write_text(src + helpers + '\n' + '\n'.join(cases.values()))
log = run(laser, "test", suite)
(d / "test.log").write_text(log)
print(log[-350:])
a, b = map(int, re.search(r'(\d+)/(\d+) passed', log).groups())
assert a == b == len(cases) > 0
run(laser, "build", suite, "--target=wasm32", "--lean", "--release", "-o", d / "suite.wasm")
wasm = int(run("node", "oracle/wasm.mjs", d / "suite.wasm"))
assert wasm == a
def subset(unit):
    # Keep complete function bodies. Prune unrelated entry points only for
    # mutation probes to avoid compiling the entire library for each edit.
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|(?=\n)))*')
    funcs = {m[1]: m[0] for m in decl.finditer(unit)}
    todo = [key for key in funcs if key.startswith('test_ab_')]
    seen = set()
    while todo:
        key = todo.pop()
        if key not in seen:
            seen.add(key)
            todo.extend(n for n in re.findall(r'\b(\w+)\(',funcs[key]) if n in funcs)
    return decl.sub('',unit)+'\n'+'\n'.join(body for k,body in funcs.items() if k in seen)+'\n'


mutants = []
for group, before, after in [
        ("json","if b==110:", "if b==111:"),
        ("uri","if s[p+3]==61: pad=1","if s[p+3]==60: pad=1"),
        ("glb","if p!=20: return 44","if p==20: return 44"),
        ("near", "return a[i]<b[i]", "return a[i]>b[i]"),
        ("facts", "s==32767 or", "s==32766 or"),
        ("resolved", "dst[0]=first", "dst[0]=3"),
        ("place", "places[idx*3]=next-1","places[idx*3]=next"),
        ("header", "b.len!=13:", "b.len!=12:"),
        ("zlib", "if sym==256: return 0", "if sym==256: return 1"),
        ("solid", "dst[1]=253", "dst[1]=252"),
        ("wav", "-128)*256", "-128)*255"),
        ("adler", "b+=a", "b+=1"),
]:
    bad = d / f"bad_{group}.lsrk"
    assert src.count(before)==1
    probes = [code for key,code in cases.items() if key.startswith("test_ab_"+group+"_")]
    probe = probes[-1] if group=="place" else probes[0]
    mutant = src.replace(before, after, 1) + helpers + '\n' + probe
    bad.write_text(subset(mutant))
    try:
        run(laser, "test", bad)
    except subprocess.CalledProcessError as err:
        if "FAIL test_ab_" not in err.output:
            print(err.output)
            raise
        mutants.append(before)
    else:
        raise RuntimeError("survived " + before)
report["2"] = dict(commands=[cmd.split(" -L ")[0] for cmd in commands], parity=a, wasm=wasm,
                   vectors=collections.Counter(row.split()[0] for row in vectors.splitlines()),
                   refused=mutants, vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
generated=rust("fuzz").splitlines()
assert len(generated)==4
for name,line in zip(["wav","zlib","size","png"],generated):
    accepted,refused=map(int,line.split())
    assert accepted+refused==1000000 and min(accepted,refused)>0
    report["2"]["generated_"+name]=dict(accepted=accepted,refused=refused)
report["2"]["commands"].extend(["rustc oracle/fuzz.rs (linked stock and K)", "$S/fuzz"])
if mode=="portable":
    report["3"] = dict(commands=[], tests=0)
    (d/"portable.json").write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(report,indent=2))
    sys.exit()
tests = json.loads(run(sys.executable, "oracle/adapter/run.py"))
report["3"] = dict(mixed=True, packages=tests)
Path("evidence.json").write_text(json.dumps(report, indent=2) + '\n')
assert all(item["exit_code"]==0 and item["passed"]>0 for item in tests.values())
