"""Pass every shared declaration through a native K module boundary."""
import json, os, re, shutil, subprocess, sys
from pathlib import Path

def check(root, work, laser):
    work.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    types=(work/'types.lsrk').read_text()
    records=re.findall(r'^pub record (\w+):\n((?:\t[^\n]+\n)+)',types,re.M)
    assert len(records)==types.count('pub record ') and records
    names=[name for name,_ in records]
    functions=['apple_relay_'+name for name in names]
    relay=['from "types.lsrk" import '+', '.join(names)]
    consumer=['from "types.lsrk" import '+', '.join(reversed(names)),
              'from "relay.lsrk" import '+', '.join(functions)]
    fields=0
    for ix,(name,body) in enumerate(records):
        members=re.findall(r'^\t(\w+): (\w+)$',body,re.M)
        assert len(members)==len(body.splitlines()) and members
        fields+=len(members)
        fn=functions[ix]
        relay.extend([f'pub fn {fn}(r: {name}) -> {name}:','\treturn r'])
        args=[]
        checks=[]
        for index,(member,ty) in enumerate(members):
            value={'u8':111,'u32':100000,'u64':1<<42,'i32':-100,'i64':-(1<<43)}[ty]+index+ix
            args.append(f'{member}: {value}')
            checks.append(f'\tif got.{member}!={value}: return false')
        consumer.extend(['@export_abi',f'pub fn test_apple_record_{ix}() -> bool:',
                         f'\tlet got={fn}({name}('+', '.join(args)+'))',*checks,'\treturn true'])
    for filename,parts in [('relay',relay),('consumer',consumer)]:
        (work/(filename+'.lsrk')).write_text('\n'.join(parts)+'\n')
    def run(args):
        env=os.environ.copy()
        if args[0]==laser and args[1]=='test' and sys.platform=='darwin':
            env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        return subprocess.check_output(args,env=env,cwd=work,text=True)
    result=json.loads(run([laser,'test','consumer.lsrk','--json']))
    assert result['ok'] and result['passed']==len(records)
    native=json.loads(run([laser,'build','consumer.lsrk','--release','--lean','--static-lib','./librecords.a','--json']))
    run([laser,'build','consumer.lsrk','--target=wasm32','--release','--lean','-o','records.wasm'])
    wasm=int(run(['node',str(root/'oracle/wasm.js'),'records.wasm']))
    assert wasm==len(records)
    return dict(records=names,fields=fields,native=result,wasm=wasm,verification=native['verification_mode'])

if __name__=='__main__':
    print(json.dumps(check(Path.cwd(),Path(os.environ['TMPDIR'])/'record_trial',os.environ['LASER'])))
