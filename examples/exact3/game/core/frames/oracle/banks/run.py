"""Replays of the published operations in independent Frames graphs."""
from pathlib import Path
import os,runpy,sys,tempfile
here=Path(__file__).resolve().parent
home=here.parents[1]
core=Path(os.environ.get('FRAMES_CORE',home.parent))
base=core/'oracle/base'
shared=core/'shared'
sys.path[:0]=[str(here.parent/'adapter'),str(here.parent)]
from session.run import replay,vector
from run_owner import source
internal=runpy.run_path(str(core/'oracle/shared.py'))['internal']

def provider(part):
    return runpy.run_path(str(base/(part+'_provider.py')))['source'](core)

def parts(name):
    if name in ('live_users','live_pages'):
        import directories
        body=directories.source(name[5:])+'\n'
        src=(here/(name+'.lsrk')).read_text()
        if name=='live_users': return body+vector('depusers',src)
        return body+(here/'inspect.lsrk').read_text()+'\n'+src
    if name=='mixed':
        first,mixed,entity,*_=(here.parent/'fixes.txt').read_text().splitlines()
        scope,raw=first.split('|')
        high,low=scope.split()
        import json
        key='b"'+''.join('\\x%02x'%x for x in json.loads(raw))+'"'
        args=f'high: {high}, low: {low}, key: {key}, mixed: {mixed.split()[1]}, entity: {entity.split()[1]}'
        conflict=(home/'publish.lsrk').read_text().split('pub fn gc_frames_conflict')[1].split('\n\n')[0]
        body=(home/'run_loans.lsrk').read_text().split('// Only the folded')[0]
        return '\n'.join([source(),internal(shared/'pieces.lsrk'),body.replace('@export_abi\n',''),
                          'pub fn gc_frames_conflict'+conflict,(here/'mixed.lsrk').read_text().replace('PEERS',args)])
    if name=='pressure':
        body=source()
        for func,fault in [('gc_owner_instance','if value.len==3: return false'),
                           ('gc_run_declare','if look==77: return 4294967295'),
                           ('gc_run_drop','if rows.len==1: return false')]:
            start=body.index('fn '+func+'(')
            pos=body.index('\n',start)+1
            while body[pos:].startswith(('\tfacets ','\trequires ')):
                pos=body.index('\n',pos)+1
            body=body[:pos]+'\t'+fault+'\n'+body[pos:]
        return body+'\n'+(here/'run_pressure.lsrk').read_text()
    if name=='live_run':
        return source()+'\n'+vector('runindex',(here/'live_run.lsrk').read_text())
    if name=='run_loans':
        return ('\n'.join([provider('wake'),internal(shared/'wake.lsrk'),internal(shared/'pieces.lsrk'),
                          (home/'run_loans.lsrk').read_text()]).replace('@export_abi\n','')+
                '\n'+vector('pieces',vector('wake',(here/'run_loans.lsrk').read_text(),'WAKE_')))
    deps={'summary':['summary_ops','read_ops'],'markcache':['effective'],'depusers':['banks'],
          'scopetable':[],'roots':['root_ops'],'scopeloans':['look_buffer','proof'],
          'wake':['wake_ops'],'pieces':[]}
    for part in deps[name]+[name]:
        p=Path(part+'.lsrk')
        if part.endswith('_ops'):
            p.write_text(provider({'read':'recording','root':'roots'}.get(part[:-4],part[:-4])))
        else:
            p.write_bytes((shared/p).read_bytes())
    # Keep the lead's trace driver intact. Compare each word here in
    # every arm, including order, work, refused calls and lifetimes.
    text=(shared/(name+'_test.lsrk')).read_text().replace('pub fn test_gc_','pub fn test_gc_frames_bank_')
    if name=='scopeloans':
        import directories
        body=directories.source('users')+'\n'+(here/'proof_turn.lsrk').read_text()
        marker='\tdst[0]=as_u64(p.first.rows'
        assert text.count(marker)==1
        text=text.replace(marker,'''	if not gc_frames_proof_turn(s:, page: p, edit turns: e, edit bank: b, expected: src): return false
	if not gc_frames_proof_turn(s:, page: q, edit turns: j, edit bank: g, expected: src): return false
'''+marker)+'\n'+body
    if name in ('roots','scopeloans'):
        import re
        for file,fn in [('driver','reset_sequence'),('scopes','turn'),('attempt','decide')]:
            code=(home/(file+'.lsrk')).read_text()
            body,=re.findall(r'^pub fn gc_frames_'+fn+r'\(.*\n(?:\t.*\n)+',code,re.M)
            text+='\n'+body
        if name=='roots': text+='\n'+(here/'restore.lsrk').read_text()
    if name=='summary':
        words=(here.parent/'fold.txt').read_text().split()
        raw=b''.join(int(n).to_bytes(8,'little') for n in words)
        text+='\n'+(here/'source.lsrk').read_text().replace('FOLDS','b"'+''.join('\\x%02x'%x for x in raw)+'"')
    assert 'pub fn gc_'+name+'_trace(' in text
    n,m=[len((base/(name+suffix+'.txt')).read_text().split()) for suffix in ('-input','')]
    return vector(name,text.replace('@export_abi\n','')+f'''
fn gc_frames_{name}_check(src, expected: Slice[u8]) -> bool:
	facets fuel
	var words: FixedArray[u64,{n}]=fixed_new()
	var dst: FixedArray[u64,{m}]=fixed_new()
	for i in 0..<{n}: words[i]=gc_frames_word(src:, i:)
	if not gc_{name}_trace(src: words.as_slice(), edit dst: dst.as_mut_slice()): return false
	for i in 0..<{m}:
		if dst[i]!=gc_frames_word(src: expected, i:): return false
	return true

pub fn test_gc_frames_{name}_check() -> bool:
	facets fuel
	return gc_frames_{name}_check(src: INPUT, expected: EXPECTED)
''')

def graphs(name):
    yield name,parts(name)
    if name=='live_run':
        yield 'pressure',parts('pressure')
    if name in ('live_users','live_pages'):
        import directories
        part=name[5:]
        body=directories.source(part)
        test=(here/(part+'_pressure.lsrk')).read_text()
        # A separate build restricts a single native arena to one byte.
        for field in {'users':['cells','wake'], 'pages':['tables','inactive']}[part]:
            prefix='\n\t'+field+': Arena['
            assert body.count(prefix)==1
            start=body.index('arena_new(0)',body.index(prefix))
            yield field,body[:start]+body[start:].replace('arena_new(0)','arena_new(1)',1)+'\n'+test

if __name__=='__main__':
    for name in sys.argv[1:]:
        print(name,flush=True)
        os.chdir(tempfile.mkdtemp(prefix='frames-'+name+'.'))
        for label,src in graphs(name):
            replay(src,bool(os.environ.get('KMUTATE_ROOT')))
