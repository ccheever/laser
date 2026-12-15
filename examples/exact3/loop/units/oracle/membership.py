from pathlib import Path
import json
import struct
from budget import encode


def tail(tree):
    text=(tree/'loop/src/units/game_scope.rs').read_text()
    start=text.index('        let manifests =',text.index('    fn cargo(&self'))
    return text[start:text.index('\n    }',start)]


def reference(tree):
    body=tail(tree)
    body=body.replace('relative_manifest(manifest)','relative(manifest)')
    body=body.replace('self.root.join(manifest).canonicalize().ok()', 'resolve(&self.root.join(manifest))')
    assert 'relative(manifest)' in body and 'resolve(&self.root' in body
    return '''impl Scope {
    fn lo_stock_workspace(&self,args:&[&str],relative:impl FnOnce(&str)->Option<PathBuf>,
                           resolve:impl FnOnce(&Path)->Option<PathBuf>)->bool {
'''+body+'''
    }
}
'''


def helper(name):
    return Path('oracle','membership_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/game_scope.rs'
    s=p.read_text()
    body=tail(tree)
    assert s.count(body)==1
    s=s.replace(body,'        self.lo_record_workspace(args,|p|p.canonicalize().ok())')
    p.write_text(s+'\n'+reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/game_scope.rs'
    s=p.read_text()
    a=s.index('        let manifests =',s.index('    fn cargo(&self'))
    b=s.index('\n    }',a)
    p.write_text(s[:a]+'        self.lo_membership(args,relative_manifest,|p|p.canonicalize().ok())'+s[b:]+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/game_scope.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=limit=1
    calls=[]
    for row in rows:
        root,count,requested,normalized,joined,answer,groups,names,expected=json.loads(row)
        keys=[]
        members=[]
        data=bytearray()
        def add(word):
            value=word.encode()
            n=(len(data)<<32)|len(value)
            data.extend(value)
            return n
        for manifest,items in groups:
            keys.extend([add(manifest),(len(members)<<32)|(2*len(items))])
            for file,name in items:
                members.extend([add(file),add(name)])
        packages=[add(name) for name in names]
        allkeys=keys+members+packages
        width=max(width,len(allkeys))
        limit=max(limit,len(joined or []))
        packed=struct.pack('<'+'Q'*len(allkeys),*allkeys)
        fields=dict(root=bytes(root),manifest=(requested or '').encode(),path=(normalized or '').encode(),
                    joined=bytes(joined or []),resolved=bytes(answer or []),data=packed,text=data)
        params=', '.join(f'{k}: {encode(v)}' for k,v in fields.items())
        calls.append(f'lo_membership_case({params}, count: {count}, split: {len(keys)}, span: {len(members)}, normalize: {str(requested is not None).lower()}, expected: {int(expected)})')
    header=f"""fn lo_membership_case(root, manifest, path, joined, resolved, data, text: Slice[u8], count, split, span: u32, normalize: bool, expected: u64) -> u32:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	var bytes: FixedArray[u8, {limit}]=fixed_new()
	let n=data.len/8
	for i in 0..<n:
		keys[i]=data.read_u64_le(i*8)
	let spans=keys.as_slice().take(n)
	let workspaces=spans.take(split)
	let members=spans.tail(split).take(span)
	let packages=spans.tail(split+span)
	let code=lo_units_membership(action: 0, count:, root:, manifest:, path:, resolved:, workspaces:, members:, packages:, text:, edit dst: bytes.as_mut_slice())
	if not normalize:
		if code!=0 or expected!=0: return 1
		return 0
	if code!=2: return 2
	let query=lo_units_membership(action: 1, count:, root:, manifest:, path:, resolved:, workspaces:, members:, packages:, text:, edit dst: bytes.as_mut_slice().take_mut(joined.len))
	if joined.len==0:
		if query!=0 or expected!=0: return 3
		return 0
	if as_u32(query)!=3 or as_u32(query>>32)!=joined.len: return 4
	if not bytes.as_slice().eq_at(0,joined): return 5
	let result=lo_units_membership(action: 2, count:, root:, manifest:, path:, resolved:, workspaces:, members:, packages:, text:, edit dst: bytes.as_mut_slice())
	if result!=expected: return 6
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_membership_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('membership.lsrk').read_text()
    changes={
        'count': ('count!=1', 'count!=2'),
        'join': ('dst[root.len]=47','dst[root.len]=46'),
        'resolved': ('not resolved.eq_at(prefix,path)', 'resolved.eq_at(prefix,path)'),
        'too_long': ('if n>path.len-used: return false','if n>path.len-used: return true'),
        'suffix': ('if n>path.len-used: return false','if n>path.len: return false'),
        'component': ('member[start]!=46', 'member[start]!=45'),
        'package': ('if not found: return false','if found: return false'),
        'workspace': ('member: directory, path:', 'member: directory, path: b""'),
        'member': ('let member=text.tail', 'let member=b""\n\t\t\t\tlet ignored=text.tail'),
        'short': ('need>as_u64(dst.len)', 'need>=as_u64(dst.len)'),
        'match': ('if selected: return lo_units_packages','if not selected: return lo_units_packages'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/membership.js',path/'fault.wasm','oracle/membership.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/membership.js fault.wasm oracle/membership.jsonl',
                refused=rejected)
