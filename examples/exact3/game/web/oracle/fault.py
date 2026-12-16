"""Small laser test for kmutate. Keep tests whose call tree touches this file."""
from pathlib import Path
import json, os, re, subprocess, sys
from join import joined
from replay import replay
def compare(src):
    if os.environ.get("WEB_AUDIT_NATIVE")=="1":
        import checked
        checked.compare(src)
        sys.exit(0)
    Path('fault.lsrk').write_text(src)
    sys.exit(subprocess.run([os.environ['LASER'],'test','fault.lsrk']).returncode)

def select(path):
    if path.name=='format.lsrk':
        import float_cases
        return (float_cases.source()+float_cases.cases(sample=True))
    tests = Path("oracle/stamp.lsrk").read_text()+replay(
        Path("oracle/vectors.txt").read_text(),
        json.loads(Path("oracle/publication-wire.json").read_text()),Path("oracle/canvas.txt").read_text()
    )+Path("oracle/private.lsrk").read_text()
    source=joined()+'\n'+tests
    blocks={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)+',source,re.M)}
    constants='\n'.join(re.findall('^const .+$',source,re.M))+'\n'
    constants+="\n".join(re.findall(r"^(?:pub )?(?:sum|record) \w+:\n(?:\t[^\n]*\n)+",source,re.M))+"\n"
    def children(name):
        return set(re.findall(r'\b(\w+)\(',blocks[name])) & blocks.keys() - {name}
    def closure(name):
        names={name}
        for child in children(name):
            names.update(closure(child))
        return names
    roots=set(re.findall(r'fn (gw_\w+)\(',path.read_text()))
    take=set()
    for name in blocks:
        if name.startswith('test_'):
            tree=closure(name)
            if tree&roots:take.update(tree)
    assert take
    return (constants+'\n'.join(text for name,text in blocks.items() if name in take))

if __name__=='__main__':
    compare(select(Path(sys.argv[1])))
