"""Run the alias counterexample only inside Miri with strict provenance.

Use the real scalar lending decision and store operations. Miri's native
library ABI cannot pass the generated slice descriptors by value.
"""
import json
import ctypes
import time
import os
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent.parent
env = dict(os.environ)
root = Path(env['CARGO_TARGET_DIR']).resolve().parent
rust = Path(env.get('RUST_TREE') or (Path(env['LANE_ROOT'])/'rust'))
work = root/'store_miri'
work.mkdir(exist_ok=True)
env.update(CARGO_NET_OFFLINE='true', TMPDIR=str(work))
toolchain = '+'+env.get('MIRI_TOOLCHAIN','nightly-2026-08-21')
stock = rust/'game/store'
store = work/'store'
data = rust/'game/data'
env['STORE_BINDINGS'] = str(here/'oracle/adapter/exchange.rs')
env['STORE_EXCHANGE'] = str(work)
if 'MIRI_SYSROOT' not in env and sys.platform=='darwin':
    cached = Path.home()/'Library/Caches/org.rust-lang.miri'
    if (cached/'lib/rustlib').is_dir(): env['MIRI_SYSROOT'] = str(cached)
if 'MIRI_SYSROOT' not in env:
    raise RuntimeError('set MIRI_SYSROOT to the installed nightly Miri sysroot')
commands = []


