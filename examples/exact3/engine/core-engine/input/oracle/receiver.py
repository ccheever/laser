"""Supplement the three-arm private tests with a long native state trace."""
import sys
from check import tree,work,report,run,stage,shutil,P,json,hashlib
source=(tree/'engine/core-engine/src/submit.rs').read_text()
def method(name):
    a=source.index('    pub fn '+name+'(')
    return source[a:source.index('\n    }',a)+6]
fields=[line for line in source.splitlines() if line.startswith(('    held_text:', '    composing:'))]
assert len(fields)==2
stock='#[derive(Default)]\nstruct Receiver {\n'+'\n'.join(fields)+'\n}\nimpl Receiver {\n'
stock+=method('needs_text_comparison')+'\n'+method('retire')+'\n}\n'
(work/'receiver_methods.rs').write_text(stock)
shutil.copy('oracle/receiver.rs',work)
run('rustc','--edition=2021','-O','receiver.rs','-L','abi','-lstatic=input','-lstatic=holds',cwd=work)
counts=list(map(int,run(work/'receiver',cwd=work).split()))
assert len(counts)==4 and min(counts)>0 and sum(counts)==1000000
stage['counts']=dict(zip(['retire_batches','first_holds','same_hold','stale_hold'],counts))
stage['steps']=sum(counts)
stage['rustc']=run('rustc','--version').strip()
stage['source_sha256']=hashlib.sha256((work/'input.lsrk').read_bytes()).hexdigest()
stage['compiler']=report['compiler']
stage['exact3']=report['exact3']
print(stage['counts'])
evidence=P(sys.argv[1])
result=json.loads(evidence.read_text())
assert all(result[k]==stage[k] for k in ('compiler','exact3','source_sha256','rustc'))
stage['commands'][0]=stage['commands'][0].removesuffix(' [Cargo artifact paths]')
result['rungs']['2']['receiver']=stage
evidence.write_text(json.dumps(result,indent=2)+'\n')
