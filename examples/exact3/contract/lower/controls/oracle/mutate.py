"""Run an affected family of committed controls packets against a kmutate copy."""
from check import *
from harvest import packets
import tempfile
def focus(code,ops):
    # The dispatcher is shared. Keep verbatim arms for the selected ops.
    # The dispatcher sweep always keeps all arms and the full vector set.
    import re
    blocks={}
    imports=[]
    for block in re.split(r'\n(?=[^ \t\n])',code):
        if block.startswith('from '): imports.append(block)
        if not (m:=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',block)): continue
        if m[1]=='cl_controls_run' and len(ops)<38:
            arms=re.split(r'\n(?=  if op==|  return CL_NONE-1)',block)
            block='\n'.join(arm for arm in arms if not (k:=re.match('  if op==(\\d+)',arm)) or int(k[1]) in ops|{11})
        blocks[m[1]]=block
    live=set()
    todo=['main']
    while todo:
        key=todo.pop()
        if key in live: continue
        live.add(key)
        todo.extend(t for t in re.findall(r'\b\w+\b',blocks[key]) if t in blocks and t not in live)
    return '\n'.join([s for s in imports if 'ClProfile' in s]+[block for k,block in blocks.items() if k in live])+'\n'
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
    suite=replay((here/'picker.tsv').read_text())+packets(chosen,256)+((here/'limits.lsrk').read_text() if len(ops)==38 or name=='fields' else '')
    names=re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M)
    code=program()+suite+'\npub fn main() -> u32:\n  facets no_gc, fuel\n'
    code+=''.join(f'  if not {n}(): return {i+1}\n' for i,n in enumerate(names))+'  return 0\n'
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=Path(tmp)/'mutation.lsrk'
        path.write_text(focus(code,ops))
        shutil.copy(root/'types.lsrk',tmp)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([laser,'run',path.name,'--entry','main'],cwd=tmp,capture_output=True,text=True)
        if p.returncode: print(p.stderr[-500:])
        sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)
if __name__=='__main__': main(sys.argv[1])