def run(*args):
    commands.append(' '.join(map(str,args)).replace(str(work),'$WORK').replace(env['LASER'],'$LASER'))
    proc = subprocess.run(args, cwd=work, env=env, text=True,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if proc.returncode:
        raise RuntimeError(commands[-1]+'\n'+proc.stdout[-1500:])
    return proc.stdout


def stage():
    if store.exists(): shutil.rmtree(store)
    shutil.copytree(stock/'src',store/'src')
    # The lock includes only game/store and game/data. Miri runs the
    # original sound.rs as a standalone integration test.
    manifest=(here.parent/'oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    manifest=manifest.replace('../../../../../../rust/game/store','store').replace('../../../../../../rust/game/data',str(data))
    (work/'Cargo.toml').write_text(manifest)
    (store/'Cargo.toml').write_text('[package]\nname="exact-game-store"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nexact-game-data={path="'+str(data)+'"}\n')
    shutil.copyfile(here.parent/'oracle/Cargo.lock',work/'Cargo.lock')
    (work/'tests').mkdir(exist_ok=True)
    shutil.copyfile(stock/'tests/sound.rs',work/'tests/sound.rs')


def adapt():
    src=store/'src'
    path=src/'lending.rs'
    # Reuse the same runtime dispatch checked in the full query overlay.
    text=path.read_text()
    adapter=(here.parent/'query/oracle/adapter.py').read_text()
    start=adapter.index("    t = replace(t, '        if !self.store.alive(entity)")
    body=adapter[start:].split("'''")[1]
    i=text.index('        if !self.store.alive(entity)')
    j=text.index('        // SAFETY:',i)
    body=body.replace('match crate::k::gs_lend_read','let status = crate::k::gs_lend_read').replace(
        '.unwrap() {','.unwrap();\n        eprintln!("K_LEND_RESULT {status}");\n        match status {')
    path.write_text(text[:i]+body+text[j:])
    path=src/'lib.rs'
    text=path.read_text().replace('self.alive.has(entity.index) && self.generation(entity.index) == entity.generation',
        '''let live = self.alive.has(entity.index);
        let g = if live { self.generation(entity.index) } else { 0 };
        k::gs_allocator_matches(g, entity.generation, live).unwrap()''')
    path.write_text(text+'\n#[allow(dead_code, unused_imports)] mod k { include!(env!("STORE_BINDINGS")); }\n')
    path=src/'column.rs'
    text=path.read_text().replace('self.revision.get() + 1','crate::k::gs_advance(self.revision.get()).unwrap()')
    text=text.replace('self.prepared.get() != page || self.work().fault(Fault::PrepareEveryWrite)',
        'crate::k::gs_column_prepare(self.prepared.get() as u32, page as u32, self.work().fault(Fault::PrepareEveryWrite)).unwrap()')
    path.write_text(text)


def interpret(cmd, log, api):
    # Miri disallows native calls in strict mode. Use a scratch mailbox
    # so no Miri address or allocation is ever exposed to the library.
    word,wide,bit = ctypes.c_uint32,ctypes.c_uint64,ctypes.c_bool
    signatures = {
        'gs_allocator_matches': ([word,word,bit],bit),
        'gs_column_prepare': ([word,word,bit],bit),
        'gs_lend_read': ([word]*4+[bit]*4,word),
        'gs_advance': ([wide],wide),
    }
    req,resp=work/'request',work/'response'
    for path in (req,resp): path.unlink(missing_ok=True)
    trace=[]
    with log.open('w') as stream, subprocess.Popen(cmd,cwd=work,env=env,text=True,
            stdout=stream,stderr=subprocess.STDOUT) as task:
        while task.poll() is None:
            if not req.exists():
                time.sleep(.002)
                continue
            name,*args=req.read_text().split()
            req.unlink()
            types,output=signatures[name]
            entry=getattr(api,'laser_'+name)
            entry.argtypes=types+[ctypes.POINTER(output)]
            entry.restype=word
            result=output()
            assert len(types)==len(args)
            status=entry(*map(int,args),ctypes.byref(result))
            assert status==0,(name,status)
            answer=int(result.value)
            trace.append([name,*map(int,args),answer])
            (work/'answer').write_text(str(answer))
            (work/'answer').rename(resp)
    return task.returncode,trace


def check():
    stage()
    source=work/'guards.lsrk'
    source.write_text('\n'.join((here/p).read_text() for p in [
        '../types.lsrk','../base/page/table.lsrk','allocator.lsrk','change.lsrk','column.lsrk','../query/lending.lsrk']))
    archive=work/'libguards.a'
    run(env['LASER'],'build',source,'--release','--lean','--static-lib',archive,'--emit-abi',work/'abi','--json')
    lib=work/'guards.dylib'
    if sys.platform=='darwin':
        run('cc','-dynamiclib','-Wl,-force_load,'+str(archive),'-o',lib)
    else:
        run('cc','-shared','-Wl,--whole-archive',archive,'-Wl,--no-whole-archive','-o',lib)
    report=dict(commands=commands, toolchain=run('rustc',toolchain,'--version').strip())
    for mode in ['stock','adapted']:
        # copytree preserves old mtimes. Never reuse adapted objects for stock.
        env['CARGO_TARGET_DIR']=str(work/('target-'+mode))
        env['MIRIFLAGS']='-Zmiri-strict-provenance'
        if mode=='adapted':
            adapt()
            env['MIRIFLAGS']+=' -Zmiri-disable-isolation'
        for seed in [False, True]:
            name='seeded_current_copy_aliases_a_live_writer' if seed else 'lending_refuses_its_current_row'
            cmd=['cargo',toolchain,'miri','test','--offline','--locked','--test','sound',name,'--','--exact','--nocapture']
            if seed: cmd.append('--ignored')
            commands.append(env['MIRIFLAGS'].replace(str(work),'$WORK')+' '+' '.join(cmd))
            log=work/(mode+'-'+name+'.log')
            status,trace=interpret(cmd,log,ctypes.CDLL(str(lib)))
            output=log.read_text()
            if mode=='adapted':
                assert set(r[0] for r in trace)=={'gs_column_prepare','gs_allocator_matches','gs_advance','gs_lend_read'}, trace
                report['seeded_calls' if seed else 'control_calls']=trace
                assert ('K_LEND_RESULT '+('1' if seed else '461')) in output, output[-1600:]
            else:
                assert not trace and 'K_LEND_RESULT' not in output
            if seed:
                assert status and 'error: Undefined Behavior' in output and 'sound.rs:' in output, output[-1600:]
            else:
                assert not status and '1 passed;' in output, output[-1600:]
            print(mode,name,'expected UB' if seed else 'refused writer',flush=True)
            report[mode+'_'+name]='UB detected' if seed else 'passed'
    (here/'miri.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__': check()
