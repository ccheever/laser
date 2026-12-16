"""Compare the original private helpers and the native, checked, Pilot and Wasm builds."""
from pathlib import Path
import library, integration, generated, mutations, bypass, count_check, style_stress
import csv, os, sys, json, platform, re, shutil, subprocess, hashlib

oracle = Path(__file__).resolve().parent
root = oracle.parent
env = os.environ
laser = env["LASER"]
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "lower_content"
work.mkdir(parents=True, exist_ok=True)
env["TMPDIR"] = str(work)
mode = (sys.argv[1:] or ["check"])[0]
commands = []

def run(args, cwd=work, failure=False, logfile=None,stdin=None):
    cmd = [str(x) for x in args]
    summary=cmd
    if "--wasm-export" in cmd:
        # The list is derived from the generated suite in source order.
        summary=cmd[:cmd.index("--wasm-export")]+["<all exported test_cl_wc_* functions>"]
    if "-L" in cmd:
        summary=cmd[:cmd.index("-L")]+["<cargo artifact paths>"]
    commands.append(" ".join(summary).replace(str(root),".").replace(str(work),"$work").replace(laser,"laser"))
    proc = subprocess.run(cmd, cwd=cwd,input=stdin, stdout=subprocess.PIPE, stderr=subprocess.STDOUT if logfile else subprocess.PIPE, text=True)
    output = proc.stdout+(proc.stderr or "")
    if logfile: logfile.write_text(output)
    if bool(proc.returncode) != failure:
        print(output[-4000:])
        sys.exit(f"{cmd[0]} {cmd[1:3]} returned {proc.returncode}")
    return proc.stdout if cmd[0]=="cargo" else output

def original(src, start, stop):
    return src[src.index(start):src.index(stop,src.index(start))]

def harvest():
    tree = Path(env["RUST_TREE"]).resolve()
    folder = tree/"contract/lower/src/warnings"
    src = (folder/"sounds.rs").read_text()
    # Private code is not exported by the crate. Compile the exact item text.
    items = original(src,"#[derive(Debug, PartialEq)]","pub(super) fn undeclared")
    items += original(src,"fn fits(","#[cfg(test)]")
    (work/"original.rs").write_text(items)
    spec = re.search(r'let kit = pieces\(("[^"]*")\)',src)[1]
    cases = re.findall(r'assert!\(!?fits\(&(kit|pieces\("[^"]*"\)), ("[^"]*")\)\);',src)
    assert len(cases)==src.count('assert!(')>0
    calls = ['add('+ (spec if p=='kit' else p[7:-1])+', '+path+');' for p,path in cases]
    (work/"harvest.rs").write_text('{\n'+'\n'.join(calls)+'\n}')
    rust = (oracle/"paths.rs").read_text()
    flags = []
    if mode=="extract":
        rust=rust.replace('use contract_lower as _;', '')
    else:
        raw=run(["cargo","build","--offline","--locked","-p","contract-lower","--release","--message-format=json"],tree)
        (work/"artifacts.jsonl").write_text(raw)
        libs={r["target"]["name"]:Path(f) for r in map(json.loads,raw.splitlines())
              if r['reason']=='compiler-artifact' for f in r["filenames"] if f.endswith((".rlib",".so",".dylib"))}
        for d in sorted({f.parent for f in libs.values()}):
            flags+=["-L","dependency="+str(d)]
        flags+=["--extern","contract_lower="+str(libs["contract_lower"])]
    if mode=="bench":
        flags+=["--cfg","bench","-L",".","-lstatic=content"]
    (work/"paths.rs").write_text(rust)
    run(["rustc","--edition=2021","-O","-Cpanic=abort","paths.rs",*flags])
    return run(["./paths"])

def literal(h):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(rows):
    tests=""
    for i,row in enumerate(rows):
        kind,a,b,expected=row.split("\t")
        assert kind=="fits"
        if i%16==0:
            tests+=f"\npub fn test_cl_wc_paths_{i}() -> bool:\n  facets no_gc, fuel\n"
        tests+=f"  if cl_warnings_sound_fits(pattern: {literal(a)}, path: {literal(b)})!={expected}: return false\n"
        if i%16==15 or i+1==len(rows):
            tests+="  return true\n"
    return tests

def parity(source, tests, name="suite", failure=False):
    path=work/(name+".lsrk")
    path.write_text(source+"\n"+tests)
    import test_report
    total,_=test_report.replay(run,laser,path.name,failure=failure,logfile=work/(name+".json"))
    assert total==tests.count("pub fn test_cl_wc_")+len(re.findall(r"^(?:pub )?fn test_\w+\(",source,re.M))>0
    return total

