"""Exercise all frozen declarations with reversed imports in the consumer."""
import json, os, re, shutil, subprocess, sys
from pathlib import Path
from test_reports import checked

def check(root, work, laser):
    work.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    types=(work/'types.lsrk').read_text()
    records=re.findall(r'^pub record (\w+):\n((?:\t[^\n]+\n)+)',types,re.M)
    assert len(records)==types.count('pub record ') and records
    names=[name for name,_ in records]
    prefixes=['apple_relay_', 'apple_loan_', 'apple_copy_']
    functions=[prefix+name for name in names for prefix in prefixes]
    relay=['from "types.lsrk" import '+', '.join(names)]
    consumer=['from "types.lsrk" import '+', '.join(reversed(names)),
              'from "relay.lsrk" import '+', '.join(functions)]
    rust=['#[path="abi/consumer.rs"] mod bindings;', 'use bindings::ffi::*;',
          'fn main() { let mut checked = 0usize;']
    fields=0
    for ix,(name,body) in enumerate(records):
        members=re.findall(r'^\t(\w+): (\w+)$',body,re.M)
        assert len(members)==len(body.splitlines()) and members
        fields+=len(members)
        value_fn,loan,copy=[prefix+name for prefix in prefixes]
        relay.extend([f'pub fn {value_fn}(r: {name}) -> {name}:','\treturn r',
                      f'pub fn {loan}(edit rows: Arena[{name}], edit dst: {name}) -> bool:',
                      '\tif rows.len==0: return false','\tlet first=rows.at(0)'])
        args=[]
        zero=[]
        checks=[]
        for index,(member,ty) in enumerate(members):
            value={'u8':111,'u32':100000,'u64':1<<42,'i32':-100,'i64':-(1<<43)}[ty]+index+ix
            args.append(f'{member}: {value}')
            zero.append(f'{member}: 0')
            relay.append(f'\tdst.{member}=first.{member}')
            checks.append(f'\tif got.{member}!={value} or edited.{member}!={value} or last.{member}!={value}: return false')
        relay.extend(['\treturn rows.push(first)',
                      f'pub fn {copy}(src: Slice[{name}], edit dst: Slice[{name}]) -> bool:',
                      '\tif src.len==0 or dst.len==0: return false',
                      '\tdst[0]=src[0]', '\treturn true'])
        entry=f'apple_rows_{ix}'
        consumer.extend(['@export_abi',f'pub fn test_apple_record_{ix}() -> bool:',
                         f'\tlet got={value_fn}({name}('+', '.join(args)+'))',
                         f'\tvar edited={name}('+', '.join(zero)+')',
                         f'\tvar rows: Arena[{name}]=arena_new(0)',
                         '\tif not rows.push(got): return false',
                         f'\tif not {loan}(edit rows:, edit dst: edited): return false',
                         '\tif rows.len!=2: return false', '\tlet last=rows.at(1)', *checks,'\treturn true',
                         '@export_abi',f'pub fn {entry}(src: Slice[{name}], edit dst: Slice[{name}]) -> bool:',
                         f'\treturn {copy}(src:, edit dst:)'])
        rust.extend(['{',f'let src = [{name} {{'+', '.join(args)+'}];',
                     f'let mut dst = [{name} {{'+', '.join(zero)+'};2];',
                     f'assert!(!{entry}(&[], &mut dst).unwrap());',
                     f'assert!(!{entry}(&src, &mut []).unwrap());',
                     f'assert!({entry}(&src, &mut dst).unwrap());'])
        for member,_ in members:
            rust.extend([f'assert_eq!(dst[0].{member},src[0].{member});',
                         f'assert_eq!(dst[1].{member},0);'])
        rust.append('checked+=1; }')
    rust.append('println!("{}",checked); }')
    for filename,parts in [('relay.lsrk',relay),('consumer.lsrk',consumer),('rows.rs',rust)]:
        (work/filename).write_text('\n'.join(parts)+'\n')
    def run(args):
        env=os.environ.copy()
        if args[0]==laser and args[1]=='test' and sys.platform=='darwin':
            env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        return subprocess.check_output(args,env=env,cwd=work,text=True)
    result=checked(run([laser,'test','consumer.lsrk','--json','--native-timeout-ms','3600000']), ['consumer.lsrk'])
    assert result['ok'] and result['passed']==len(records)
    native=json.loads(run([laser,'build','consumer.lsrk','--release','--lean','--static-lib','./librecords.a','--emit-abi','abi','--json']))
    run(['rustc','--edition=2021','rows.rs','-Lnative=.','-lstatic=records','-o','rows'])
    slices=int(run(['./rows']))
    assert slices==len(records)
    run([laser,'build','consumer.lsrk','--target=wasm32','--release','--lean','-o','records.wasm'])
    wasm=int(run(['node',str(root/'oracle/wasm.js'),'records.wasm']))
    assert wasm==len(records)
    return dict(records=names,fields=fields,native=result,wasm=wasm,verification=native['verification_mode'],
                edited_records_and_arenas=result['passed'],native_row_loans=slices)

if __name__=='__main__':
    print(json.dumps(check(Path.cwd(),Path(os.environ['TMPDIR'])/'record_trial',os.environ['LASER'])))
