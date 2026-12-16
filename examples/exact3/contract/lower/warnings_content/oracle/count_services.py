"""Private-state probes for the same count walk and document consumers as the ABI."""
import struct

NONE=2**32-1

def array(name,values,kind='u32'):
    rows=[f'  var {name}:FixedArray[{kind},{len(values)}]=fixed_new()']
    rows.extend(f'  {name}[{i}]={v}' for i,v in enumerate(values) if v)
    return '\n'.join(rows)+'\n'

def walk():
    # Action parameter, each shadow with index, outer parameter again,
    # file function isolated from the component, then return to root.
    events=[
        (1,0,NONE,0,0),(67,0,NONE,0,2),(61,0,NONE,2,4),
        (54,0,11,0,0),(54,38,12,0,0),(2,0,NONE,0,0),
        (54,76,11,0,0),(2,0,NONE,0,0),(3,0,NONE,0,0),
        (66,0,NONE,6,2),(54,114,11,0,0),(2,0,NONE,0,0),(0,0,NONE,0,0)]
    answers=[2,2,3,3,3,1,4,3,1,6,2,2,10,4,NONE-1]
    text="""
pub fn test_cl_wc_scope_directory() -> bool:
  facets no_gc, fuel
  var types:FixedArray[u32,23]=fixed_new()
  var edges:FixedArray[u32,1]=fixed_new()
  var empty:FixedArray[u32,1]=fixed_new()
  var scopes:FixedArray[u32,23]=fixed_new()
  var bindings:FixedArray[u32,16]=fixed_new()
  var entries:FixedArray[u32,45]=fixed_new()
  var ask:FixedArray[u32,2]=fixed_new()
  var t:FixedArray[u8,152]=fixed_new()
  for i in 0..<4: t[i*38+20]=54
"""
    for i,(tag,first,aux) in enumerate([(12,0,0),(3,0,0),(4,0,0),(9,1,9),(7,2,0)]):
        text+=f'  if cl_warnings_count_type(edit types:types.as_mut_slice(),edit edges:edges.as_mut_slice(),tag:{tag},first:{first},aux:{aux},items:empty.as_slice().take(0))!={i}: return false\n'
    text+=array('events',sum(map(list,events),[]))+array('pairs',[11,2,11,NONE,12,NONE,11,NONE])+array('answers',answers)
    def step(n,expect):
        return f'  if cl_warnings_count_walk(edit t:t.as_mut_slice(),events:events.as_slice(),types:types.as_slice(),answers:answers.as_slice().take({n}),edit pairs:pairs.as_mut_slice(),edit scopes:scopes.as_mut_slice(),edit bindings:bindings.as_mut_slice(),edit entries:entries.as_mut_slice(),edit ask:ask.as_mut_slice())!={expect}: return false\n'
    for i in range(0,len(answers),3):
        text+=step(i,answers[i]+1)
        text+=f'  if ask[0]!={answers[i+1]} or ask[1]!={int(i<12)}: return false\n'
    text+=step(15,0)
    text+="""
  if t[37]!=1 or t[75]!=1 or t[113]!=2 or t[151]!=2: return false
  if scopes[1]!=5 or scopes[2]!=4 or scopes[19]!=0: return false
  if pairs[3]!=1 or pairs[5]!=1 or pairs[7]!=0: return false
  let wrapped=ct_ty_find(types:types.as_slice(),generation:1,ty:4)
  if cl_wc_binding_type(op:62,ty:wrapped)!=2 or cl_wc_binding_type(op:61,ty:wrapped)!=0: return false
  answers[4]=2
"""
    text+=step(15,'CL_WC_BAD')+'  answers[4]=3\n  answers[5]=2\n'+step(15,'CL_WC_BAD')
    text+='  answers[5]=1\n  events[40]=0\n'+step(15,'CL_WC_BAD')+'  return true\n'
    return text+literal_holes()

def literal_holes():
    # A complete plan with no type answers must succeed for each
    # primitive. Other operands must still ask for their own visit.
    text="""
pub fn test_cl_wc_direct_holes() -> bool:
  facets no_gc, fuel
  var t:FixedArray[u8,67]=fixed_new()
  var types:FixedArray[u32,11]=fixed_new()
  var scopes:FixedArray[u32,11]=fixed_new()
  var ask:FixedArray[u32,2]=fixed_new()
  var entries:FixedArray[u32,9]=fixed_new()
  var bindings:FixedArray[u32,4]=fixed_new()
  var pairs:FixedArray[u32,1]=fixed_new()
  var empty:FixedArray[u32,1]=fixed_new()
  var edges:FixedArray[u32,1]=fixed_new()
  if cl_warnings_count_type(edit types:types.as_mut_slice(),edit edges:edges.as_mut_slice(),tag:12,first:0,aux:0,items:empty.as_slice().take(0))!=0: return false
  if cl_warnings_count_type(edit types:types.as_mut_slice(),edit edges:edges.as_mut_slice(),tag:3,first:0,aux:0,items:empty.as_slice().take(0))!=1: return false
  t[12]=17
  t[20]=54
  t[54]=1
"""
    text+=array('events',[1,0,NONE,0,0,54,0,NONE,0,0,0,0,NONE,0,0])
    # A named request still requires provider validation even if the
    # corresponding projection would otherwise look like a literal.
    for tag,length,reply,name in [(56,8,1,NONE),(20,0,2,NONE),(29,0,2,NONE),
                                  (41,0,0,NONE),(70,0,0,NONE),(56,0,0,NONE),(56,8,0,11)]:
        text+=f"""
  events[7]={name}
  t[0]={59+length}
  t[38]={59+length}
  t[50]={length}
  t[58]={tag}
  t[37]=0
  if cl_warnings_count_walk(edit t:t.as_mut_slice(),events:events.as_slice(),types:types.as_slice(),answers:empty.as_slice().take(0),edit pairs:pairs.as_mut_slice(),edit scopes:scopes.as_mut_slice(),edit bindings:bindings.as_mut_slice(),edit entries:entries.as_mut_slice(),edit ask:ask.as_mut_slice())!={0 if reply else 2}: return false
  if t[37]!={reply}: return false
"""
    return text+'  return true\n'

