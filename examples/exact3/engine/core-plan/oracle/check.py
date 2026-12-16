"""Rebuild from the pin. All generated artifacts live under CARGO_TARGET_DIR."""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode=True
from trace import join, suite
from scalar import replay
from mutations import EDITS
from pins import pins
import parity_report
from schema import imported_owner

ROOT = Path.cwd()
RUST = Path(os.environ["RUST_TREE"]).resolve()
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
TARGET.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(dir=TARGET, prefix="cp_"))
os.environ["TMPDIR"] = str(WORK)
LASER = os.environ["LASER"]
os.environ["LASER_CACHE_DIR"] = str(Path(os.environ["LASER_CACHE_DIR"]).resolve() / "cp")
evidence = dict(**pins(RUST, LASER), rungs={str(i): [] for i in range(1,4)})
errors = []


def run(rung, *args, cwd=WORK, refusal=False, counts=None):
    cmd = [str(x) for x in args]
    parity = cmd[:2] == [LASER, "test"]
    if parity:
        cmd = parity_report.command(LASER, cmd[2])
    proc = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    description = shlex.join(cmd).replace(os.environ['CARGO_TARGET_DIR'], str(TARGET))
    for name, path in [('BUILD', WORK), ('PORT', ROOT), ('RUST_TREE', RUST),
                       ('CARGO_TARGET_DIR', TARGET), ('LASER', LASER)]:
        description = description.replace(str(path), '$'+name)
    entry = dict(command=description, cwd='$BUILD' if cwd == WORK else '$RUST_TREE',
                 exit=proc.returncode)
    if counts:
        entry.update(counts)
    output = proc.stdout
    m = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)', output)
    if m:
        good, total = [int(x) for x in m.groups() if x]
        entry.update(lean_approved=good, lean_residual=total-good)
    m = re.search(r'(\d+)/(\d+) passed', output)
    if m:
        entry.update(passed=int(m[1]), tests=int(m[2]))
    if parity:
        passed, total = parity_report.counts(output, proc.returncode, cwd, cmd[2])
        entry.update(passed=passed, tests=total, test_report_version=2)
        output = f"{cmd[2]} {passed}/{total} passed"
    if rung:
        evidence['rungs'][str(rung)].append(entry)
    if refusal:
        entry['mutation_refused'] = bool(parity and proc.returncode == 1 and passed < total)
        if not entry['mutation_refused']:
            errors.append(description)
            print(proc.stdout[-1500:])
    elif proc.returncode:
        print(proc.stdout[-3500:])
        raise RuntimeError(description)
    if 'passed' in entry or 'lean_approved' in entry:
        print(next((s for s in output.splitlines() if 'LEAN CHECKED' in s),
                   output.strip().splitlines()[-1]), flush=True)
    return output


def harness():
    build = run(2,'cargo','build','--offline','--locked','-p','exact-core-plan','--message-format=json',cwd=RUST)
    paths = []
    for line in build.splitlines():
        if line.startswith('{'):
            paths.extend(Path(x) for x in json.loads(line).get('filenames',[]) if x.endswith(('.rlib','.so','.dylib')))
    crate, = [f for f in paths if f.name.startswith('libexact_core_plan')]
    run(2,'rustc','--cfg','test','--edition=2024','-Adead_code','--extern',f'exact_core_plan={crate}',
        *sorted({f'-Ldependency={p.parent}' for p in paths}),ROOT/'oracle/index.rs','-o',WORK/'pinned',cwd=RUST)
    data = run(2,'./pinned')
    if data != (ROOT/'oracle/vectors.tsv').read_text():
        raise ValueError('pinned Rust answers or inputs changed')
    return data


def units(data):
    shutil.copy('types.lsrk',WORK)
    shutil.copy('index/units.lsrk',WORK)
    run(1,LASER,'build','units.lsrk','--release','--lean','--emit-abi','unitsabi','--static-lib','unitsabi/libunits.a')
    base = (WORK/'units.lsrk').read_text()
    suite,n = replay(data)
    (WORK/'units_test.lsrk').write_text(base+suite)
    run(1,LASER,'verify','units_test.lsrk','--lean')
    run(2,LASER,'test','units_test.lsrk',counts=dict(vectors=n))
    run(1,LASER,'build','units_test.lsrk','--release','--lean','--target=wasm32','-o','units.wasm')
    run(2,'node',ROOT/'oracle/wasm.js','units.wasm','test_cp_units',counts=dict(vectors=n))
    if sys.argv[1:] == ['replay']:
        return
    mutations(base,suite,{
        'negative': ('n<0.0','n<=0.0'), 'finite': ('!=0x7ff0000000000000','==0x7ff0000000000000'),
        'port': ('return 2','return 1'), 'empty_left': ('left==0.0: return before','left==0.0: return after'),
        'empty_right': ('right==0.0: return after','right==0.0: return before'),
        'clamp': ('middle<after','middle>after'), 'epoch': ('epoch==token.epoch','epoch==epoch'),
        'generation': ('generation==token.generation','generation==generation')})


def mutations(base,suite,edits):
    for name,(old,new) in edits.items():
        if base.count(old)!=1:
            raise ValueError(name)
        file = 'mut_'+name+'.lsrk'
        (WORK/file).write_text(base.replace(old,new)+suite)
        run(2,LASER,'test',file,refusal=True,counts=dict(seed=name))


