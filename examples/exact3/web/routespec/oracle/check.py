from pathlib import Path
import os, sys, json, subprocess, shutil, re, platform, random, shlex

env = os.environ
work = Path(env["TMPDIR"])
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
report = dict(compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"], host=platform.platform())
stage = report["rung1"] = dict(commands=[])


def clean(s):
    for key in ["LASER", "TMPDIR", "RUST_TREE", "HOME"]:
        if env.get(key):
            s = s.replace(env[key], "$"+key)
    return s


def run(*args, reject=False, **kw):
    cmd = clean(shlex.join(list(map(str, args))))
    stage["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, text=True, capture_output=True, **kw)
    log = clean(p.stdout+p.stderr)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+"\n"+log[-3500:])
    return log


def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'


def split_oracle():
    web = Path(env["RUST_TREE"])/"web"
    src = (web/"src/route_codec.rs").read_text()
    (work/"split_item.rs").write_text(re.search(r'pub\(crate\) fn split_parts.*?\n}', src, re.S)[0])
    shutil.copy("oracle/split.rs", work)
    run("rustc", "--edition=2021", "-O", work/"split.rs", "-o", work/"split")
    patterns = ["", "/", "//", "///a//", "/:id", "a//:", "é/🙂", "/a/"]
    for name in ["src/route_codec_tests", "tests/route_conformance", "tests/declarative_routing_1209"]:
        patterns += re.findall(r'"(/[^"\n\\?#]{0,70})"', (web/(name+".rs")).read_text())
    rng = random.Random(1212)
    patterns += [''.join(rng.choices('/:ab', k=rng.randrange(15))) for _ in range(20)]
    patterns = sorted(set(patterns))
    lines = run(work/"split", input=''.join(p+'\n' for p in patterns)).splitlines()
    assert len(lines)==2*len(patterns)
    vectors = [[s, i%2, json.loads(answer)] for i,answer in enumerate(lines) for s in [patterns[i//2]]]
    path = Path("oracle/split.json")
    if mode=="harvest":
        path.write_text(json.dumps(vectors, separators=(',',':'))+'\n')
    assert json.loads(path.read_text())==vectors
    stage["split_vectors"]=len(vectors)
    tests=[]
    for i,(s,f,spans) in enumerate(vectors):
        tests.extend([f'pub fn test_web_routespec_split_{i}() -> bool:',
                      f'\tvar buf: FixedArray[u32, {max(1,2*len(spans))}]=fixed_new()',
                      f'\tif web_routespec_split(pattern: {literal(s.encode())}, fallback: {f}, edit spans: buf.as_mut_slice())!={len(spans)}: return false'])
        for j,(at,n) in enumerate(spans):
            tests.append(f'\tif buf[{2*j}]!={at} or buf[{2*j+1}]!={n}: return false')
        tests.append('\treturn true')
    return '\n'.join(tests)+'\n'


def check():
    global stage
    src = work/"routespec.lsrk"
    shutil.copy("../types.lsrk",work)
    latest = sorted(Path("../../base/snapshot").glob("[0-9]*"))[-1]
    for p in Path("vendor/base").glob("*/*.lsrk"):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,"matches base",latest.name)
        shutil.copy(p,work)
    src.write_text(Path("split.lsrk").read_text())
    run(laser,"check",src)
    stage["lean"]=run(laser,"verify",src,"--lean")[:550]
    print(stage["lean"])
    print(run(laser,"build",src,"--release","--lean","--static-lib",work/"libroutespec.a","--emit-abi",work/"abi")[-500:])
    print(run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"routespec.wasm")[-400:])
    if mode=="build": return
    stage=report["rung2"]=dict(commands=[])
    report["rustc"]=run("rustc","--version").strip()
    replay = work/"replay.lsrk"
    tests=split_oracle()
    shutil.copy("oracle/bench.rs",work)
    run("rustc","--edition=2021","-O",work/"bench.rs","-L",work,"-l","static=routespec","-o",work/"bench")
    stage["baseline"]=run(work/"bench")
    print(stage["baseline"])
    if mode=="bench": return
    body = src.read_text()+"\n"+tests+Path("oracle/refusal.lsrk").read_text()
    replay.write_text(body)
    result = run(laser,"test",replay)
    print(result[-400:])
    stage["result"]=result[-250:]
    mutant = work/"fault.lsrk"
    mutant.write_text(body.replace("pattern[start]==47","pattern[start]!=47",1))
    stage["mutation"]=run(laser,"test",mutant,reject=True)[-350:]


try:
    check()
except Exception as err:
    report["failure"]=clean(str(err))
    raise
finally:
    if mode in ("harvest","check"):
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
