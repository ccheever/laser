from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','workspaces_'+name+'.rs').read_text()+'\n' for name in names)


def region(s):
    a=s.index('        let mut workspaces = Vec::new();')
    b=s.index('        Ok(Self { root, workspaces })',a)
    return a,b


def reference(tree):
    s=(tree/'loop/src/units/game_scope.rs').read_text()
    a,b=region(s)
    body=s[a:b].replace('match path.canonicalize()', 'match resolve(&path)')
    begin=body.index('            let text = capture_blocking(')
    end=body.index('                &[',begin)
    args=body[end:body.index('                ],',end)+17]
    return '''fn lo_workspace_original<T>(root:&Path,mut resolve:impl FnMut(&Path)->std::io::Result<PathBuf>,
mut load:impl FnMut(&[&str])->Result<T,String>)->Result<Vec<T>,String>{
'''+body[:begin]+'''            let workspace=load(
'''+args+'''
            ).map_err(refusal)?;
            workspaces.push(workspace);
        }
        Ok(workspaces)
}
'''


def patch(dest,name):
    p=dest/'loop/src/units/game_scope.rs'
    code=p.read_text()
    a,b=region(code)
    load=code[code.index('            let metadata: serde_json::Value',a):code.index('            workspaces.push(Workspace',a)]
    load=load.replace('refusal(', 'lo_reason(')
    load+='''
            Ok(Workspace { manifest: PathBuf::from(manifest), members, targets })
        })?;
'''
    code=code[:a]+f'''        let workspaces={name}(&root,|path|path.canonicalize(),|args|{{
            let manifest=*args.last().unwrap();
            let text=capture_blocking(&root,args,deadline,environment)?;
            let lo_reason=|s:String|s;
'''+load+code[b:]
    p.write_text(code)
    return p


def instrument(tree,dest):
    p=patch(dest,'lo_workspace_record')
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample','log'))


def adapter(dest):
    p=patch(dest,'lo_workspace_driver')
    p.write_text(p.read_text()+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/game_scope.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample','adapter','compare'))


def vectors(paths):
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    def record(op,code,arg,data):
        return struct.pack('<IIII',op,code,len(arg),len(data))+arg+data
    for line in lines:
        root,resolutions,commands,mask,error=json.loads(line)
        trace=b''
        outputs={p:(arg,err) for p,arg,err in commands}
        room=128+len(root)
        for i,(path,code,value) in enumerate(resolutions):
            trace+=record(37,code,bytes(path),bytes(value))
            room=max(room,len(path)+len(value)+128)
            if i in outputs:
                argv,reason=outputs[i]
                payload=(reason or '').encode()
                room=max(room,len(payload)+128)
                trace+=record(20,int(reason is not None),argv.encode(),payload)
        width=max(width,room)
        text=(error or '').encode()
        calls.append(f'lo_workspace_case(root: {encode(bytes(root))}, trace: {encode(trace)}, mask: {mask}, error: {encode(text)})')
    header=f"""fn lo_workspace_case(root, trace: Slice[u8], mask: u64, error: Slice[u8]) -> u32:
	facets no_gc, fuel
	var state: FixedArray[u64, 21]=fixed_new()
	var reply: FixedArray[u64, 6]=fixed_new()
	var data: FixedArray[u8, {width}]=fixed_new()
	var cursor: u32=0
	var cached: u32=0
	var count: u32=0
	var available: u32=0
	var action: u32=0
	for turn in 0..<11:
		let op=lo_units_workspace_step(action:, operation: 1, input: root, edit state: state.as_mut_slice(), edit bytes: data.as_mut_slice().take_mut(available), reply: reply.as_slice())
		if op==0:
			if cursor!=trace.len or state[16]!=mask: return 1
			if error.len==0:
				if state[11]!=0: return 2
			else:
				if state[11]!=1 or state[12]!=as_u64(error.len): return 3
				if not data.as_slice().eq_at(as_u32(state[9]),error): return 4
			return 0
		action=1
		reply[0]=state[1]
		reply[2]=0
		reply[3]=state[2]
		reply[4]=state[3]
		if op==1:
			available=as_u32(state[6])
			if state[10]!=as_u64(count): return 5
			let n=count
			for i in 0..<n:
				data[as_u32(state[9])+i]=trace[cached+i]
			reply[5]=as_u64(count)
			count=0
		else:
			if cursor>=trace.len or trace.read_u32_le(cursor)!=op: return 6
			reply[2]=as_u64(trace.read_u32_le(cursor+4))
			let size=trace.read_u32_le(cursor+8)
			count=trace.read_u32_le(cursor+12)
			cursor+=16
			if state[8]!=as_u64(size) or not data.as_slice().eq_at(as_u32(state[7]),trace.tail(cursor).take(size)): return 7
			cached=cursor+size
			cursor=cached+count
			reply[5]=as_u64(count)
	return 8
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_workspaces_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('workspaces.lsrk').read_text()
    changes={
        'first': ('b"game/Cargo.toml"', 'b"game/cargo.toml"'),
        'second': ('b"gpu/Cargo.toml"', 'b"cpu/Cargo.toml"'),
        'stopped': ('lo_process_reason(s: bytes.tail(offset).take(n))!=0','lo_process_reason(s: bytes.tail(offset).take(n))==0'),
        'miss': ('phase==2 and reply[2]==2','phase==2 and reply[2]==1'),
        'alias': ('through a symbolic link','through a link'),
        'locked': ('--locked','--rocked'),
        'grant': ('reply[5]!=s[10]', 'reply[5]==s[10]'),
        'handle': ('reply[3]!=state[2]', 'reply[3]==state[2]'),
        'cancel': ('action==2: return','action==4: return'),
        'published': ('s[16]+=2','s[16]+=1'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/workspaces.js',path/'fault.wasm','oracle/workspaces.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/workspaces.js fault.wasm oracle/workspaces.jsonl',
                refused=rejected)