def index(data):
    base=join()
    tests,n=suite(data)
    private=Path('oracle/private.lsrk').read_text()
    tests+=private
    (WORK/'idx.lsrk').write_text(imported_owner(base)+Path('index/owner.lsrk').read_text())
    (WORK/'trace.lsrk').write_text(base+tests)
    verified=run(1,LASER,'verify','trace.lsrk','--lean')
    if 'LEAN CHECKED' not in verified:
        raise ValueError('Lean verification failed')
    run(1,LASER,'build','idx.lsrk','--release','--lean','--owner','CpSizeIndex','--emit-abi','abi','--static-lib','abi/libcpindex.a')
    traces=len({row.split("\t")[1] for row in data.splitlines() if row.startswith("trace\t")})
    extra=len(re.findall(r"^pub fn test_",private,re.M))
    run(2,LASER,'test','trace.lsrk',counts=dict(operations=n, traces=traces, private=extra))
    result=evidence["rungs"]["2"][-1]
    if result.get("passed")!=traces+extra or result.get("tests")!=traces+extra:
        raise ValueError("missing index replay results")
    run(1,LASER,'build','trace.lsrk','--release','--lean','--target=wasm32','-o','trace.wasm')
    run(2,'node',ROOT/'oracle/wasm.js','trace.wasm','--suite','trace.lsrk',traces+extra,
        counts=dict(target="wasm32", operations=n, traces=traces, private=extra))
    run(2,'env',f'OUT_DIR={WORK}/abi','rustc','--cfg','test','--edition=2024',
        '-Adead_code',ROOT/'oracle/anchor_probe.rs','-Lnative=abi','-lstatic=cpindex','-o','anchor_probe')
    output=run(2,'./anchor_probe')
    samples,=re.findall(r"^(\d+) observer samples matched$",output,re.M)
    evidence['rungs']['2'][-1]['observer_samples']=int(samples)
    snapshots,=re.findall(r"^(\d+) fingerprints matched$",output,re.M)
    evidence['rungs']['2'][-1]['fingerprints']=int(snapshots)
    displays,=re.findall(r"^(\d+) error displays matched$",output,re.M)
    evidence['rungs']['2'][-1]['error_displays']=int(displays)
    cases,=re.findall(r'^(\d+) refused replacements matched$',output,re.M)
    evidence['rungs']['2'][-1]['cases']=int(cases)
    membership,=re.findall(r"^(\d+) membership operations matched$",output,re.M)
    evidence["rungs"]["2"][-1]["membership"]=int(membership)
    previews,=re.findall(r"^(\d+) interleaved previews matched$",output,re.M)
    evidence["rungs"]["2"][-1]["previews"]=int(previews)
    methods,=re.findall(r"^(\d+) measurement and geometry operations matched$",output,re.M)
    evidence["rungs"]["2"][-1]["methods"]=int(methods)
    run(2,'env',f'OUT_DIR={WORK}/abi','rustc','--cfg','test','--edition=2024',
        '-Adead_code','-Copt-level=2',ROOT/'oracle/sequences.rs','-Lnative=abi','-lstatic=cpindex','-o','sequences')
    output=run(2,'./sequences')
    samples,=re.findall(r'^(\d+) index calls (\d+) refusals (\d+) rollback requests$',output,re.M)
    calls,refusals,rollbacks=map(int,samples)
    if calls < 1_000_000 or min(refusals,rollbacks)==0:
        raise ValueError("missing index sequence results")
    evidence["rungs"]["2"][-1].update(calls=calls,refusals=refusals,rollbacks=rollbacks,seed="4914d6d3cc1ef891")
    return base, tests


def main():
    data=harness()
    units(data)
    base, tests = index(data)
    if sys.argv[1:] == ["replay"]:
        return
    def seeds():
        mutations(base, tests, EDITS)
        if errors:
            raise RuntimeError(errors)

    if len(sys.argv) > 1:
        seeds()
        return
    from integrate import integrated
    sys.path.insert(0, str(ROOT))
    from session.oracle.source import implementation, timer_owner, live_owner
    (WORK / 'timer.lsrk').write_text(timer_owner())
    run(1,LASER,'build','timer.lsrk','--release','--lean','--owner','CpTimerStore',
        '--symbol-prefix','cpt_','--emit-abi','timer_abi','--static-lib','timer_abi/libtimer.a')
    (WORK / 'live.lsrk').write_text(live_owner())
    run(1,LASER,'build','live.lsrk','--release','--lean','--owner','CpLiveStore',
        '--symbol-prefix','cpl_','--emit-abi','live_abi','--static-lib','live_abi/liblive.a')
    (WORK / 'session.lsrk').write_text(imported_owner(implementation()) + Path('session/owner.lsrk').read_text())
    run(1,LASER,'build','session.lsrk','--release','--lean','--owner','CpSession',
        '--symbol-prefix','cps_','--emit-abi','session_abi','--static-lib','session_abi/libsession.a')
    import regions
    regions.build(WORK, run, LASER)
    import host_provider
    host_provider.build(WORK, run, LASER)
    if int(os.environ.get("CARGO_BUILD_JOBS", "4")) > 2:
        seeds()
        integrated(WORK, RUST, TARGET, evidence["rungs"]["3"])
        return

    # The unmodified K library is now closed. Only mutate private copies.
    # Run one laser test at a time alongside the two-job Cargo build.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        native = pool.submit(integrated, WORK, RUST, TARGET, evidence["rungs"]["3"])
        seeds()
        native.result()


if __name__ == '__main__':
    if sys.argv[1:] == ['bench']:
        from bench import bench
        bench(WORK,RUST,LASER)
        sys.exit()
    if sys.argv[1:] not in ([], ["differential"], ["replay"]):
        sys.exit("usage: ./check.sh [differential|bench|replay]")
    try:
        main()
    except Exception as failure:
        evidence['failure']=str(failure)
        print('Build retained at',WORK)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        path="evidence.json"
        if sys.argv[1:] == ["replay"]:
            path="replay-evidence.json"
            evidence["scope"]="index replay only, excludes mutations and integration"
        (ROOT/path).write_text(json.dumps(evidence,indent=2)+'\n')
