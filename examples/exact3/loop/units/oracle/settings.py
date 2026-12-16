from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','settings_'+name+'.rs').read_text()+'\n' for name in names)


def region(code):
    a=code.index('        let reserved = crate::hourly::schedule::EARLY_TARGET;')
    b=code.index('        if in_git {',a)
    return a,b


def reference(code):
    a,b=region(code)
    body=code[a:b]
    for before,after in [
        ('for u in &mut units {','''for u in units.iter_mut() {
            let mut reason=0;
            let mut replacement=0;'''),
        ('u.builds = Some(reason.clone());','''u.builds = Some(reason.clone());
                replacement=u32::MAX;'''),
        ('if let Some(reason) = settings.hourly_builds.get(&u.check) {','''if let Some(detail) = settings.hourly_builds.get(&u.check) {
                reason=settings.hourly_builds.keys().position(|k|k==&u.check).unwrap() as u32+1;'''),
        ('u.builds = Some(reason.clone());','u.builds = Some(detail.clone());'),
        ('u.exclusive.clone_from(resources);','''u.exclusive.clone_from(resources);
                replacement=settings.hourly_resources.keys().position(|k|k==&u.check).unwrap() as u32+1;'''),
        ('            if u.linux_budget_ms == Some(0)','''            plan.extend([reason,replacement,u.quiet as u32]);
            if u.linux_budget_ms == Some(0)''')]:
        assert body.count(before)==1, before
        body=body.replace(before,after)
    return '''fn lo_settings_reference(units:&mut [Unit],settings:&Settings)->Result<Vec<u32>,String>{
    let mut plan=Vec::new();
'''+body+'''    Ok(plan)
}
'''


def instrument(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'''        let data=lo_settings_data(&units,&settings);
        let result=lo_settings_reference(&mut units,&settings);
        lo_settings_log(&data,&result);
        result?;
'''+code[b:]+'\n'+helper('data','sample','log')+reference(code))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'        lo_settings_port(&mut units,&settings)?;\n'+code[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('data','sample','adapter','compare')+reference(code))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().splitlines()})
    calls=[]
    width=state=out=1
    for line in rows:
        ids,checks,words,tools,builds,resources,names,text,expected,error=json.loads(line)
        values=ids+checks+words+tools+builds+resources+names
        width=max(width,len(values))
        state=max(state,3*len(ids)+1)
        message=(error or '').encode()
        out=max(out,len(message))
        status=expected or []
        raw=encode(struct.pack('<'+'Q'*len(values),*values))
        plan=encode(struct.pack('<'+'I'*len(status),*status))
        args=f'text: {encode(text.encode())}, raw: {raw}, n: {len(ids)}, nt: {len(tools)}, nb: {len(builds)}, nr: {len(resources)}'
        calls.append(f'lo_settings_case({args}, plan: {plan}, error: {encode(message)})')
    header=f"""fn lo_settings_case(text,raw: Slice[u8], n,nt,nb,nr: u32, plan,error: Slice[u8]) -> bool:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var cells: FixedArray[u32, {state}]=fixed_new()
	var dst: FixedArray[u8, {out}]=fixed_new()
	let count=raw.len/8
	for i in 0..<count:
		data[i]=raw.read_u64_le(i*8)
	let input=data.as_slice().take(count)
	let ids=input.take(n)
	let checks=input.tail(n).take(n)
	let rows=input.tail(2*n).take(4*n)
	let tools=input.tail(6*n).take(nt)
	let builds=input.tail(6*n+nt).take(nb)
	let resources=input.tail(6*n+nt+nb).take(nr)
	let names=input.tail(6*n+nt+nb+nr)
	let status=lo_units_settings(checks:, rows:, tools:, builds:, resources:, names:, text:, edit cells: cells.as_mut_slice().take_mut(3*n+1))
	if status==0:
		if error.len!=0 or plan.len!=12*n: return false
		for i in 0..<3*n:
			if cells[i]!=plan.read_u32_le(4*i): return false
		return true
	if error.len==0: return false
	let code=as_u32(status)
	let at=as_u32(status>>32)
	var key: u64=0
	if code==1:
		key=resources[2*(at-1)]
	else if at!=0:
		key=ids[at-1]
	let subject=text.tail(as_u32(key>>32)).take(as_u32(key))
	let size=lo_units_settings_message(code:, subject:, edit dst: dst.as_mut_slice().take_mut(error.len))
	return size==as_u64(error.len) and dst.as_slice().eq_at(0,error)
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),10):
        tests.extend([f'pub fn test_lo_settings_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+10],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    parts=[]
    for stem in ['catalog','lookup','resource_lines','diagnostic','escapes','command','budget','definition_paths','limits','settings_match','settings','settings_message']:
        text=Path(stem+'.lsrk').read_text()
        if stem=='command': text=text[:text.index('fn lo_units_allowed')]
        if stem=='budget': text=text[:text.index('fn lo_units_command_cmp')]
        parts.extend(s for s in text.splitlines(True) if not s.startswith('from '))
    source='from "base.lsrk" import base_scalar, base_whitespace\nfrom "schedule.lsrk" import lo_schedule_defaults, lo_schedule_early_name\n'+''.join(parts)
    changes={
        'reserved': ('names:, text:, reserved:): return ((as_u64(i)+1)<<32)|1','names:, text:, reserved:): return ((as_u64(i)+1)<<32)|2'),
        'tool': ('slots: cells): return 3','slots: cells): return 5'),
        'reason': ('builds[2*i+1], text:): return 4','builds[2*i+1], text:): return 3'),
        'blank': ('list[j], text:): return 5','list[j], text:): return 4'),
        'gate': ('(gate and (build!=0','(not gate and (build!=0'),
        'directory': ('build!=0: cells[3*i+1]=0xffffffff','build!=0: cells[3*i+1]=0'),
        'apple': ('word: b"cache:apple-"','word: b"cache:apple"'),
        'linux': ('if rows[4*i+1]==0:', 'if rows[4*i+1]!=0:'),
        'measured': ('(flags&768)!=0', '(flags&256)!=0'),
        'slots': ('if (flags&64)!=0 or','if (flags&64)==0 or'),
        'override': ('if replace!=0: exclusive=', 'if replace>1: exclusive='),
        'search': ('if order==1: return mid+1','if order==1: return mid'),
        'subject': ('settings.hourly_resources: \\x22', 'settings.hourly_resources \\x22'),
        'size': ('if need>as_u64(cells.len) or rows.len/4!=n','if need>=as_u64(cells.len) or rows.len/4!=n'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/settings.js',path/'fault.wasm','oracle/settings.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/settings.js fault.wasm oracle/settings.jsonl',
                refused=rejected)
