from pathlib import Path
import os, subprocess
test=Path('tests.lsrk').read_text()
mutations=[('lookahead','if mode==0: return cs_p_arrow_ahead(p:, tokens:, text:)','if mode==0: return false')]
for name,a,b in mutations:
    assert test.count(a)==1
    Path('fault.lsrk').write_text(test.replace(a,b))
    p=subprocess.run([os.environ['LASER'],'test','fault.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(name+'.log').write_text(p.stdout)
    assert p.returncode and 'test_cs_' in p.stdout,p.stdout[-1000:]
    print(name,'refused')
