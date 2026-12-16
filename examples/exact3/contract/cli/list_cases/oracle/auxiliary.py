"""Replay the two non-source inputs with the types and vocabulary owners."""
from pathlib import Path
import hashlib,sys

def lexical(cli,work,events):
    src=(cli/'vendor/contract/types/shared/lexical.lsrk').read_text()
    tests=[src,'''
fn cli_region_count(s: Slice[u32], start: u32) -> u32:
	var frame=start
	var regions: u32=0
	for hop in 0..<s[1]:
		if frame==0: return regions
		if s[4+frame*4]==1: regions+=1
		frame=s[3+frame*4]
	return 4294967295

pub fn test_cli_scope_branches() -> bool:
	facets no_gc, fuel
	var s: FixedArray[u32, 128]=fixed_new()
	var b: FixedArray[u32, 128]=fixed_new()
	var heads: FixedArray[u32, 3]=fixed_new()
''']
    ids={}
    def key(v):return ids.setdefault(v,len(ids))
    def emit(line):tests.append('\t'+line)
    for i,line in enumerate(events):
        _,op,branch,*values=line.split('\t')
        head=f'heads[{branch}]'
        if op=='start':
            emit('if not ct_scope_create(edit scopes: s.as_mut_slice(), generation: 1): return false')
            emit(head+'=0')
        elif op=='clone':emit(head+'=heads['+values[0]+']')
        elif op=='push':
            emit(f'let child{i}=ct_scope_child(edit scopes: s.as_mut_slice(), generation: 1, parent: {head}, kind: {values[0]})')
            emit(f'if child{i}>=s[1]: return false')
            emit(f'{head}=child{i}')
        elif op=='pop':
            emit(f'if {head}==0: return false')
            emit(f'let parent{i}=s[3+4*{head}]')
            emit(f'{head}=parent{i}')
        elif op=='depth':
            emit(f'if cli_region_count(s: s.as_slice(), start: {head})!={values[0]}: return false')
        elif op=='bind':
            n,k,j,t=values
            emit(f'if not ct_scope_edit(edit scopes: s.as_mut_slice(), edit bindings: b.as_mut_slice(), generation: 1, scope: {head}, position: 0, name: {key(n)}, kind: {k}, index: {j}, ty: {key(t)}): return false')
        else:
            assert op=='lookup'
            r=f'result{i}'
            emit(f'let {r}=ct_scope_resolve(scopes: s.as_slice(), bindings: b.as_slice(), generation: 1, scope: {head}, name: {key(values[0])})')
            if values[1]=='none':emit(f'if {r}.status!=0: return false')
            else:
                n,k,j,t=values
                emit(f'if {r}.status!=2 or {r}.kind!={k} or {r}.index!={j} or {r}.ty!={key(t)}: return false')
    emit('return true')
    (work/'scope_test.lsrk').write_text('\n'.join(tests)+'\n')

def stage(cli,work,events,args):
    assert len(events)==30 and args[0]=='vocab'
    lexical(cli,work,events)
    root=cli/'vocabulary'
    sys.path.insert(0,str(root/'oracle'))
    import command_replay,stage
    unit=stage.full(root,work,command_replay.order)
    answer=(work/'vocab.out').read_text()
    assert answer
    suite=command_replay.tests([(args[1:],(0,answer,''))])
    (work/'vocab_test.lsrk').write_text(unit+'\n'+suite)
    digest=hashlib.sha256(('\n'.join(events+args)+'\n'+answer).encode()).hexdigest()
    (work/'auxiliary.sha256').write_text(digest+'\n')
