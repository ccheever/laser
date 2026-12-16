from pathlib import Path
import json
from replay import lit

def state(vectors):
    _,clean,_,_,patched=next(v for v in map(json.loads,vectors.read_text().splitlines()[1:]) if v[0]=='Head.swift' and v[2] is None)
    intro=f'''
	var job: FixedArray[u64,24]=fixed_new()
	var done: FixedArray[u64,8]=fixed_new()
	var bytes: FixedArray[u8,4096]=fixed_new()
	var target: FixedArray[u8,64]=fixed_new()
	let source={lit(clean)}
	job[0]=55
	job[7]=2
'''
    call='at_stage_development_sources(development: true, path: b"a/apple//./swift/Head.swift/", dir: b"root/new", clean: source, done: done.as_slice(), edit job: job.as_mut_slice(), edit bytes: bytes.as_mut_slice(), edit target: target.as_mut_slice())'
    def step(op,n=0,err=0,extra=''):
        return f'''
	done[0]=job[9]
	done[1]=job[10]
	done[2]=job[11]
	done[3]=job[12]
	done[4]={n}
	done[5]={err}
	done[6]=job[13]
	done[7]={n}
	if {call}!={op}: return false
'''+extra
    start=step(2)
    read=start+step(8)+step(8,err=4)+step(8,3)
    # A full buffer requests growth before another read. Simulate a longer
    # initialized loan by taking only the first count from a larger allocation.
    read+=step(1,len(clean.encode())-3)
    read+='\tif job[13]!=1 or job[15]<=job[17]: return false\n'
    read+=step(8).replace('clean: source','clean: sourceWithRoom')+step(3)
    read=read.replace('\tdone[0]=job[9]',f'\tlet sourceWithRoom={lit(clean+"!")}\n\tdone[0]=job[9]',1)
    mkdir=read+step(6)+step(6,err=2)+step(4,err=17)+step(6,1)+step(2)
    write=mkdir+step(12)
    good=write+step(12,err=4)+step(12,2)+step(3,len(patched.encode())-2)+step(0)
    good+=f'''	if not bytes.as_slice().eq_at(0,{lit(patched)}): return false
	if not target.as_slice().eq_at(0,b"root/new/seeded_swift/Head.swift"): return false
	return job[6]==1 and job[7]==1 and job[8]==1 and job[20]==32
'''
    error='\treturn job[6]==0 and job[7]==2 and job[8]==0\n'
    stale=start+f'''	if {call}!= -4 or job[1]!=1 or job[3]!=2: return false
	job[5]=1
'''+step(3)+step(-3)+error
    missing=next(v for v in map(json.loads,vectors.read_text().splitlines()[1:]) if v[0]=='Head.swift' and 'found 0' in v[4])
    no_match=start+step(8)+step(8,len(missing[1].encode()))+step(3)+step(-2)
    no_match=no_match.replace('clean: source','clean: badSource')
    no_match=f'\tlet badSource={lit(missing[1]+"!")}\n'+no_match
    no_match+=f'\tif job[18]!={len(missing[4])} or not bytes.as_slice().eq_at(0,{lit(missing[4])}): return false\n'+error
    slash=good.replace('dir: b"root/new"', 'dir: b"root/new/"')
    plain=(read+step(6)+'\treturn job[19]==8 and job[20]==19 and target.as_slice().eq_at(0,b"root/new/Head.swift")\n').replace('at_stage_development_sources(development: true,','at_stage_sources(').replace('done: done.as_slice()', 'seed: b"", only: false, done: done.as_slice()')
    short=(read+step(1)+'\treturn job[13]==3 and job[15]==32\n').replace('target: target.as_mut_slice()', 'target: target.as_mut_slice().take_mut(31)')
    grow=start+step(1).replace('clean: source','clean: b""')+step(3,err=12)+step(-1)+error
    cases=[good,slash,plain,short,grow,stale,no_match,start+step(-1,err=2)+error,start+step(8)+step(3,err=5)+step(-1)+error,
           write+step(3)+step(-7)+error,write+step(3,err=28)+step(-1)+error,
           read+step(6)+step(4,err=17)+step(-1)+error]
    return Path('oracle/state.lsrk').read_text()+''.join(f'\npub fn test_stage_{i}() -> bool:\n'+intro+body for i,body in enumerate(cases))
