"""Stage the same typed providers as the lead, with no generated copies in source."""
import os, json, shutil, subprocess, re, sys
from pathlib import Path
sys.path.insert(0,str(Path('../oracle').resolve()))
from test_report import completed
providers=['../shared.lsrk','../resources/gm_resources.lsrk','../native/native_encoding.lsrk','../shared/gm_owners.lsrk','../native/native_host.lsrk','../native/native_present.lsrk',
           *['../shared/'+name+'.lsrk' for name in ['gm_callbacks','gm_objects','gm_directory','gm_surface','rows','arena_ops']],
           'gm_surfaces.lsrk','gm_view.lsrk','gm_surface_slots.lsrk']
def main(mode):
    work=Path(os.environ['TMPDIR'])/'slots'
    work.mkdir(exist_ok=True)
    for f in providers+['oracle/slots.lsrk']:
        shutil.copyfile(f,work/Path(f).name)
    commands=[]
    def run(*args):
        cmd=[os.environ['LASER'],*args]
        result=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        commands.append(dict(command='cd $TMPDIR/slots && $LASER '+' '.join(args),exit=result.returncode))
        if result.returncode:
            print(result.stdout[-3000:])
            sys.exit(result.returncode)
        return result.stdout
    if mode!='slots-build':
        data=json.loads(run('test','slots.lsrk','--json'))
        completed(data,'slots.lsrk')
        print('slots',data['passed'],flush=True)
        if mode=='slots-replay': return
    output=run('build','gm_surface_slots.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libslots.a')
    if mode=='slots-build': return
    if mode=='slots-bounds':
        shutil.copyfile('oracle/slot_bounds.rs',work/'slot_bounds.rs')
        subprocess.run(['rustc','--edition=2024','-O','slot_bounds.rs','-L','.','-lstatic=slots','-o','bounds'],cwd=work,check=True)
        subprocess.run(['./bounds'],cwd=work,check=True)
        return
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',output).groups())
    p=Path('evidence.json')
    report=json.loads(p.read_text())
    report['commands'].extend(commands)
    report['rung1']['slots_graph']=dict(approved=a,residual=t-a)
    report['rung2']['passed']+=data['passed']
    report['rung2']['slot_tests']=data['passed']
    p.write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__': main(sys.argv[1])
