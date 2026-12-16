import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from adapter import install,workspace,challenge
import integration, receipts, collections
import linker, stage, providers, replay as vectors_k

here = Path.cwd()
env = os.environ
laser = env["LASER"]
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "runtime-cases"
work.mkdir(exist_ok=True, parents=True)
cli = Path(env.get("RUST_TREE",work/"no-rust")).resolve() / "contract/cli"
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
report = {"host": platform.platform(), "machine": platform.machine(), "commands": []}

def run(label, command, cwd=work, **kw):
    args=[str(a).replace(str(here.parent.parent),"$CONTRACT").replace(str(work), "$WORK").replace(
        str(cli), "$CLI").replace(laser, "$LASER").replace(env["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR") for a in command]
    if "--wasm-export" in args:
        args=args[:args.index("--wasm-export")]+["--wasm-export laser_<each runtime case>",*args[-3:]]
    report["commands"].append([label,*args])
    p = subprocess.run(command, cwd=cwd, text=True, capture_output=True, **kw)
    (work / (label+".log")).write_text(p.stdout + p.stderr)
    if p.returncode:
        print((p.stdout+p.stderr)[-3500:], file=sys.stderr)
        raise SystemExit(f"{label} failed ({p.returncode})")
    return p.stdout

def rust(adapted=None):
    artifacts = adapted or run("cargo", ["cargo", "test", "--offline", "--locked", "-p", "contract",
                    "--test", "behavior", "--test", "it", "--no-run", "--message-format=json"], cli,
                    env=dict(env,CARGO_TARGET_DIR=str(work/"oracle-target")))
    libs = {}
    deps = work / "deps"
    if deps.exists(): shutil.rmtree(deps)
    deps.mkdir()
    for line in artifacts.splitlines():
        item = json.loads(line)
        if item["reason"] != "compiler-artifact": continue
        for f in map(Path, item["filenames"]):
            if f.suffix not in (".rlib", ".so", ".dylib"): continue
            dst = deps / f.name
            if not dst.exists(): dst.symlink_to(f)
            libs[item["target"]["name"]] = dst
    shutil.copy("oracle/harvest.rs",work)
    names = stage.stage(work,cli)
    cmd = ["rustc", "--test", "--edition=2024", "harvest.rs", "-Ldependency=deps"]
    for name, path in sorted(libs.items()):
        if name.startswith("exact_") or name in ("contract", "contract_syntax", "contract_lower", "sha2", "serde_json"):
            cmd += ["--extern", f"{name}=deps/{path.name}"]
    root=cli if not adapted else work/"tree/contract/cli"
    if adapted: cmd+=["-Ldependency=."]
    run("link_adapted" if adapted else "link", cmd, env=dict(env, CARGO_MANIFEST_DIR=str(root)))
    trace = work/("adapted.trace" if adapted else "trace")
    trace.unlink(missing_ok=True)
    result = run("harvest_adapted" if adapted else "harvest", ["./harvest", "--test-threads=1"], env=dict(env, TRACE=str(trace)))
    report["rust_cases"] = int(re.search(r"(\d+) passed",result)[1])
    assert report["rust_cases"]==len(names)
    assert set(names)=={json.loads(line)[0] for line in trace.read_text().splitlines()}
    if not adapted: vectors_k.harvest_lex(trace.read_text(),work,run,libs,mode)
    return trace.read_text()

def array(name, data):
    return [f"var {name}: FixedArray[u32,{max(1,len(data))}]=fixed_new()"] + [
        f"{name}[{i}]={x}" for i,x in enumerate(data) if x]

def scene(nodes, children, expected):
    lines = array("nodes", nodes) + array("kids", children)
    lines += ["var result: FixedArray[u32,3]=fixed_new()",
              f"let ok=cli_runtime_scene(nodes: nodes.as_slice().take({len(nodes)}), children: kids.as_slice().take({len(children)}), edit result: result.as_mut_slice())"]
    if expected is None: return lines+["return not ok and result[0]==0 and result[1]==0 and result[2]==0"]
    return lines+["return ok"+"".join(f" and result[{i}]=={x}" for i,x in enumerate(expected))]

def replay(trace,groups=None):
    providers.local(work)
    decision = linker.probe(work)
    report["linker"] = decision
    opts=linker.test_env(work,decision)
    seed=Path('oracle/seed.jsonl').read_text()
    suites=vectors_k.cases(trace+seed,scene,groups)
    suites['driver']=''
    if not groups or 'lex' in groups:
        import zlib
        (work/'lex.lsrk').write_text(providers.syntax(False))
        suites['lex']=vectors_k.lexical(zlib.decompress(Path('oracle/lex.zlib').read_bytes()))
    if not groups or 'selection' in groups:
        loc=work/'locations'
        for f in loc.glob('*.lsrk'):
            if f.name!='loc.lsrk':shutil.copy(f,work)
        (work/'selection.lsrk').write_text((loc/'loc.lsrk').read_text())
    report['replay']={}
    for group,cases in suites.items():
        if groups and group not in groups: continue
        src=(work/(group+'.lsrk')).read_text()
        helper=Path('oracle')/(group+'.lsrk')
        if helper.exists(): src+='\n'+helper.read_text()
        src+=cases
        file=group+'_replay.lsrk'
        (work/file).write_text(src)
        names=re.findall(r'^pub fn (test_cli_runtime_cases_\w+)\(',src,re.M)
        r=json.loads(run('test_'+group,[laser,'test',file,'--pilot-fuel','200000000','--json'],env=opts))
        linker.tested(r,file)
        assert sorted(re.findall(r"^(?:pub )?fn (test_\w+)\(",src,re.M))==sorted(t["name"] for t in r["entries"][0]["tests"])
        data=report['replay'][group]={k:r[k] for k in ("arms","passed","failed")}
        print(group,data,flush=True)
        if mode=='fast': continue
        exports=[arg for n in names for arg in ['--wasm-export','laser_'+n]]
        wasm=group+'_replay.wasm'
        k=verified('wasm_'+group,file,['--target=wasm32',*(['--wasm-ld-arg','-zstack-size=4194304'] if group not in ('driver','selection') else []),*exports,'-o',wasm])
        data['wasm']=int(run('run_'+group,['node',here/'oracle/wasm.js',wasm]))
        assert data['wasm']==len(names)

def verified(label,file,args):
    data=json.loads(run(label,[laser,'build',file,'--release','--lean',*args,'--json']))
    assert data["ok"] and data["verification_mode"]=="lean4"
    report[label]={k:data[k] for k in ("lean_total","lean_approved")}
    report[label]["residual"]=data["lean_total"]-data["lean_approved"]

def build():
    providers.local(work)
    for name in ('driver','scene','lookup','preorder'):
        verified('native_'+name,name+'.lsrk',['--target=native64','--emit-abi','abi','--static-lib','lib'+name+'.a'])

def generated():
    shutil.copy("oracle/generated.rs",work)
    run("build_generated",["rustc","-O","--edition=2024","generated.rs","-Lnative=.","-lstatic=lookup"])
    totals=list(map(int,run("generated",["./generated"]).split()))
    print('Generated lookup results',totals,flush=True)
    assert len(totals)==3 and all(totals) and sum(totals)>=1_000_000
    report["generated_lookup"]=dict(seed="0xc1057e57",matched=totals[0],short=totals[1],invalid=totals[2])

    shutil.copy("oracle/forests.rs",work)
    run("build_forests",["rustc","-O","--edition=2024","forests.rs","-Lnative=.","-lstatic=preorder"])
    ok,short,depth=map(int,run("forests",["./forests"]).split())
    assert ok+short>=1_000_000 and ok and short and depth>=100_000
    report["generated_preorder"]=dict(seed="0x24129a17",matched=ok,short=short,chain=depth,roots=depth)
    print('Generated forest results',report["generated_preorder"],flush=True)

def bench():
    data=next(json.loads(line)[1][1:] for line in Path("oracle/vectors.jsonl").read_text().splitlines()
              if json.loads(line)[1][0]=="scene")
    (work/'scene_data.rs').write_text('('+','.join(str(x) for x in data)+')')
    shutil.copy("oracle/bench.rs",work)
    run("build_bench",["rustc","--edition=2024","-O","bench.rs","-Lnative=.","-lstatic=scene"])
    samples=run("bench",["./bench"])
    result="pair,implementation,ns_per_million\n"+samples
    print(result)
    return result

def save():
    r=report.get('replay')
    if r:
        report['rungs']={
            '1':{'native_lean_builds':sum('lean_total' in row and not name.startswith('wasm_')
                 for name,row in report.items() if isinstance(row,dict))},
            '2':{'rust_tests':report['rust_cases'],'observations':sum(report['observations'].values()),
                 'per_arm':sum(row['passed'] for row in r.values()),'wasm':sum(row['wasm'] for row in r.values()),
                 'mutations':sum(row['tried'] for row in report['mutations'].values()),
                 'refused':sum(row['refused'] for row in report['mutations'].values())},
            '3':{'passed':report.get('integration',{}).get('rung3_passed',False),
                 'gate':'stock and adapted suites must both pass for rung 3'}
        }
    # The aggregate CLI runner compares these fields across all groups.
    report['compiler_pin']=re.search(r'git=([a-f0-9]+)',report['compiler'])[1]
    report['exact3_pin']=report['exact3']
    report['rustc_version']=report['rustc']
    assert report['compiler_pin']==env['K_PIN'] and report['exact3_pin']==env['EXACT3_PIN']
    # Keep each argv together so that command details do not bury the results.
    commands='[\n    '+',\n    '.join(map(json.dumps,report['commands']))+'\n  ]'
    result=json.dumps(dict(report,commands=None),indent=2)
    (work/"evidence.json").write_text(result.replace('"commands": null','"commands": '+commands,1)+"\n")

def inventory():
    import csv
    rows=list(csv.DictReader(Path('coverage.csv').open()))
    counts=collections.Counter(
        row['rust_path'] for path in Path('../../..').rglob('coverage.csv')
        for row in csv.DictReader(path.open()) if 'rust_path' in row)
    for row in rows:
        path=row['rust_path']
        assert counts[path]==1,(path,counts[path])
        data=(cli.parents[1]/path).read_bytes()
        assert int(row['rust_lines'])==data.count(b'\n'),path
        assert row['kind']=='test' and row['status']=='replayed' and row['rung']=='2',path
        assert all(Path(name).is_file() for name in row['k_paths'].split()),path
    report['inventory']={row['rust_path']:int(row['rust_lines']) for row in rows}

def integrated():
    env['EXACT_ROOT']=str(work/'tree')
    out=report["integration"]={'EXACT_ROOT':'$WORK/tree'}
    tree=Path(env['RUST_TREE']).resolve()
    workspace.prepare(tree,work/'tree')
    out["stock"]=integration.suite(work,"stock",dict(env))
    save()
    install.install(work,run)
    opts=install.options(work)
    artifacts,focus=integration.focused(work,opts,run,report['test_names'])
    out["focused"]=focus
    adapted=rust(artifacts)
    assert adapted==Path("oracle/vectors.jsonl").read_text(),"adapted observations changed"
    out["trace_equal"]=len(adapted.splitlines())
    out['skips_refused']=integration.controls(work,opts,focus)
    save()
    out['adapted']=integration.suite(work,'adapted',opts)
    integration.compare(out)
    save()
    entries=challenge.inject(work)
    control_artifacts,control=integration.focused(work,opts,run,report['test_names'])
    assert rust(control_artifacts)==adapted
    assert focus['bindings']==control['bindings']
    out['stock_substitutions_refused']=challenge.verify(work,opts,control,entries)
    save()
    print('Evidence',work/'evidence.json',flush=True)
    if out['only_adapted'] or out['extra_targets'] or out['adapted']['aborts']!=out['stock']['aborts']:
        raise SystemExit("see integration differences in evidence.json")

def differential():
    vectors=Path("oracle/vectors.jsonl")
    report.update(exact3=env["EXACT3_PIN"],rustc=run("rustc",["rustc","--version"]).strip())
    inventory()
    trace=rust()
    if mode=="capture":
        (work/"vectors.jsonl").write_text(trace)
        sys.exit()
    assert trace==vectors.read_text(),"Rust observations changed, inspect $WORK/trace"
    report["observations"]=dict(collections.Counter(json.loads(x)[1][0] for x in trace.splitlines()))
    report["test_names"]=sorted({json.loads(x)[0] for x in trace.splitlines()})
    shutil.copy('oracle/seed.rs',work)
    run('compile_seed',['rustc','--edition=2024','seed.rs'])
    extra=run('seed',['./seed'])
    assert extra==Path('oracle/seed.jsonl').read_text()
    report['seed']=dict(value='0x8452c501',vectors=len(extra.splitlines()))
    source_names={json.loads(line)[0] for line in trace.splitlines() if list(vectors_k.sources(line))}
    assert source_names==set(report['test_names']),set(report['test_names'])-source_names
    report['cases_with_sources']=len(source_names)
    providers.prepare(work,run,report)
    build()
    verified('native_loc','locations/loc.lsrk',['--target=native64','--static-lib','locations/libloc.a'])
    generated()
    replay(trace)
    report['mutations']=receipts.verify(work,['driver','scene','lookup','preorder'])
    import csv
    with open('mutation-survivors.tsv') as handle:
        allowed={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(handle,delimiter='\t') if r['reason']}
    for group,stats in report['mutations'].items():
        for row in stats['survivors']:
            assert (group+'.lsrk',row['line'],row['was'],row['became']) in allowed,row
    save()

if __name__ == "__main__":
    report["compiler"] = run("compiler",[laser,"--version"]).strip()
    assert env["K_PIN"] in report["compiler"]
    if mode == "audit":
        groups=sys.argv[2:] or ["driver","lookup","scene","preorder"]
        replay(Path("oracle/vectors.jsonl").read_text(),groups)
        receipts.verify(work,groups)
        sys.exit()
    if mode == "bench":
        build()
        (work/"bench.csv").write_text(bench())
        sys.exit()
    if mode == "local":
        build()
        sys.exit()
    if mode in ('fast','trial'):
        replay(Path('oracle/vectors.jsonl').read_text(),sys.argv[2:])
        sys.exit()
    if mode == "install":
        install.install(work,run)
        sys.exit()
    if mode == "build":
        providers.prepare(work,run,report)
        build()
        sys.exit()
    if mode=="replay":
        providers.prepare(work,run,report)
        replay(Path("oracle/vectors.jsonl").read_text())
        sys.exit()
    if mode not in ["capture","check","differential"]: raise SystemExit("unknown check mode")
    differential()
    if mode=="check":
        integrated()
