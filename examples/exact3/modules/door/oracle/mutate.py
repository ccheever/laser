"""Rebuild a focused K replay inside each kmutate copy. No Rust tree required."""
import ctypes as c
import os, re, signal, subprocess, sys, tempfile
from testdata import vectors
import native_checks
from pathlib import Path

focus = sys.argv[1]
laser = os.environ['LASER']
work = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
directory = Path(work.name)
file = directory/'mutation.lsrk'
def read(name):
    text=Path(name+'.lsrk').read_text()
    # The focused joins use only compare and UTF-8 validation. Omit
    # unrelated case-conversion tables and their consumers together.
    if name=='vendor/base/text': text=text.split('const BASE_PAIRS:')[0]
    return re.sub(r'(?m)^from .* import .*','',text).replace('pub record ', 'record ')

class Loan(c.Structure):
    _fields_ = [('data',c.c_char_p),('length',c.c_uint32)]

def build(source):
    file.write_text(source)
    flags=['--owner','DoorStore'] if focus in ('owner','storage','catalog','transfer') else []
    subprocess.run([laser,'build',file,'--lean','--dev','--emit-abi',directory,*flags],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(['clang','-dynamiclib' if sys.platform=='darwin' else '-shared','-fPIC','-O0','-ffp-contract=off','mutation.c','-o','mutation.so'],
                   check=True, cwd=directory)
    # A mutated loop may cease to advance. Bound only the tiny native
    # replay, independently of time spent compiling under machine load.
    signal.alarm(10)
    return c.CDLL(str(directory/'mutation.so'))

def replay():
    # Keep exactly the dispatch arms needed by each stand-alone table.
    # Whole-session traces exercise the actual common dispatcher.
    groups = {
        'handles': ('handles', ['handles']),
        'views': ('views', ['view','view_targets','snapshot']),
        'streams': ('streams', ['latest','frame','saturate','lossless','overflow','clean','tolerant','random','tiny']),
        'lease': ('lease', ['leases','nested','epochs','coordinator']),
    }
    dispatch=read('owner').split('owner DoorStore:')[0]
    tests,cases=vectors(Path('oracle/vectors.txt').read_text())
    if focus=='schema_bridge':
        base=Path('vendor/modules/schema')
        paths=[Path(p) if p.startswith('vendor/') else base/p for p in (base/'order').read_text().split()]
        source='\n'.join(re.sub(r'(?m)^from .* import .*','',p.read_text().replace('pub record ', 'record ')).expandtabs(2) for p in paths)
        # Keep the exact bodies reachable from the bridge. The full
        # integration build also includes the entire validation library.
        bridge=read('schema_bridge').expandtabs(2)
        definitions={m[1]:m[0].removeprefix('pub ') for m in re.finditer(
            r'(?m)^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t].*\n|\n)*',source+'\n')}
        def calls(body):
            return set(re.findall(r'\b(\w+)\(',body)) & definitions.keys()
        needed=calls(bridge)
        while True:
            more=set().union(*(calls(definitions[n]) for n in needed))-needed
            if not more: break
            needed.update(more)
        declarations=source.splitlines()
        records=re.findall(r'(?m)^(?:pub )?record [^\n]*\n(?:[ \t].*\n|\n)*',source+'\n')
        source='\n'.join(definitions[n] for n in sorted(needed))+'\n'+bridge
        constants=[line for line in declarations if line.startswith('const ')]
        lib=build('\n'.join(constants+records)+'\n'+source)
        native_checks.bridge(lib,'laser_')
        return
    if focus in ('scope','messages','symbols','lib'):
        inputs={'scope':'vendor/base/text vendor/grants/text vendor/grants/sha256 vendor/grants/codec vendor/grants/paths scope',
                'messages':'vendor/base/text vendor/grants/text vendor/base/fields vendor/base/number messages',
                'symbols':'vendor/base/text vendor/grants/text types symbols','lib':'lib'}
        keys={'scope':('path','url'),'messages':('message','format'),'symbols':(),'lib':('origin',)}
        selected=[test for key,test in tests.items() if key.startswith(keys[focus])]
        check=Path('oracle/private')/(focus+'.lsrk')
        if check.exists(): selected.append(check.read_text())
        source='\n'.join(read(x) for x in inputs[focus].split())
        lib=build(source+'\n'+'\n'.join(selected))
        for test in selected:
            name=test.split('pub fn ')[1].split('(')[0]
            result=c.c_bool()
            if getattr(lib,'laser_'+name)(c.byref(result)) or not result.value:
                raise SystemExit(name)
        return
    if focus in groups:
        module, names=groups[focus]
        calls={'handles':['door_handle'], 'views':['door_view','door_snapshot'],
               'streams':['door_latest','door_stream'], 'lease':['door_coordinator','door_lease','door_resume']}[module]
        lines=dispatch.splitlines()
        dispatch='\n'.join(l for l in lines[:next(i for i,l in enumerate(lines) if 'op==75' in l)]
                           if 'door_intern_key' not in l and ('door_stream_compare' not in l or module=='streams') and ('edit r:,op:,x:' not in l or any(f in l for f in calls)))
        dispatch+='\n\treturn 18446744073709551615\n'
        source=read('types')+'\n'+read(module)
    else:
        names=cases.keys()
        source='\n'.join(read(x) for x in 'types handles streams views lease bytes values lib schema session transfer reply'.split())
    if focus in ('owner','storage','catalog','transfer'):
        source='\n'.join(read(x) for x in 'vendor/base/text vendor/grants/text vendor/base/radix door_fields'.split())+'\n'+source+'\n'+read('catalog')+'\n'+read('symbols')+'\n'+read('storage')
        dispatch=read('owner')
    source+='\n'+dispatch+'\n@export_abi\npub '+read('oracle/replay')
    check=Path('oracle/private')/(focus+'.lsrk')
    if check.exists(): source+='\n'+check.read_text()
    lib=build(source)
    if focus in ('owner','storage','catalog','transfer'): native_checks.owner(lib,(directory/'mutation.c').read_text())
    if check.exists():
        name=check.read_text().split('pub fn ')[1].split('(')[0]
        result=c.c_bool()
        if getattr(lib,'laser_'+name)(c.byref(result)) or not result.value:
            raise SystemExit(name)
    for name in names:
        data=bytes(cases[name])
        out=c.c_uint32()
        status=lib.laser_door_replay(Loan(data,len(data)),c.byref(out))
        if status or out.value: raise SystemExit(f'{name} trap={status} mismatch={out.value}')

if __name__=='__main__':
    replay()
