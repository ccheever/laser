"""Generate K replay modules from committed observations in a scratch directory."""
import json
from pathlib import Path
import os
import shutil
import struct
import subprocess
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
from test_report import completed


def pack(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def memory(row):
    # The original memory oracle supplies independent bucket/flight totals.
    # Split the exact sums into individual SDK observations to exercise
    # empty and non-empty inner collections without supplying a subtotal.
    v=list(map(int,row.split()))
    n=sum(v[i]==1 and v[i+1]==1 for i in range(8,len(v),4))
    b=bytearray(struct.pack('<8QI',*v[:8],n))
    def event(s, present=0, kind=0, value=0, outer=0, inner=0):
        b.extend(struct.pack('<IQII',s+(kind<<8)+(present<<16),value,outer,inner))
    slot,flight,retired=1,0,0
    for i in range(8,len(v),4):
        s,p,k,x=v[i:i+4]
        if s==1:
            if p:
                event(1,p,k,x,slot)
                slot+=2
        elif s==2:
            event(2,1)
            event(12)
            event(2,1)
            event(12,1,0,17)
            event(12,1,0,x-17,inner=1)
            event(12,inner=2)
            event(2)
        elif s==3:
            event(3,1,0,x)
            event(3,inner=1)
        elif s==4:
            event(4,p,outer=flight)
            if p:
                for t in range(13,16):
                    a=x//3 if t<15 else x-2*(x//3)
                    event(t,1,0,a,flight)
                    event(t,outer=flight,inner=1)
                flight+=1
        elif s in (5,10,11):
            event(s,p,k,x,inner=retired)
            if s!=5 or k>=2: retired+=1
        else:
            event(s,p,k,x)
    return pack(b)


def generate(work, focus=''):
    for p in [*Path('shared').glob('gm_*.lsrk'), Path('shared.lsrk'),Path('shared/arena_ops.lsrk'),Path('shared/rows.lsrk'),Path('native/native_encoding.lsrk'),Path('native/native_host.lsrk'),Path('native/native_present.lsrk'),Path('pacing/gm_pacing.lsrk'),Path('resources/gm_resources.lsrk'),Path('surfaces/gm_surfaces.lsrk'),Path('reports/memory.lsrk')]:
        shutil.copyfile(p,work/p.name)
    parts=[]
    if focus in ('','device','copy'):
        for path in Path('vendor/device/shared').glob('*.lsrk'):
            shutil.copyfile(path,work/path.name)
    if focus in ('','device'):
        parts.append(Path('shared/device_tests.lsrk').read_text())
    if focus in ('','visitors'):
        parts.append(Path('shared/visitor_tests.lsrk').read_text())
    if focus in ('','callbacks'):
        parts.append(Path('shared/callback_tests.lsrk').read_text())
    if focus in ('','keys'):
        parts.append(Path('shared/key_tests.lsrk').read_text())
        # Independent canonical encodings. Cover all Option combinations and
        # include the low bytes of every blend component and both targets.
        for flags in range(8):
            f,d,t=[bool(flags&bit) for bit in (1,2,4)]
            raw=b'0123456789abcdef'*2+bytes([1,97,1,0,1,122,0])
            raw+=bytes([1,1,194,1,162,0]) if f else bytes([0])
            raw+=struct.pack('>QB',0x0102030405060708,d)
            if d: raw+=struct.pack('>Q',0x8000000012345678)
            if t: raw+=struct.pack('>QQB',141,9,0)*2+struct.pack('>QQB6Q',2**64-1,9,1,1,2,3,4,5,6)
            args=', '.join([k+': '+str(v).lower() for k,v in zip(('fragment','depth','extra'),(f,d,t))]+['expected: '+pack(raw)])
            parts.append(f'pub fn test_shared_archive_key_{flags}() -> bool:\n\tfacets fuel\n\tvar buf: FixedArray[u8,{len(raw)}]=fixed_new()\n\tvar short: FixedArray[u8,{len(raw)-1}]=fixed_new()\n\treturn gm_key_case({args},edit data: buf.as_mut_slice(),edit short: short.as_mut_slice())')
    if focus in ('','arena_ops','rows'):
        import importlib.util
        spec=importlib.util.spec_from_file_location('metal_arenas','shared/arenas.py')
        arenas=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(arenas)
        original=arenas.implementation()
        observed=Path('shared/arena_ops.lsrk').read_text()
        selected=None
        if focus=='arena_ops' and original!=observed:
            # One seeded fault per copy. Exercise all operations of its type.
            import re
            for left,right in zip(original.splitlines(),observed.splitlines()):
                if left.startswith('pub fn '):
                    prefix=re.search(r'gm_(.*)_(append|get|exchange)\(',left)[1]
                if left!=right:
                    selected=[prefix]
                    break
        else:
            assert original==observed, 'Regenerate via python3 shared/arenas.py'
        parts.append(arenas.tests(selected))
    if focus in ('','counts'):
        parts.append(Path('shared/count_tests.lsrk').read_text())
    if focus in ('','owners'):
        parts.append(Path('shared/owner_tests.lsrk').read_text())
    if focus in ('','objects'):
        parts.append(Path('shared/object_tests.lsrk').read_text())
    if focus in ('','surface'):
        parts.append(Path('shared/surface_tests.lsrk').read_text())
    counts={}
    if focus in ('','copy'):
        parts.append(Path('shared/copy_tests.lsrk').read_text())
        copies=Path('shared/copy.tsv').read_text().splitlines()
        assert copies
        for i in range(0,len(copies),8):
            parts.append(f'pub fn test_shared_copy_{i}() -> bool:\n\tfacets fuel')
            for line in copies[i:i+8]:
                row=struct.pack('<23Q',*map(int,line.split()))
                parts.append(f'\tif not gm_copy_case({pack(row)}): return false')
            parts.append('\treturn true')
        counts['texture_requests']=len(copies)
    if focus in ('','order'):
        parts.append(Path('shared/order_tests.lsrk').read_text())
        traces=Path('shared/order.tsv').read_text().strip().split('\n\n')
        keys=pack(b''.join(bytes(63)+bytes([255-id*13]) for id in range(16)))
        for i,trace in enumerate(traces):
            data=bytearray()
            for line in trace.splitlines():
                v=list(map(int,line.split()))
                data.extend(struct.pack('<IIQIIIQ',*v[:7]))
                for j in range(7,len(v),2):
                    data.extend(struct.pack('<IQ',*v[j:j+2]))
            parts.append(f'pub fn test_shared_order_{i}() -> bool:\n\tfacets fuel\n\treturn gm_order_replay(events: {pack(data)},keys: {keys})')
        counts['ordered_operations']=sum(len(t.splitlines()) for t in traces)
    if focus in ('','directory'):
        parts.append(Path('shared/directory_tests.lsrk').read_text())
        traces=Path('shared/map.tsv').read_text().strip().split('\n\n')
        for i,trace in enumerate(traces):
            values=[int(k) for k in trace.split()]
            data=pack(struct.pack(f'<{len(values)}I',*values))
            parts.append(f'pub fn test_shared_map_{i}() -> bool:\n\tfacets fuel\n\treturn gm_directory_trace({data})')
        counts['map_operations']=sum(len(t.splitlines()) for t in traces)
    if focus in ('','layers'):
        parts.append(Path('shared/layer_tests.lsrk').read_text())
        traces=Path('shared/layers.tsv').read_text().strip().split('\n\n')
        for i,trace in enumerate(traces):
            values=[int(k) for k in trace.split()]
            data=pack(struct.pack(f'<{len(values)}I',*values))
            parts.append(f'pub fn test_shared_layers_{i}() -> bool:\n\tfacets fuel\n\treturn gm_layer_trace({data})')
        counts['layer_operations']=sum(len(t.splitlines()) for t in traces)
    if focus in ('','accounting'):
        parts.append(Path('shared/accounting_tests.lsrk').read_text())
        rows=Path('oracle/memory.tsv').read_text().splitlines()
        for i,row in enumerate(rows):
            parts.append(f'pub fn test_shared_memory_{i}() -> bool:\n\tfacets fuel\n\treturn gm_account_trace({memory(row)})')
        counts['memory_snapshots']=len(rows)
    lines='\n'.join(parts).splitlines()
    body=[line for line in lines if not line.startswith('from ')]
    names={}
    for line in lines:
        if line.startswith('from '):
            module,bindings=line.split(' import ')
            names.setdefault(module,{}).update(dict.fromkeys(k.strip() for k in bindings.split(',')))
    imports=[module+' import '+', '.join(group) for module,group in names.items()]
    (work/'seams.lsrk').write_text('\n'.join(imports+body)+'\n')
    return counts


def harvest(work,run,record=False):
    sys.path.insert(0,str(Path("shared").resolve()))
    import blits
    blits.harvest(work,run,record)
    run(['rustc','--edition=2024','-O','shared/layers.rs','-o',work/'layers'],'layers-build.log')
    layer_data=run([work/'layers'],'layers-reference.log').strip()+'\n'
    layers=Path('shared/layers.tsv')
    if record: layers.write_text(layer_data)
    assert layers.read_text()==layer_data, 'Metal layer observations changed'
    run(['rustc','--edition=2024','-O','shared/order.rs','-o',work/'order'],'order-build.log')
    order_data=run([work/'order'],'order-reference.log').strip()+'\n'
    order=Path('shared/order.tsv')
    if record: order.write_text(order_data)
    assert order.read_text()==order_data, 'Metal ordered map observations changed'
    stock=Path(os.environ['RUST_TREE'],'gpu/metal/src/resources.rs').read_text()
    prefix=stock[stock.index('use std::collections::HashMap;'):stock.index('pub(super) struct Resources')]
    reference='type Object=u32;\n'+prefix.replace('pub(super) ','')+Path('shared/reference.rs').read_text()
    (work/'map.rs').write_text(reference)
    run(['rustc','--edition=2024','-O',work/'map.rs','-o',work/'map'],'map-build.log')
    data=run([work/'map'],'map-reference.log').strip()+'\n'
    saved=Path('shared/map.tsv')
    if record: saved.write_text(data)
    assert saved.read_text()==data, 'Metal map observations changed'


def verify(work,run):
    harvest(work,run)
    counts=generate(work)
    laser=os.environ['LASER']
    tests=json.loads(run([laser,'test',work/'seams.lsrk','--json'],'seams-test.log'))
    completed(tests,work/'seams.lsrk')
    run([laser,'build',work/'seams.lsrk','--target=wasm32','--release','--lean','-o',work/'seams.wasm'],'seams-wasm-build.log')
    ran=int(run(['node','shared/portable.mjs',work/'seams.wasm'],'seams-wasm.log'))
    assert ran==tests['passed'] and ran>0
    return dict(**counts,passed=tests['passed'],arms=tests['arms'],wasm32=ran)


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'shared-metal'
    work.mkdir(exist_ok=True,parents=True)
    def run(args,log):
        return subprocess.check_output(args,text=True)
    if sys.argv[1:] == ['record']:
        harvest(work,run,True)
    if sys.argv[1:] in (['replay'],['fast']):
        generate(work,os.getenv('FOCUS',''))
        tests=json.loads(run([os.environ['LASER'],'test',work/'seams.lsrk','--json'],''))
        completed(tests,work/'seams.lsrk')
        print(tests['passed'])
        if sys.argv[1:]==['fast']: sys.exit(0)
        run([os.environ['LASER'],'build',work/'seams.lsrk','--target=wasm32','--release','--lean','-o',work/'seams.wasm'],'')
        print(run(['node','shared/portable.mjs',work/'seams.wasm'],''))
    else:
        print(verify(work,run))
