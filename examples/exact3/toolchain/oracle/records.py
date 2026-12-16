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
                body+=f'\tvar row{n}=xtc_pass{n}({record}({args}))\n'
            else:
                body+=f'\tlet row{n}={record}({args})\n'
            for k,v in terms:
                body+=f'\tif row{n}.{k}!={v}: return false\n'
            if who=='xtc_records_local':
                body+=f'\tif not xtc_edit{n}(edit r: row{n}): return false\n'
                for j,(k,_) in enumerate(terms):
                    body+=f'\tif row{n}.{k}!={j+1}: return false\n'
        return body+'\treturn true\n'
    peer=imports+'\n'+consumer('xtc_records_peer',1)
    passes=[]
    for n,record in enumerate(rows):
        peer+=f'\npub fn xtc_pass{n}(r: {record}) -> {record}:\n\tfacets no_gc, fuel\n\treturn r\n'
        peer+=f'\npub fn xtc_edit{n}(edit r: {record}) -> bool:\n\tfacets no_gc, fuel\n'
        for j,(k,_) in enumerate(rows[record]):
            peer+=f'\tr.{k}={j+1}\n'
        peer+='\treturn true\n'
        passes.extend(['xtc_pass'+str(n),'xtc_edit'+str(n)])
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
    result['edited']=len(rows)
    # Use the same imported row and sibling copy for K-local and host storage.
    imports='from "types.lsrk" import '+', '.join(rows)+'\n'
    copies=imports
    tables=imports+'from "copies.lsrk" import '+', '.join('xtc_copy'+str(n) for n in range(len(rows)))+'\n'
    for n,r in enumerate(rows):
        signature=f'(src: Slice[{r}],edit dst: Slice[{r}]) -> bool:\n\tfacets no_gc, fuel\n'
        copies+=f'\npub fn xtc_copy{n}'+signature+'\tif src.len==0 or dst.len==0: return false\n\tdst[0]=src[0]\n\treturn true\n'
        tables+=f'\n@export_abi\npub fn xtc_table{n}'+signature+f'\treturn xtc_copy{n}(src:,edit dst:)\n'
    # Read both rows once the mutable loan ends. Use a private
    # local per type so the frame limits apply to one three-row trial.
    arrays=imports+'from "copies.lsrk" import '+', '.join('xtc_copy'+str(n) for n in range(len(rows)))+'\n'
    for n,(r,fields) in enumerate(rows.items()):
        args=', '.join(f'{k}: {-(i+1) if kind.startswith("i") else i+1}'
                       for i,(k,kind) in enumerate(fields))
        arrays+=f"""
fn local_{n}() -> bool:
    facets no_gc, fuel
    var src:FixedArray[{r},1]=fixed_new()
    var dst:FixedArray[{r},2]=fixed_new()
    src[0]={r}({args})
    if not xtc_copy{n}(src:src.as_slice(),edit dst:dst.as_mut_slice()): return false
"""
        for field,_ in fields:
            arrays+=f'    if dst[0].{field}!=src[0].{field} or dst[1].{field}!=0: return false\n'
        arrays+='    return true\n'
    arrays+='\n@export_abi\npub fn test_local_rows() -> bool:\n    facets no_gc, fuel\n'
    arrays+=''.join(f'    if not local_{n}(): return false\n' for n in range(len(rows)))
    (work/'arrays.lsrk').write_text((arrays+'    return true\n').replace('    ','\t'))
    (work/'copies.lsrk').write_text(copies)
    log=call(laser,'test','arrays.lsrk')
    assert '1/1 passed' in log, log[-1200:]
    result['local_row_copies']=len(rows)
    (work/'tables.lsrk').write_text(tables)
    call(laser,'check','tables.lsrk')
    result['row_signatures_checked']=len(rows)
    call(laser,'build','tables.lsrk','--release','--lean','--emit-abi','.','--static-lib','libtables.a')
    driver=['mod tables;', 'use tables::*;', 'fn main() {']
    for n,(r,fields) in enumerate(rows.items()):
        args=', '.join(f'{k}: {-(i+1) if kind.startswith("i") else i+1}'
                       for i,(k,kind) in enumerate(fields))
        driver.extend([
            f'let row = {r} {{ {args} }};',
            f'let blank = {r}::default();',
            'let mut dst = [blank, blank];',
            f'assert!(!xtc_table{n}(&[], &mut dst).unwrap());',
            f'assert!(!xtc_table{n}(&[row], &mut []).unwrap());',
            'assert_eq!(dst, [blank, blank]);',
            f'assert!(xtc_table{n}(&[row, blank], &mut dst).unwrap());',
            'assert_eq!(dst, [row, blank]);',
        ])
    (work/'loans.rs').write_text('\n'.join(driver+['}'])+'\n')
    call('rustc','--edition=2021','loans.rs','-L','.','-l','static=tables','-o','loans')
    call('./loans')
    result['native_row_copies']=len(rows)
    result['empty_row_refusals']=2*len(rows)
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
        call(laser,'build','arrays.lsrk','--release','--lean','--target=wasm32','-o','arrays.wasm')
        arrays_js=(work/'records.js').read_text().replace('records.wasm','arrays.wasm').replace('laser_test_xtc_shared','laser_test_local_rows')
        (work/'arrays.js').write_text(arrays_js)
        call('node','arrays.js')
        result['wasm_local_row_copies']=len(rows)
    return result

if __name__=='__main__':
    print(json.dumps(probe(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'xtc/records'),indent=2))