def document(literal):
    # File -> Component -> Action -> If -> Assign -> Template -> Number.
    rows,cells,edges,ranges,kinds=[],[],[],[0,1,1,6],[0,0]
    def node(kind,tag,*args):
        rows.extend([kind,tag,len(cells),len(cells)+len(args)])
        cells.extend(args)
        return len(rows)//4-1
    def seq(*ids):
        ranges.extend([len(edges),len(edges)+len(ids)])
        edges.extend(ids)
        kinds.append(1)
        return len(kinds)-1
    empty=seq()
    s=node(2,0,11,22,33,44,5)
    num=node(58,0,0x4000000000000000,s)
    expr=node(59,1,num)
    text=node(59,0,1)
    template=node(58,2,seq(expr,text),s)
    cond=node(58,3,1,s)
    assign=node(51,1,0,template,s)
    branch=node(51,7,cond,seq(assign),empty,s)
    action=node(49,0,0,empty,empty,seq(branch),s)
    params=node(141,0,NONE,NONE,NONE,empty)
    anatomy=node(13,0,empty,empty)
    members=node(134,0,empty,empty,empty)
    fields=[empty]*21
    fields[0]=fields[4]=0
    fields[10]=seq(action)
    fields[17:]=[params,anatomy,members,s]
    component=node(39,0,*fields)
    expressions=node(17,0,empty)
    names=node(16,0,empty,empty,empty,empty,expressions,NONE,NONE)
    fields=[empty]*29
    fields[0]=names
    for i in (1,15,16,27): fields[i]=NONE
    fields[26]=seq(component)
    root=node(20,0,*fields)
    def row(stop,parent,size,id,tag):
        return struct.pack('<5IB',stop,parent,0,size,id,tag)+bytes(size)
    raw=row(151,0,0,0,0)+row(151,0,16,1,53)+row(125,21,17,2,54)+row(125,58,8,3,56)+row(151,21,5,4,22)
    raw=raw[:-5]+b' cats'
    test='\npub fn test_cl_wc_count_document() -> bool:\n  facets no_gc, fuel\n'
    for label,data,kind in [('rows',rows,'u32'),('cells',cells,'u64'),('edges',edges,'u32'),('ranges',ranges,'u32'),('sites',[1,2,2],'u32')]:
        test+=array(label,data,kind)
    return test+f"""
  var entries:Arena[CsAstEntry]=arena_new(0)
  var links:Arena[CsAstEdge]=arena_new(0)
  var uses:Arena[ClSyntaxUse]=arena_new(0)
  var statements:FixedArray[u32,2]=fixed_new()
  var offsets:FixedArray[u32,3]=fixed_new()
  var children:FixedArray[u32,1]=fixed_new()
  var lease=cs_ast_open(generation:7,edit entries:,edit links:,rows:rows.as_slice(),cells:cells.as_slice(),ranges:ranges.as_slice(),kinds:{literal(bytes(kinds).hex())},edges:edges.as_slice(),text:b"x cats")
  if cl_wc_count_document(edit lease:,root:{root},edit entries:,edit links:,cells:cells.as_slice(),edit uses:,edit statements:statements.as_mut_slice(),edit offsets:offsets.as_mut_slice(),edit children:children.as_mut_slice())!=2: return false
  if statements[0]!={branch} or statements[1]!={assign} or children[0]!={assign} or offsets[1]!=1 or offsets[2]!=1: return false
  if uses.len!=3 or uses.at(2).parent!=1 or uses.at(1).end!=3: return false
  let raw={literal(raw.hex())}
  var t:FixedArray[u8,151]=fixed_new()
  for i in 0..<151: t[i]=raw[i]
  if not cl_warnings_count_sites(edit t:t.as_mut_slice(),rows:rows.as_slice(),cells:cells.as_slice(),sites:sites.as_slice(),ranges:ranges.as_slice(),kinds:{literal(bytes(kinds).hex())},edges:edges.as_slice(),text:b"x cats",root:{root},edit statements:statements.as_mut_slice(),edit offsets:offsets.as_mut_slice(),edit children:children.as_mut_slice()): return false
  if t[45]!=44 or t[49]!=11 or t[53]!=22 or t[57]!=33 or cl_wc_integer(t:t.as_slice(),p:96)!=2: return false
  var dst:FixedArray[u8,512]=fixed_new()
  let n=cl_warnings_counts(t:t.as_slice(),edit dst:dst.as_mut_slice())
  if n<=12 or n>=CL_WC_FULL: return false
  sites[0]=3
  return not cl_wc_count_project(edit t:t.as_mut_slice(),lease:,edit entries:,cells:cells.as_slice(),uses:,sites:sites.as_slice())
"""
