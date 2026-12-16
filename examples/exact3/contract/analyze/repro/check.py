"""Run the dependency boundary probes separately from positive coverage."""
from pathlib import Path
import tempfile,os,subprocess,re,sys
root=Path(__file__).resolve().parent.parent
sys.path.insert(0,str(root/'oracle'))
from join import join

def publication(owner,modules):
    result=[]
    for name in modules.split():
        p=root/'vendor'/owner/'shared'/(name+'.lsrk')
        original=root.parent/owner/'shared'/p.name
        if original.exists(): assert p.read_bytes()==original.read_bytes()
        result.append(re.sub(r'(?m)^from .* import .*$', '',p.read_text().expandtabs(2)))
    return '\n'.join(result)

with tempfile.TemporaryDirectory() as work:
    for name,source in [('occurrence',publication('types','lexical checked inferred component_lookup advice')),
                        ('branch',publication('syntax','document expanded calls expand_views')),
                        ('width',join(root))]:
        p=Path(work)/(name+'.lsrk')
        p.write_text(source+'\n'+(root/'repro'/p.name).read_text())
        subprocess.run([os.environ['LASER'],'test',p.name,'--target=native64'],check=True,cwd=work)
