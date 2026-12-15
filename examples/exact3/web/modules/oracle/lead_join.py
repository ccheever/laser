"""Run the lead's assembly for the modules group, including its sanitizer peer."""
from pathlib import Path
import json, os, re, subprocess, sys, tempfile

def main():
    os.chdir('..')
    sys.path.insert(0,str(Path('oracle').resolve()))
    import join
    log=dict(compiler_pin=os.environ['K_PIN'],groups=['modules'])
    laser=os.environ['LASER']
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        dest=Path(work)
        src=join.assemble(log['groups'],dest,log)
        for name,flags in [('native64',['--static-lib',dest/'libwebjoined.a','--emit-abi',dest]),
                           ('wasm32',['--target=wasm32','-o',dest/'webjoined.wasm'])]:
            check=json.loads(subprocess.check_output([laser,'verify',src,'--target='+name,'--lean','--json']))
            assert check['ok'] and check['lean_certify_ok'] and check['verification_mode']=='lean4',name
            out=subprocess.check_output([laser,'build',src,'--release','--lean',*flags],text=True)
            n,total=map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups())
            log[name]=dict(lean_certify_ok=True,approved=n,residual=total-n)
            print(name,log[name],flush=True)
        log['public_functions']=join.exports(log['groups'],dest)
        print(log['public_functions'])
    Path('modules/oracle/lead-join.json').write_text(json.dumps(log,indent=2)+'\n')

if __name__=='__main__': main()
