"""Force failures in scratch copies of the three shadow arena pushes."""
from pathlib import Path as P
import json, os, subprocess, tempfile
from edges import literal
from stage import stage_vendor

def inject():
    code='\n'.join(P(f).read_text() for f in P('sources.txt').read_text().splitlines())
    source=P('shadow.lsrk').read_text()
    original=source[:source.index('fn cli_fv_length_number')]
    writer=source[source.index('pub fn cli_fv_shadows'):]
    fields=literal([0,None,1,'space.md',None,None])
    names=['head[j]', 'text[j]', '41']
    for i,expr in enumerate(names):
        suffix='_fault_'+str(i)
        push='if not expr.push('+expr+'):'
        assert original.count(push)==1
        copy=original.replace(push,'if true:')+writer.replace('pub fn','fn')
        for key in ['cli_fv_shadows','cli_fv_shadow_eval']:
            copy=copy.replace(key,key+suffix)
        code+='\n'+copy+f"""
pub fn test_cli_fv_capacity_{i}() -> bool:
\tvar dst: FixedArray[u8,64]=fixed_new()
\treturn cli_fv_shadows{suffix}(s: {fields},one: true,edit dst: dst.as_mut_slice())== -3
"""
    with tempfile.TemporaryDirectory() as d:
        stage_vendor(P(d))
        (P(d)/'capacity.lsrk').write_text(code)
        p=subprocess.run([os.environ['LASER'],'test','capacity.lsrk','--json'],cwd=d,stdout=subprocess.PIPE,text=True)
        result=json.loads(p.stdout)
        assert [(e['path'],e['status']) for e in result['entries']]==[('capacity.lsrk','complete')]
        assert p.returncode==0 and result['ok'] and result['passed']==len(names),p.stdout[:700]
        print('Shadow allocation refusals',result['passed'])

if __name__=='__main__':inject()
