"""Run one timing command; record load and known competing benchmark processes.

This is an observation, not a global GPU lock or a utilization measurement.
A timing with detected overlap exits 2 and must not enter a result table.
"""
import datetime,json,os,pathlib,subprocess,sys,time
outpath=pathlib.Path(sys.argv[1]); argv=sys.argv[2:]
def other_gpu():
    found=[]
    for line in subprocess.check_output(['ps','-axo','pid=,ppid=,comm='],text=True).splitlines():
        fields=line.split(None,2)
        if len(fields)!=3: continue
        pid,ppid,comm=fields
        name=pathlib.Path(comm).name
        if name in ('decode-bench','llama-bench','metal-bench','test-backend-ops'):
            found.append(dict(pid=int(pid),command=comm))
        if name.lower().startswith('python'):
            args=subprocess.run(['ps','-p',pid,'-o','args='],capture_output=True,text=True).stdout.split()
            if len(args)>1 and pathlib.Path(args[1]).name in ('decode_run.py','decode_mlx.py','mlx_bench.py'):
                found.append(dict(pid=int(pid),command=' '.join(args[:2])))
    return found
while True:
    active=other_gpu()
    if not active: break
    print('Waiting for other benchmark processes',active,flush=True); time.sleep(5)
meta=dict(argv=argv,utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),load_before=os.getloadavg(),other_gpu_before=active)
seen={}
start=time.monotonic()
with outpath.open('w') as out, pathlib.Path(str(outpath)+'.stderr').open('w') as err:
    env=os.environ.copy(); env['LASER_TILE_DEVICE']='1'
    p=subprocess.Popen(argv,stdout=out,stderr=err,env=env)
    meta['pid']=p.pid
    while p.poll() is None:
        for x in other_gpu(): seen[x['pid']]=x
        time.sleep(.1)
meta.update(exit_code=p.returncode,utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat(),elapsed_seconds=time.monotonic()-start,load_after=os.getloadavg(),other_gpu_seen=list(seen.values()),usable_timing=not seen)
pathlib.Path(str(outpath)+'.command.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps(meta),flush=True)
sys.exit(p.returncode or (2 if seen else 0))
