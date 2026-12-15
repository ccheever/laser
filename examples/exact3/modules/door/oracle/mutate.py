"""Rebuild a focused K replay inside each kmutate copy. No Rust tree required."""
import ctypes as c
import json, os, struct, subprocess, sys, tempfile
from pathlib import Path

focus = sys.argv[1]
laser = os.environ['LASER']
work = tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'])
directory = Path(work.name)
file = directory/'mutation.lsrk'
def read(name):
    return Path(name+'.lsrk').read_text()

class Loan(c.Structure):
    _fields_ = [('data',c.c_char_p),('length',c.c_uint32)]

def build(source):
    file.write_text(source)
    subprocess.run([laser,'build',file,'--lean','--dev','--emit-abi',directory],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(['clang','-shared','-fPIC','-O0','-ffp-contract=off','mutation.c','-o','mutation.so'],
                   check=True, cwd=directory)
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
    cases={}
    for line in Path('oracle/vectors.txt').read_text().splitlines():
        if line.startswith('case '):
            case=line.split()[1]
            cases[case]=bytearray()
        elif line[0].isdigit():
            op,expected,values=line.split(' ',2)
            args=json.loads(values)
            cases[case]+=struct.pack('<BB'+'Q'*(len(args)+1),int(op),len(args),*args,int(expected))
    if focus in groups:
        module, names=groups[focus]
        calls={'handles':['door_handle'], 'views':['door_view','door_snapshot'],
               'streams':['door_latest','door_stream'], 'lease':['door_coordinator','door_lease','door_resume']}[module]
        lines=dispatch.splitlines()
        dispatch='\n'.join(l for l in lines[:next(i for i,l in enumerate(lines) if 'op==75' in l)]
                           if 'edit r:,op:,x:' not in l or any(f in l for f in calls))
        dispatch+='\n\treturn 18446744073709551615\n'
        source=read('types')+'\n'+read(module)
    else:
        names=cases.keys()
        source='\n'.join(read(x) for x in 'types handles streams views lease bytes values lib schema session reply'.split())
    source+='\n'+dispatch+'\n@export_abi\npub '+read('oracle/replay')
    check=Path('oracle/private')/(focus+'.lsrk')
    if check.exists(): source+='\n'+check.read_text()
    lib=build(source)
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
