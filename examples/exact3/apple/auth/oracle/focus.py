"""Select the transitive K declarations exercised by a file's replay tests."""
import os,re,subprocess,sys,tempfile
from pathlib import Path
from replay import joined,cases

def focus(group):
    text=joined()+'\n'+cases()
    if group=='keychain':
        text+='\n'+Path('oracle/focused.lsrk').read_text()
    # Match complete declarations. Unused tables can dwarf the small
    # lease or answer tests. Keep only the functions and data they call.
    decls={}
    for m in re.finditer(r'^(?:pub )?(?:fn|record|const) (\w+).*?(?=^(?:@|pub |fn |record |const )|\Z)',text,re.M|re.S):
        decls[m[1]]=m[0]
    keep=set()
    patterns={'project':'project','answer':'answer','security':'query','sheet':'page|prefix_negative|workspace|private_space',
              'keychain':'key|record_fences|private_modes|text_failures|lock_wait|replaced',
              'hold':'key_11[67]|lease_failure|replaced|probe_mark|lock_wait|private_modes'}
    todo=[n for n in decls if re.match('test_aa_('+patterns[group]+')',n)]
    unique=set()
    for n in todo.copy():
        body=decls[n].partition('\n')[2]
        if body in unique: todo.remove(n)
        unique.add(body)
    assert todo
    while todo:
        key=todo.pop()
        if key in keep: continue
        keep.add(key)
        strings=re.sub(r'b"[^"\n]*"|//[^\n]*','',decls[key])
        todo.extend(set(re.findall(r'\b\w+\b',strings)).intersection(decls)-keep)
    return '\n'.join(s for n,s in decls.items() if n in keep)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        p=Path(directory)/'probe.lsrk'
        p.write_text(focus(sys.argv[1]))
        sys.exit(subprocess.call([os.environ['LASER'],'test',p,'--json']))
