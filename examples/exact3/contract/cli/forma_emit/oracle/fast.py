"""Replay just one implementation and its committed cases in an isolated directory."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys,tempfile
import vectors

def lit(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def pick(path,names):
    rows=Path(path).read_text().split('pub fn test_cli_fe_')[1:]
    return '\n'.join('pub fn test_cli_fe_'+r for r in rows if r.split('(')[0] in names)

def source(name):
    parts=[Path('oracle/cases/'+name+'.lsrk').read_text()]
    if name=='sort':
        parts.extend([pick('oracle/misuse.lsrk',['bad_sources']),
                      pick('oracle/guards.lsrk',['missing_name'])])
        group='plan'
    elif name=='export':
        parts.append(pick('oracle/misuse.lsrk',['limits','bad_digest','entry_bounds','commit_guard']))
        group='export'
    else:
        writer=Path('writer.lsrk').read_text()
        export=Path('export.lsrk').read_text()
        return '\n'.join(['from "text.lsrk" import base_validate, base_compare',
            writer[writer.index('fn cli_fe_eq('):writer.index('// Private packet')],
            export[export.index('pub fn cli_fe_retained('):export.index('// Entries are')],
            Path(name+'.lsrk').read_text(),parts[0]])
    tests='\n'.join(vectors.replay(Path.cwd(),lit,{},group))
    if name=='sort':
        tests=tests[tests.index('pub fn test_cli_fe_plan_fe_sources_'):]
    parts.append(tests)
    pre=['from "text.lsrk" import base_validate, base_compare',
         'from "json.lsrk" import base_quote']
    if name=='export':
        pre.append('from "radix.lsrk" import base_padded')
    pre.extend(Path(f+'.lsrk').read_text() for f in ['writer','wire',name])
    if name=='export': pre.append(Path('commit.lsrk').read_text())
    return '\n'.join(pre+parts)

def run(name):
    with tempfile.TemporaryDirectory() as d:
        work=Path(d)
        for f in Path('vendor/base').glob('*.lsrk'): shutil.copyfile(f,work/f.name)
        program=source(name)
        (work/'fast.lsrk').write_text(program)
        cmd=[os.environ['LASER'],'test','fast.lsrk','--json','--native-timeout-ms','3600000']
        result=subprocess.run(cmd,cwd=work,stdout=subprocess.PIPE,text=True)
        if result.returncode:
            print(result.stdout[-900:])
            sys.exit(1)
        data=json.loads(result.stdout)
        entry,=data['entries']
        expected=re.findall(r'(?m)^pub fn (test_\w+)\(',program)
        assert data['ok'] and not data['entry_errors'] and entry['status']=='complete'
        assert expected and sorted(expected)==sorted(x['name'] for x in entry['tests'] if x['status']=='passed')
        print(name,len(expected),'passed')

if __name__=='__main__': run(sys.argv[1])
