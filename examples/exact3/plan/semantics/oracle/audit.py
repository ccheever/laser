"""Native differential replay in a kmutate copy. No Rust or checkout paths."""
import gzip
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
oracle = root / 'oracle'
def join(names):
    return ''.join((root / (n+'.lsrk')).read_text()+'\n' for n in names.split())

def tests(group):
    frozen = gzip.decompress((oracle / (group+'.txt.gz')).read_bytes()).decode()
    extra = oracle / ('guard_'+group+'.lsrk')
    return frozen + (extra.read_text() if extra.exists() else '')

def composition(group):
    lead = '../types ../entry ../vendor/base/text ../reader ../writer ../debug ../pool'
    rows = '../schema/wire ../schema/rows ../generated/constants ../generated/typed'
    if group in ('paths','sources'):
        code = join('../types ../vendor/base/text paths sources')
        vectors = tests('paths' if group=='paths' else 'words')
    elif group=='publication':
        code=join('../types ../vendor/base/text ../reader ../writer publication')
        vectors=join('oracle/guard_publication')
    elif group=='redecode':
        from_file=oracle/'prerequisites.lsrk'
        if from_file.is_file():
            code=from_file.read_text()
        else:
            from link import dependencies
            code=dependencies()
        code+=join('redecode')
        vectors=tests(group)
    elif group=='diagnostics':
        code = join(lead+' paths sources diagnostics oracle/adapter/diagnostics')
        vectors = tests('diagnostics')
    elif group=='components':
        code=join(lead+' '+rows+' paths components oracle/layouts oracle/adapter/components')
        vectors=tests('components')
    else:
        code=join(lead+' '+rows+' paths sources components topology')
        deps='code/patch code/layout code/bytecode code/decode code/asm code/unsettled code/page values/slots values/scalar values/shared values/text values/value texts/hour texts/requests texts/common texts/strings texts/locales'
        code+=join(' '.join('../'+n for n in deps.split()))
        code+=join('base validate lookups edits design oracle/layouts oracle/adapter/components oracle/adapter/validation oracle/adapter/edits')
        vectors=tests('validation' if group in ('base','validate','topology') else 'edits')
        extra=oracle/('guard_'+group+'.lsrk')
        if extra.exists() and group!='edits':
            vectors+=extra.read_text()
    code=re.sub(r'(?m)^from .*\n','',code)
    return code,vectors

def main(group):
    code,vectors=composition(group)
    functions=re.findall(r'(?m)^pub fn (test_plan_\w+)\(',vectors)
    assert functions and len(set(functions))==len(functions)
    if group=='sources':
        functions.insert(0,'test_plan_css_escape_boundaries')
    if group=='components':
        functions.insert(0,'test_plan_components_57')
    body=''.join(f'\tif not {f}(): return {i+1}\n' for i,f in enumerate(functions))
    source=code+vectors+'\npub fn plan_audit() -> u32:\n'+body+'\treturn 0\n'
    with tempfile.TemporaryDirectory(prefix='replay.') as tmp:
        path=Path(tmp)/'audit.lsrk'
        path.write_text(source)
        answer=subprocess.check_output([os.environ['LASER'],'run',path,'--entry','plan_audit'],text=True,cwd=tmp).strip()
        if answer!='0':
            print(group,answer,functions[int(answer)-1])
            sys.exit(1)
        if 'full' in sys.argv[2:]:
            subprocess.run([os.environ['LASER'],'test',path,'--json'],check=True,cwd=tmp,stdout=subprocess.DEVNULL)
        print(group,len(functions),'passed')

if __name__=='__main__':
    main(sys.argv[1])
