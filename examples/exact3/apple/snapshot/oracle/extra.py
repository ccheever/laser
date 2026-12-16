"""Independent replay for the K owner core and refusal writer."""
from pathlib import Path

def branches():
    # Physical slots deliberately differ from sibling rank. Include zero
    # and the largest key, a singleton and a missing middle key.
    def test(which,change='',valid=False):
        header=[0]*8
        header[5]=4
        header[7]=1
        rows=header+[9,0,0,0,0,0,0,0, 0,0,0,9,1,1,0,0, 0xffffffff,0,0,9,0,1,0,0, 1,0,0,0,0,1,0,0]
        lines=['@export_abi',f'pub fn test_apple_branch_{which}() -> bool:', '\tfacets fuel']
        def put(line): lines.append('\t'+line)
        put('var index: Arena[AppleBranch]=arena_new(0)')
        for name,kind,length in [('rows','u32',40),('geom','u32',20),('ids','u32',4),('links','u32',9),('coords','f64',8)]:
            if isinstance(change,dict): length=change.get(name,length)
            put(f'var {name}: FixedArray[{kind}, {length}]=fixed_new()')
        for i,v in enumerate(rows):
            if v: put(f'rows[{i}]={v}')
        put('geom[5]=1065353216')
        put('geom[6]=3221225472')
        call='apple_branch_prepare(edit index:, rows: rows.as_slice(), geom: geom.as_slice(), edit links: links.as_mut_slice(), edit ids: ids.as_mut_slice(), edit coords: coords.as_mut_slice())'
        if isinstance(change,tuple): call=call.replace(*change)
        elif isinstance(change,str) and change: put(change)
        if not valid:
            put('return not '+call)
            return '\n'.join(lines)
        put('if not '+call+': return false')
        for name,want in [('ids',[9,0,4294967295,1]),('links',[1,9,2,4294967295,0,1,1,0,0])]:
            for i,x in enumerate(want): put(f'if {name}[{i}]!={x}: return false')
        put('if coords[2]!=1.0 or coords[3]!=-2.0: return false')
        for node,size,start in [(0,1,6),(9,2,3),(1,0,9),(4294967295,0,8),(8,0,0)]:
            put(f'if apple_branch_span(index:, id: {node})!={size*2**32+start}: return false')
        put('return not '+call)
        return '\n'.join(lines)
    changes=['',('rows.as_slice()','rows.as_slice().take(7)'),'rows[19]=8\n\trows[7]=2','rows[5]=5','rows[7]=5','rows[16]=9','rows[19]=8','rows[20]=2','rows[12]=1',
             'rows[21]=0','rows[7]=2',('geom.as_slice()', 'geom.as_slice().take(19)')]
    for name,n in [('links',8),('ids',3),('coords',7)]:
        changes.append({name:n})
    body,owner=Path('branches.lsrk').read_text().split('owner AppleBranches:')
    # Lift the real method, including its short-header guard, into the Wasm tests.
    from textwrap import dedent
    stage=dedent(owner[owner.index('\tfn stage'):owner.index('\tfn span')])
    body+=stage.replace('fn stage(', 'fn apple_branch_prepare(edit index: Arena[AppleBranch], ')
    return body+'\n'.join(test(i,c,i==0) for i,c in enumerate(changes))

