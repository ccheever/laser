"""Exercise every frozen record from two real sibling modules."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys

def sources(declarations):
    rows={}
    for line in declarations.splitlines():
        if line.startswith('pub record '):
            name=line.split()[2][:-1]
            assert name not in rows
            rows[name]=[]
        elif line.startswith('\t'):
            field,kind=line.strip().split(': ')
            assert kind in {'u8','u32','u64','i32','i64'},(name,field,kind)
            rows[name].append((field,kind))
    assert rows
    imports='from "types.lsrk" import '+', '.join(rows)+'\n'
    def consumer(who,offset):
        body=f'pub fn {who}() -> bool:\n\tfacets no_gc, fuel\n'
        i=offset
        for n,(record,fields) in enumerate(rows.items()):
            terms=[]
            for field,kind in fields:
                i+=1
                v=-i if kind.startswith('i') else i
                terms.append((field,v))
            args=', '.join(f'{k}: {v}' for k,v in terms)
            if who=='xtc_records_local':
                body+=f'\tlet row{n}=xtc_pass{n}({record}({args}))\n'
            else:
                body+=f'\tlet row{n}={record}({args})\n'
            for k,v in terms:
                body+=f'\tif row{n}.{k}!={v}: return false\n'
        return body+'\treturn true\n'
    peer=imports+'\n'+consumer('xtc_records_peer',1)
    passes=[]
    for n,record in enumerate(rows):
        peer+=f'\npub fn xtc_pass{n}(r: {record}) -> {record}:\n\tfacets no_gc, fuel\n\treturn r\n'
        passes.append('xtc_pass'+str(n))
    app=imports+'from "peer.lsrk" import xtc_records_peer, '+', '.join(passes)+'\n\n'+consumer('xtc_records_local',64)
    app+='\n@export_abi\npub fn test_xtc_shared() -> bool:\n\tfacets no_gc, fuel\n\treturn xtc_records_local() and xtc_records_peer()\n'
    return rows,peer,app

def probe(root,work):
    from sdk import sdk
    work.mkdir(parents=True,exist_ok=True)
    env=os.environ.copy()
    if sys.platform=='darwin':
        current=env.get('XTC_SDK') or sdk()
        if current:env['SDKROOT']=str(current)
    laser=env['LASER']
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    rows,peer,app=sources((root/'types.lsrk').read_text())
    (work/'peer.lsrk').write_text(peer)
    (work/'consumer.lsrk').write_text(app)
    result={'records':len(rows),'fields':sum(map(len,rows.values())),'names':list(rows),'by_value':len(rows),'commands':[]}
    def call(*args):
        proc=subprocess.run(args,cwd=work,env=env,capture_output=True,text=True)
        output=proc.stdout+proc.stderr
        result['commands'].append({'command':' '.join(args).replace(laser,'$LASER'),'exit':proc.returncode})
        (work/('step'+str(len(result['commands']))+'.log')).write_text(output)
        if proc.returncode:raise ValueError(output[-1500:])
        return output
    log=call(laser,'test','consumer.lsrk')
    assert '1/1 passed' in log, log[-1200:]
    result['three_arm']=True
    call(laser,'build','consumer.lsrk','--release','--lean','--static-lib','records.a')
    if shutil.which('wasm-ld') and shutil.which('node'):
        call(laser,'build','consumer.lsrk','--release','--lean','--target=wasm32','-o','records.wasm')
        (work/'records.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('records.wasm')))
m.memory.grow(1)
const pos=m.__heap_base.value
if(m.laser_test_xtc_shared(pos)!==0 || new Uint8Array(m.memory.buffer)[pos]!==1)process.exit(1)
""")
        call('node','records.js')
        result['wasm32']=True
    return result

if __name__=='__main__':
    print(json.dumps(probe(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'xtc/records'),indent=2))