def coverage(tree):
    ledger=root/'coverage.csv'
    rows=list(csv.DictReader(ledger.read_text().splitlines()))
    files={r['rust_path'] for r in rows}
    assert len(files)==len(rows)
    ownership={name:0 for name in files}
    for path in root.parent.rglob('coverage.csv'):
        with path.open() as stream:
            for row in csv.DictReader(stream):
                name=row.get('rust_path')
                if name in ownership:ownership[name]+=1
    assert all(n==1 for n in ownership.values()),ownership
    totals={}
    for row in rows:
        name=row['rust_path']
        lines=(tree/name).read_bytes().count(b'\n')
        assert lines==int(row['rust_lines']),name
        assert all((root.parent/k).is_file() for k in row['k_paths'].split()),name
        assert row['kind']=='src' or row['status']!='complete',name
        group=totals.setdefault(row['rung'],dict(files=0,lines=0))
        group['files']+=1
        group['lines']+=lines
    return totals

def schema_copy():
    schema="kernel/schema/common.lsrk"
    local=root/"vendor/kernel/style/vendor"/schema
    # The parent stages contract/lower, base snapshots and num. Keep the
    # upstream digest as an independent check in that reduced layout.
    assert hashlib.sha256(local.read_bytes()).hexdigest()=="3393da470d36ebe872a14c305374b7acc26028eaa5f92e9250c6ca15ac843024"
    if (root.parents[2]/"kernel").is_dir():
        for upstream in [root.parents[2]/schema,root.parents[2]/"kernel/style/vendor"/schema]:
            assert local.read_bytes()==upstream.read_bytes(),upstream
    return local

def publish(evidence):
    report=json.dumps(evidence,indent=2)+"\n"
    (work/"evidence.json").write_text(report)
    # The aggregate runner removes the tracked report in its private
    # stage before launching this script and requires a fresh one there.
    if not (root/"evidence.json").exists():
        (root/"evidence.json").write_text(report)

