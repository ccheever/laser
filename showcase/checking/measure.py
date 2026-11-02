#!/usr/bin/env python3
"""Serial guarded measurement, macOS, no dependencies.
Usage (repo root): python3 showcase/checking/measure.py TAG PACKAGE [--cold] [--gb N] -- COMMAND ...
Example: python3 showcase/checking/measure.py build-lz4 validator-lz4 --cold -- lake --no-cache build
Writes raw/cc0/TAG.{log,guard.txt,json,samples.jsonl,oleans.json}. The external
lane guard is required at ../_orch/lean-guard.py (override LEAN_GUARD_PATH).
--cold removes only PACKAGE/.lake/build; dependencies must be built first.
The command runs beneath the guard and /usr/bin/time -l. An inner runner also
records wait4 RSS and exit status because time -l's sysctl is denied here.
CC0_DEADLINE_UTC optionally bounds every nested measurement.
All elapsed clocks are monotonic; olean mtimes are filesystem wall clocks.
"""
import argparse, ctypes, datetime, hashlib, json, os, shutil, signal, struct
import subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / 'raw/cc0'
LIB = ctypes.CDLL('/usr/lib/libproc.dylib', use_errno=True)

def tree(pid):
    found, todo = [], [pid]
    while todo:
        n = todo.pop()
        if n in found:
            continue
        found.append(n)
        buf = (ctypes.c_int * 2048)()
        if LIB.proc_listchildpids(n, buf, ctypes.sizeof(buf)) > 0:
            todo.extend(p for p in buf if p > 0)
    return found

def sample(pid):
    buf = ctypes.create_string_buffer(4096)
    used = 0
    if LIB.proc_pid_rusage(pid, 2, buf) == 0:
        used = struct.unpack_from('Q', buf.raw, 64)[0]
    path = ctypes.create_string_buffer(4096)
    LIB.proc_pidpath(pid, path, 4096)
    return {'pid': pid, 'rss': used, 'exe': path.value.decode(errors='replace')}

def runner(args):
    out, *cmd = args
    start = time.monotonic()
    p = subprocess.Popen(cmd)
    _, status, usage = os.wait4(p.pid, 0)
    rc = os.waitstatus_to_exitcode(status)
    Path(out).write_text(json.dumps({'command_rc': rc, 'command_seconds': time.monotonic()-start,
                                    'wait4_maxrss_bytes': usage.ru_maxrss}, indent=2))
    return rc

def main():
    if len(sys.argv)>1 and sys.argv[1]=='--runner':
        return runner(sys.argv[2:])
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument('tag'); a.add_argument('package')
    a.add_argument('--seconds', type=float, default=None)
    a.add_argument('--cold', action='store_true'); a.add_argument('--gb', default=32, type=float)
    opts, cmd = a.parse_known_args()
    if cmd and cmd[0]=='--': cmd=cmd[1:]
    if not cmd: a.error('missing command')
    if opts.seconds is None and os.environ.get('CC0_DEADLINE_UTC'):
        end=datetime.datetime.fromisoformat(os.environ['CC0_DEADLINE_UTC'])
        opts.seconds=(end-datetime.datetime.now(datetime.timezone.utc)).total_seconds()
    if opts.seconds is not None and opts.seconds<=0:
        a.error('measurement deadline reached')
    RAW.mkdir(parents=True, exist_ok=True)
    base = RAW / opts.tag
    pkg = ROOT / opts.package
    if opts.cold and (pkg/'.lake/build').exists():
        shutil.rmtree(pkg/'.lake/build')
    if opts.cold:
        for f in pkg.glob('.lake/build/**/SourceAudit.trace'):
            f.unlink()
    env = {**os.environ, 'LAKE_JOBS':'1', 'LEAN_NUM_THREADS':'1', 'LEAN_GUARD_GB':str(opts.gb)}
    guard = os.environ.get('LEAN_GUARD_PATH', str(ROOT.parent/'_orch/lean-guard.py'))
    command = ['python3', guard, str(base)+'.log', '/usr/bin/time', '-l', sys.executable,
               str(Path(__file__).resolve()), '--runner', str(base)+'.inner.json', *cmd]
    start = time.monotonic(); wall = time.time()
    meta = {'tag':opts.tag, 'package':opts.package, 'cold':opts.cold, 'gb':opts.gb, 'seconds_limit':opts.seconds,
            'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(), 'epoch':wall, 'mono_start_ns':time.monotonic_ns(),
            'uptime':subprocess.check_output(['uptime'],text=True).strip(),
            'commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
            'command':command, 'env':{k:env[k] for k in ['LAKE_JOBS','LEAN_NUM_THREADS','LEAN_GUARD_GB']}}
    driver_inputs={}
    for arg in cmd:
        value=arg[7:] if arg.startswith('select:') else arg[1:] if arg.startswith('@') else arg
        candidate=Path(value)
        candidate=candidate if candidate.is_absolute() else pkg/candidate
        if candidate.suffix in ['.lean','.selection','.txt'] and candidate.is_file():
            driver_inputs[str(candidate.resolve())]=hashlib.sha256(candidate.read_bytes()).hexdigest()
    meta['driver_input_sha256']=driver_inputs
    Path(str(base)+'.json').write_text(json.dumps(meta,indent=2))
    print(json.dumps(meta),flush=True)
    with Path(str(base)+'.guard.txt').open('w') as out, Path(str(base)+'.samples.jsonl').open('w') as samples:
        p = subprocess.Popen(command,cwd=pkg,env=env,stdout=out,stderr=subprocess.STDOUT)
        def stop(sig, frame):
            p.send_signal(signal.SIGTERM)
        signal.signal(signal.SIGTERM,stop); signal.signal(signal.SIGINT,stop)
        peak=0; event_file=None; last_event=None
        while p.poll() is None:
            if opts.seconds is not None and time.monotonic()-start > opts.seconds:
                p.send_signal(signal.SIGTERM)
            rows=[sample(pid) for pid in tree(p.pid)]
            peak=max(peak,max((r['rss'] for r in rows),default=0))
            events=Path(str(base)+'.tsv')
            if event_file is None and events.exists(): event_file=events.open()
            if event_file is not None:
                for line in event_file: last_event=line.strip()
            samples.write(json.dumps({'event':last_event,'t':time.monotonic()-start,'mono_ns':time.monotonic_ns(),'epoch':time.time(),'processes':rows})+'\n')
            samples.flush()
            time.sleep(.5)
        if event_file is not None: event_file.close()
        meta.update(wall_seconds=time.monotonic()-start,wrapper_rc=p.returncode,sampled_peak_bytes=peak,
                    uptime_end=subprocess.check_output(['uptime'],text=True).strip())
    inner=Path(str(base)+'.inner.json')
    if inner.exists(): meta.update(json.loads(inner.read_text()))
    oleans=[]
    for f in pkg.glob('.lake/build/lib/lean/**/*.olean'):
        st=f.stat()
        oleans.append({'path':str(f.relative_to(ROOT)),'mtime':st.st_mtime,'size':st.st_size})
    Path(str(base)+'.oleans.json').write_text(json.dumps(sorted(oleans,key=lambda r:r['mtime']),indent=2))
    Path(str(base)+'.json').write_text(json.dumps(meta,indent=2))
    print(json.dumps(meta),flush=True)
    return meta.get('command_rc',p.returncode)

if __name__=='__main__': sys.exit(main())
