"""Repeat the independent review's fourteen specific faults in private copies."""
from pathlib import Path
import hashlib,json,os,re,shutil,subprocess,sys,tempfile
from artifacts import report
from join import join

FAULTS=[
    ('clocks','lo!=0 and rest==half','false and rest==half'),
    ('clocks','(half*%2)-%1','(half*2)-1'),
    ('clocks','exponent<992','exponent<993'),
    ('store','s.inhibit=s.slot!=0','s.inhibit=s.slot>1'),
    ('store','if code==6:', 'if code==66:'),
    ('store',r'\x00\xf8"',r'\x00\xb8"'),
    ('host','frame: tag==2 and not skipped','frame: tag==2'),
    ('host','if simulator: return astc\n','if simulator: return astc|indirect\n'),
    ('rendered','index>5','index>6'),
    ('rendered',' and a.depth==b.depth',''),
    ('rendered','if op==6: flow.wake=flow.wake or observed','if op==6: flow.wake=observed'),
    ('clocks','sec>AW_MAX/1000000000','sec>=AW_MAX/1000000000'),
    ('store',' or prior==9 or prior==13',' or prior==13'),
    ('store','if left==0: return 1','if left==1: return 1'),
]

def replay():
    output=report('audit-mutations.json')
    results=[]
    with tempfile.TemporaryDirectory(dir=output.parent) as raw:
        root=Path(raw)
        copy=root/'copy'
        shutil.copytree('.',copy,ignore=shutil.ignore_patterns('.git','__pycache__'))
        env=dict(os.environ,CARGO_TARGET_DIR=str(root/'target'))
        cmd=[sys.executable,'-B','oracle/check.py','replay']
        for i,(module,original,replacement) in enumerate([('','','')]+FAULTS):
            if i:
                path=Path(module+'.lsrk')
                text=path.read_text()
                assert text.count(original)==1,(i,original)
                (copy/path).write_text(text.replace(original,replacement))
            result=subprocess.run(cmd,cwd=copy,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            if i: shutil.copyfile(path,copy/path)
            counts=re.search(r'3-arm parity test .*: (\d+)/(\d+) passed',result.stdout)
            assert counts,result.stdout[-1600:]
            passed,total=map(int,counts.groups())
            assert total>0 and (passed==total)==(i==0) and (result.returncode==0)==(i==0),i
            failed=re.findall(r'FAIL (test_aw_\w+)',result.stdout)
            assert i==0 or failed,i
            results.append(dict(id=f'm{i}' if i else 'baseline',module=module,passed=passed,total=total,failed=failed))
            print(results[-1],flush=True)
    output.write_text(json.dumps(dict(compiler_pin=os.environ['K_PIN'],source_sha256=hashlib.sha256(join().encode()).hexdigest(),
        command=cmd[1:],runs=results),indent=2)+'\n')

if __name__=='__main__': replay()