def main():
    vectors=oracle/"vectors.tsv"
    visitors=oracle/"visitors.tsv"
    assert mode in ("bench","check","record","k","replay","extract")
    source=library.join(work)
    shared_hashes={m:hashlib.sha256((work/Path(m).name).read_bytes()).hexdigest() for m in library.modules}
    digest=lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    compiler=Path(shutil.which(laser))
    tool_hash=digest(compiler)
    version=run([laser,'--version']).strip()
    pin=re.search(r'\bgit=([0-9a-f]{40})\b',version)[1]
    assert pin==env["K_PIN"],(version,env["K_PIN"])
    rustc=run(["rustc","--version"]).strip()
    assert rustc.split()[1]==env['RUSTUP_TOOLCHAIN'],rustc
    checker=Path(shutil.which(env["LASER_LEAN_CHECK"]))
    lean_hash=digest(checker)
    base=root/"vendor/base"
    snapshots=root.parents[2]/"base/snapshot"
    snapshot=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    num="num/records.lsrk"
    num_copy=root/"vendor"/num
    assert digest(num_copy)=="72c896d56d31b4acf50c93c06acbe8516a075534c78ca0b020ec7190bac735d3"
    if (root.parents[2]/num).exists():
        assert num_copy.read_bytes()==(root.parents[2]/num).read_bytes()
    vendored=sorted(p for p in base.rglob("*") if p.is_file() and p.name!="SNAPSHOT")
    assert vendored
    for path in vendored:
        assert path.read_bytes()==(snapshot/path.relative_to(base)).read_bytes(),path
    print(f"Base {snapshot.name}: {len(vendored)} files matched",file=sys.stderr,flush=True)
    local=schema_copy()
    if mode in ("record","check"):
        tree=Path(env["RUST_TREE"]).resolve()
        inventory=coverage(tree)
        print("Harvesting contract-lower and exact-engine-origin",flush=True)
        control=integration.cargo(run,tree,work,True)
        canonical=integration.canonical(work)
        (work/"canonical.tsv").write_text(canonical)
        if mode=="record":
            visitors=work/"canonical.tsv"
        else:
            assert canonical==visitors.read_text(), "visitor oracle drift, see canonical.tsv"
    if mode=="bench":
        (work/"content.lsrk").write_text(source)
        run([laser,"build","content.lsrk","--release","--lean","--static-lib","libcontent.a","--emit-abi","abi"])
        print(harvest(),end="")
        return
    if mode not in ("k","replay"):
        live=harvest()
        if mode in ("record","extract"):
            vectors=work/"vectors.tsv"
            vectors.write_text(live)
        assert live==vectors.read_text(), "oracle drift"
    rows=vectors.read_text().splitlines()
    extra=visitors.read_text().splitlines()
    tests=replay(rows)+library.tests(extra,literal)
    total=parity(source,tests)
    if mode=="replay": return
    (work/"content.lsrk").write_text(source)
    build=run([laser,"build","content.lsrk","--release","--lean","--static-lib","libcontent.a","--emit-abi","abi"])
    print(build[:600],flush=True)
    approved,sites=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)',build).group().replace("LEAN ","").split()[0].split('/'))
    (work/"suite.lsrk").write_text(source+"\n"+tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    exports=[x for name in re.findall(r"pub fn (test_cl_wc_\w+)",tests) for x in ("--wasm-export","laser_"+name)]
    run([laser,"build","suite.lsrk","--release","--lean","--target=wasm32",*exports])
    print(run(["node",oracle/"wasm.js",len(exports)//2]),flush=True)
    mutant=source.replace("opened or at==last","opened or at!=last")
    assert mutant!=source
    parity(mutant,tests,"mutant",True)
    refused=mutations.verify(source,extra,literal,work,run,laser)
    shutil.copyfile(oracle/"native.rs",work/"native.rs")
    (work/"aria").write_text((root/"roles.lsrk").read_text().split('"')[1])
    run(["rustc","--edition=2021","-Awarnings","-O","native.rs","-L.","-lstatic=content"])
    native=run(["./native"],stdin=visitors.read_text())
    assert native.strip()==f"{len(extra)} native calls matched"
    print(native,flush=True)
    probes=bypass.verify(run,work,oracle,extra)
    print(f"{len(refused)} visitor faults and {len(probes)} skipped calls rejected",flush=True)
    if mode not in ("check","record"):
        import campaign
        campaign.verify(pin)
        return
    random,text=generated.compare(run,tree,work,source,laser,oracle)
    scoped=count_check.compare(run,tree,work,oracle)
    styles=style_stress.compare(run,tree,work,oracle)
    print("Testing the K adapter",flush=True)
    integrated=integration.cargo(run,tree,work,False)
    fixtures=sum((oracle/f).read_text().count("#[test]") for f in ["fixtures.rs","count_cases.inc","boundaries.inc"])
    assert control["origin"]==integrated["origin"]
    assert control["lower"]["passed"]==integrated["lower"]["passed"]+fixtures
    assert control["lower"]["ignored"]==integrated["lower"]["ignored"]
    assert digest(compiler)==tool_hash and digest(checker)==lean_hash, "tools changed during check"
    assert source==library.join(work), "input changed during check"
    assert all(digest(work/Path(m).name)==h for m,h in shared_hashes.items()), "shared service changed during check"
    import campaign
    sample=campaign.verify(pin)
    evidence=dict(mutation_sample=sample,occurrences_sha256=shared_hashes['shared/occurrences.lsrk'],shared_sha256=shared_hashes,rust_pin=env["EXACT3_PIN"],compiler=pin,laser_version=version,rustc=rustc,
        host=platform.platform(),source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        compiler_sha256=tool_hash,checker_sha256=lean_hash,base_snapshot=snapshot.name,base_files=len(vendored),num_records_sha256=digest(num_copy),schema_sha256=digest(local),vectors_sha256=digest(vectors),visitors_sha256=digest(visitors),
        harvest=control,added_fixtures=fixtures,coverage=inventory,ledger_sha256=digest(root/"coverage.csv"),
        captured_calls=len((work/"live.tsv").read_text().splitlines()),
        rung1=dict(approved=approved,residual=sites-approved),
        rung2=dict(path_vectors=len(rows),visitor_vectors=len(extra),passed=total,wasm=len(exports)//2,
                   native=len(extra),path_fault_refused=True,visitor_faults_refused=refused,
                   bypasses_refused=probes,contrast=random,counts=scoped,styles=styles,text=text,channels_sha256=digest(oracle/"channels.tsv"),
                   scope_traces=len((oracle/"scopes.tsv").read_text().splitlines()),scope_vectors_sha256=digest(oracle/"scopes.tsv")),
        rung3=integrated,commands=commands)
    publish(evidence)

    print("Evidence written to",work/"evidence.json",flush=True)

if __name__=="__main__":
    main()
