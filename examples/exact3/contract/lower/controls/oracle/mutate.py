"""Run an affected family of committed controls packets against a kmutate copy."""
from check import *
from harvest import packets
import tempfile
families = {
 'picker':[], 'menus':range(1,6),'tips':[9],'popover_surface':[6,8],'alert_parts':[7,10],
 'controls':[11,12,13,14,15],'interactions':[16,17],'menu_rows':[18,19,20],
 'headings':[27],'shapes':[28],'bindings':[25,*range(29,36),37],'view':range(1,39),
 'fields':[21,22,23,24,26,35,37,38],'native_messages':[35,37],'native':[25,35,36,37],
 'faces':[35,37],'buttons':[37,38],'dispatch':range(1,39),
}
def main(name):
    ops=set(families[name])
    data=(here/'vectors.tsv').read_text()
    chosen='\n'.join(line for line in data.splitlines() if int(line.split('\t',1)[0]) in ops)
    suite=replay((here/'picker.tsv').read_text())+packets(chosen)
    names=re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M)
    code=program()+suite+'\npub fn main() -> u32:\n  facets no_gc, fuel\n'
    code+=''.join(f'  if not {n}(): return {i+1}\n' for i,n in enumerate(names))+'  return 0\n'
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=Path(tmp)/'mutation.lsrk'
        path.write_text(code)
        shutil.copy(root/'types.lsrk',tmp)
        p=subprocess.run([laser,'run',path.name,'--entry','main'],cwd=tmp,capture_output=True,text=True)
        if p.returncode: print(p.stderr[-500:])
        sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)
if __name__=='__main__': main(sys.argv[1])
