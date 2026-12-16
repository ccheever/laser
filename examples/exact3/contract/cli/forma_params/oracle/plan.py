import json,struct
from extra import Packet

def op(code,n):
    return bytes([code])+struct.pack('<I',n)

def tests(oracle,literal,unit=None):
    s=''
    if unit!='flow_rows':
        p=Packet(8)
        def prog(b):
            i=p.row(len(b));p.buf.extend(b)
            return i
        def words(values):
            return p.ids([p.row(p.string(v),int(v=='ROLE')) for v in values])
        def progs(values):
            return p.ids([p.row(p.string(v),prog(b)) for v,b in values])
        # Both cycles and forward edges. A comparison and a malformed
        # prefix do not seed the set. The store carries a bound local.
        def string(i):return op(2,i)
        def slot(i):return op(6,i)
        def derive(i):return op(7,i)
        aliases=p.strings(['x','y'])
        token=p.string('t')
        synthetic=words(['unused','mix(x)','mix(t)'])
        values=words(['t','xx x','ROLE','f(mix(x))','mix(t)','unknown'])
        slots=progs([('forward',derive(0)),('stored',b''),('cold',string(0)+b'\x15'),('dead',string(0)+b'\xff'),('cycle',slot(4)),('root',string(1)),('later',slot(5))])
        actions=progs([('',string(0)+b'\x25\x26\0\0'+op(34,1)),('',slot(1)+op(34,100)),('',slot(2)+op(34,2))])
        derives=progs([('shade',slot(1)),('bad',slot(7)),('two',string(0))])
        color=p.string(' color ')
        parts=p.ids([p.row(p.string('other'),3,24),p.row(color,1,0xffffffff),p.row(color,3,55),p.row(color,3,56)])
        empty=p.ids([])
        rows=[]
        expected=[]
        for code,look,via in [(slot(2),0,False),(derive(1),0,False),(slot(3),0,False),(slot(4),0,False),
            (slot(0),0,{'slot':'forward'}),(slot(1),1,{'slot':'stored'}),(derive(0),2,{'derive':'shade'}),
            (string(0),0,None),(string(1),1,{'token':'x'}),(string(2),2,None),
            (string(3),0,{'synthetic':'mix(x)','through':{'token':'x'}}),
            (string(4),1,{'synthetic':'mix(t)','through':None}),
            (derive(2)+slot(6),0,{'slot':'later'}),(slot(5)+string(1),0,{'token':'x'}),
            (derive(2)+derive(0),0,{'derive':'two'}),(slot(5)+slot(0),2,{'slot':'root'}),
            (slot(999)+derive(999),0,False),(string(0)+b'\xff',0,False)]:
            i=len(rows)
            rows.append(p.row(prog(code),color,i,look,parts if i<13 else empty,8))
            if via==False:continue
            obj=dict(site=i,row=' color ',place=55 if not look and i<13 else 8)
            if i<13 or look:obj['state']=['active','hover','focus-visible'][look]
            if via:obj['via']=via
            expected.append(obj)
        b=p.finish(aliases,token,synthetic,values,slots,actions,derives,p.ids(rows))
        x=json.dumps(expected,separators=(',',':')).encode()
        s+=f"""
@export_abi
pub fn test_cli_fp_plan() -> bool:
	var dst: FixedArray[u8,4096]=fixed_new()
	let b={literal(b)}
	if cli_fp_plan_sites(b: b"",edit dst: dst.as_mut_slice())!=-2: return false
	if cli_fp_plan_sites(b:,edit dst: dst.as_mut_slice().take_mut({len(x)-1}))!=-1: return false
	if cli_fp_plan_sites(b:,edit dst: dst.as_mut_slice().take_mut({len(x)}))!={len(x)}: return false
	return dst.as_slice().eq_at(0,{literal(x)})
"""
        for i in range(2):
            values=p.ids([p.row(p.string('t'),0)])
            slots=progs([('s',string(0) if i else b'')])
            actions=progs([('',string(0)+op(34,0))])
            loan=p.finish(aliases,token,empty,values,slots,actions,empty,empty)
            s+=f"""
@export_abi
pub fn test_cli_fp_short_edges_{i}() -> bool:
	facets fuel
	var held: Arena[u32]=arena_new(0)
	var ops: Arena[CliFpOp]=arena_new(0)
	var edges: Arena[CliFpEdge]=arena_new(1)
	var aliases: Arena[CliFpVia]=arena_new(0)
	return not cli_fp_flow(b: {literal(loan)},aliases:,edit ops:,edit edges:,edit held:)
"""
    s+="""
@export_abi
pub fn test_cli_fp_edge_capacity() -> bool:
	facets fuel
	var rows: Arena[CliFpEdge]=arena_new(0)
	if not rows.push(CliFpEdge(target: 0,source: 1)): return false
	if not rows.push(CliFpEdge(target: 1,source: 2)): return false
	if not rows.push(CliFpEdge(target: 2,source: CLI_FP_NONE)): return false
	if not rows.push(CliFpEdge(target: 4,source: 0)): return false
	if not rows.push(CliFpEdge(target: 3,source: 4)): return false
	if not rows.push(CliFpEdge(target: 3,source: 3)): return false
	var little: Arena[u32]=arena_new(4)
	if cli_fp_close(edges: rows,edit held: little,size: 4): return false
	var held: Arena[u32]=arena_new(0)
	if not cli_fp_close(edges: rows,edit held:,size: 4): return false
	return held.len==4 and held.at(0)==1 and held.at(1)==1 and held.at(2)==1 and held.at(3)==0
"""
    return s