def response():
    body='from "number.lsrk" import base_digits\n'+Path('response.lsrk').read_text()
    for i,(scene,desktop,known,node,text,expected) in enumerate([
        (False,False,True,1,"Canvas","uikit does not present Canvas (node 1); see scene/tables/scene.json"),
        (False,True,False,4294967295,"","appkit does not present a value outside the scene's table (node 4294967295); see scene/tables/scene.json"),
        (True,False,True,0,"bad","bad; request a whole snapshot with Engine::refuse")]):
        n=len(expected)
        args=f'scene: {str(scene).lower()}, desktop: {str(desktop).lower()}, known: {str(known).lower()}, node: {node}, text: b"{text}"'
        body+=f'''
@export_abi
pub fn test_apple_message_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	let expected=b"{expected}"
	var short: FixedArray[u8, {n-1}]=fixed_new()
	short[0]=17
	dst[{n}]=23
	var exact: FixedArray[u8, {n}]=fixed_new()
	if apple_snapshot_message({args}, edit dst: exact.as_mut_slice())!={n}: return false
	if not exact.as_slice().eq_at(0,expected): return false
	if apple_snapshot_message({args}, edit dst: short.as_mut_slice())!={n} or short[0]!=17: return false
	if apple_snapshot_message({args}, edit dst: dst.as_mut_slice())!={n}: return false
	for j in 0..<{n}:
		if dst[j]!=expected[j]: return false
	return dst[{n}]==23
'''
    return body

def source(name):
    return globals()[name]()

def pixel(join=True):
    body=Path('pixel.lsrk').read_text()
    if join:
        grid=Path('vendor/scene/pixel_grid.lsrk').read_text()
        body=grid.split('fn scene_origin(')[0]+grid[grid.index('fn scene_grid_search('):grid.index('// Forest contains')]+body
    if join:
        import regressions
        body+='\n'+regressions.tests('pixel')
    test='''
@export_abi
pub fn test_apple_pixels() -> bool:
	facets fuel
	var keys: FixedArray[u32,2]=fixed_new()
	var grid: FixedArray[f64,6]=fixed_new()
	var rect: FixedArray[u64,4]=fixed_new()
	var dst: FixedArray[u64,4]=fixed_new()
	var small: FixedArray[u64,3]=fixed_new()
	keys[1]=9
	grid[3]=1.0
	grid[4]=0.25
	rect[0]=0x3fd0000000000000
	rect[1]=0x8000000000000000
	rect[2]=0xfff0000000000000
	rect[3]=0x7ff0000000000000
'''
    call='apple_snapshot_pixels(keys: keys.as_slice(), grid: grid.as_slice(), present: true, parent: 9, rect: rect.as_slice(), edit dst: dst.as_mut_slice())'
    for old,new in [('rect.as_slice()', 'rect.as_slice().take(3)'),('grid.as_slice()', 'grid.as_slice().take(4)'),('dst.as_mut_slice()', 'small.as_mut_slice()')]:
        test+='\tif '+call.replace(old,new)+': return false\n'
    return body+test+f'''	if not {call}: return false
	for j in 0..<4:
		if dst[j]!=rect[j]: return false
	grid[0]=1.0
	if not {call}: return false
	if dst[0]!=0x3ff0000000000000 or dst[1]!=0: return false
	if dst[2]!=0xfff8000000000000 or dst[3]!=0x7ff8000000000000: return false
	grid[4]=f64_from_bits(0xfff0000000000000)
	if not {call} or dst[0]!=0xfff8000000000000: return false
	grid[4]=0.0
	rect[0]=0x7f80000000000000
	if not {call} or dst[0]!=rect[0]: return false
	rect[0]=0xfff0000000000000
	rect[1]=0x7ff0000000000000
	rect[2]=0
	rect[3]=0
	if not {call}: return false
	return dst[0]==0xfff8000000000000 and dst[1]==0x7ff8000000000000 and dst[2]==dst[0] and dst[3]==dst[1]
'''

def catalogue(join=True):
    provider=Path('vendor/scene/tier.lsrk').read_text().split('// Changes are pairs')[0]
    body=provider.replace('@export_abi\n','')+Path('catalogue.lsrk').read_text()
    if not join: return body
    ordinal=Path('admission.lsrk').read_text().split('pub fn apple_snapshot_ordinal',1)[1].split('fn apple_snapshot_profile',1)[0]
    return 'pub fn apple_snapshot_ordinal'+ordinal+body+'\n'+Path('oracle/catalogue.lsrk').read_text()
