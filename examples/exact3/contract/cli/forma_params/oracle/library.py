from extra import Packet
import json

def tests(oracle,literal):
    body="""
@export_abi
pub fn test_cli_fp_library() -> bool:
	var dst: FixedArray[u8,4096]=fixed_new()
"""
    def check(p,token_list,values):
        def strings(ss):return p.strings(ss)
        def component(e):
            parts=p.ids([p.row(p.string(t['name']),strings(t['groups']),int(t['slot'])) for t in e['parts']])
            variants=p.ids([p.row(p.string(t['prop']),strings(t['options'])) for t in e['variants']])
            rows=lambda t:p.ids([p.row(p.string(k),p.string(v)) for k,v in t['rows']])
            chain=p.ids([p.row(p.string(t['tag']),rows(t)) for t in e['chain']])
            return p.row(p.string(e['identity']),p.string(e['name']),parts,variants,int(e['library']),chain)
        tokens=p.ids([p.row(p.string(k),strings(v),strings(b)) for k,v,b in token_list])
        entries=p.ids([component(e) for e in values])
        packet=p.finish(tokens,entries)
        data=json.dumps(values,separators=(',',':'),ensure_ascii=False).encode()
        return f'''
	if cli_library(b: {literal(packet)},edit dst: dst.as_mut_slice().take_mut({len(data)-1}))!=-1: return false
	if cli_library(b: {literal(packet)},edit dst: dst.as_mut_slice().take_mut({len(data)}))!={len(data)}: return false
	if not dst.as_slice().eq_at(0,{literal(data)}): return false
'''
    minimal=dict(identity='',name='é',parts=[],variants=[],library=False,chain=[])
    body+=check(Packet(2),[],[])
    body+=check(Packet(2),[],[dict(minimal,chain=[dict(tag='x',rows=[['a','calc(space.md + radius.sm + space.md)']],tokens=['space.md','radius.sm'])])])
    tokens=[('a',['b','c','a'],['space.lg']),('b',['a','foo'],[]),('c',['d'],[]),('a',['no'],[]),('d',[],['space.xs']),('radius.full',[],['radius.lg'])]
    rows=[dict(tag=' tag ',rows=[['pad',' a '],['foo','a'],['row','b']],tokens=['a','b','c','space.lg','d','space.xs','foo']),
          dict(tag='col',rows=[['x','calc(c + space.md + radius.full)']],tokens=['space.md','radius.full','c','d','space.xs','radius.lg']),
          dict(tag='r',rows=[['x','radius.full']],tokens=['radius.full','radius.lg']),
          dict(tag='x',rows=[['f','a.a $b- xéa é c']],tokens=['a','b','c','space.lg','d','space.xs','foo']),
          dict(tag='',rows=[],tokens=[])]
    parts=[dict(name='one',groups=['blue','green'],slot=True),dict(name='two',groups=[],slot=False)]
    variants=[dict(prop='kind',options=['a','b']),dict(prop='q',options=[])]
    body+=check(Packet(2),tokens,[dict(identity='f#A',name='"x\n',parts=parts,variants=variants,library=True,chain=rows),minimal])
    p=Packet(1)
    origin=p.row(p.string('a'),p.strings(['b']),p.ids([]))
    b=p.finish(p.ids([origin]))
    body+=f"""
	var once: Arena[CliFpRange]=arena_new(8)
	var seen: Arena[u32]=arena_new(0)
	var todo: Arena[u32]=arena_new(0)
	if cli_fp_reached(b: {literal(b)},row: {origin},edit all: once,edit seen:,edit todo:): return false
	return once.len==1
"""
    return body
