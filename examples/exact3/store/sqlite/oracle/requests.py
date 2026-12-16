# Completion scripts exercise private suspension points, including
# failures that cannot be injected into a real filesystem reliably.
def probe(name, lines):
    tests.append(f'pub fn test_{name}() -> bool:\n\tfacets no_gc, fuel\n\t'+'\n\t'.join(lines+['return true'])+'\n')

def flow(name, initial, events, destroy=False):
    width,ty,call,arg=(2,'u32','sq_destroy','value') if destroy else (16,'u64','sq_open','answer')
    lines=[f'var buf: FixedArray[{ty}, {width}]=fixed_new()']
    for k,v in initial.items():
        lines.append(f'buf[{k}]={v}')
    for event in events:
        if isinstance(event,str):
            lines.append('if '+event+': return false')
            continue
        op,reply,want,*error=event
        lines.append(f'if {call}(edit s: buf.as_mut_slice(), op: {op}, failure: {error[0] if error else 0}, {arg}: {reply})!={want}: return false')
    probe(name,lines)

M=2**64-1
begin=[(0,0,10),(10,0,11)]
stages=[(20,0,20)]*3
remove=[(25,0,25)]*3
attach=[(33,1,34),(34,0,35),(35,0,36),(36,0,37),(37,4096,38),(38,1002,39)]
flow('first_open',{0:2,3:1},begin+[(11,0,12),(12,0,13),(13,3,16),(16,0,17),(17,0,18),(18,0,19),
    (19,0,19),(19,0,19),(19,0,20)]+stages+[(20,0,25),'buf.at(9)!=1']+remove+[(25,0,26),
    (26,0,27),(27,1,27),(27,0,28),(28,0,29),'buf.at(9)!=0',(29,0,33)]+attach+
    [(39,1,42),'buf.at(2)!=1','buf.at(15)!=1002','buf.at(14)<=buf.at(13)',(42,0,44),(44,0,0)])
flow('shared',{},begin+[(11,1,17),(17,0,18),(18,1,20)]+stages+[(20,0,25)]+remove+
    [(25,0,30),(30,0,31),(31,0,32),(32,0,33)]+attach+[(39,41,42),'buf.at(2)!=42',(42,0,43),(43,0,44)])
flow('exclusive',{0:1,3:1},[(18,1,20)]+stages+[(20,0,21),(21,0,22),(22,7,23),(23,3,33)]+attach+
    [(39,7,40),'buf.at(2)!=8','buf.at(14)!=0']+[(40,0,40)]*3+[(40,0,41),(41,0,42),(42,0,43),(43,0,44)])
flow('rejections',{0:1,3:1},[(13,1,14),(14,0,1),(14,1,16),(12,1,16),(22,M,5),(23,1,1),
    (24,1,1),(33,0,6),(17,0,2,5),(39,M,5),(19,1,4),(18,0,19)]+stages+[(20,0,1)])
flow('late_empty',{0:1,3:1},[(18,0,19)]+stages+[(20,0,24),(24,2,25)])
flow('lower_epoch',{0:2,1:1,2:4},[(39,5,7),(39,4,40),(39,3,40),'buf.at(8)!=1'])
flow('release',{},[(17,0,32,5),(17,0,18),(18,0,31,7),(31,0,2),(17,0,18),(19,1,31),(31,0,4),
    (17,0,18),(30,0,31),(31,0,2,7)])
flow('published',{6:1},[(33,0,2,6)]+[(op,0,3,6) for op in range(34,45)])
flow('abort_open',{0:1},[(op,0,2,7) for op in range(10,45)])
flow('destroy',{},begin+[(11,1,12),(12,0,13)]+[(13,0,13)]*3+[(13,0,14),(14,2,15),(15,0,16)]+
    [(16,0,16)]*3+[(16,0,17)]+[(17,0,17)]*3+[(17,0,18),(18,0,19),(19,0,0)],True)
flow('damaged',{},[(11,0,0),(12,0,2,5),(14,1,15),(14,1<<32,16),(14,0,16,13),(15,0,16,13),
    (19,0,2,7),(14,3,19),(19,0,3,7)],True)
for op in range(13,19):
    flow('destroy_failure_'+str(op),{},[(op,0,19,7),(19,0,2)],True)

def check(name, exprs):
    probe(name,['if '+e+': return false' for e in exprs])
def transaction(op,want,advance=False,strict=True,prev=True,sticky=False,layout=True,recorded=4,err=0):
    return f'sq_transition(op: {op}, advance: {advance}, layout: {layout}, strict: {strict}, previous: {prev}, sticky: {sticky}, requested: 4, recorded: {recorded}, failure: {err})!={want}'.lower()
check('tx',[transaction(op,want) for op,want in [(0,4),(4,5),(5,6),(6,7),(7,8),(8,0)]]+
    [transaction(0,10,sticky=True),transaction(0,1,prev=False),transaction(0,2,strict=False),
    transaction(1,4),transaction(2,3,strict=False),transaction(3,5),transaction(6,8,strict=False),
    transaction(5,12,recorded=3),transaction(5,12,recorded=5),transaction(5,8,True),
    transaction(5,7,True,layout=False,recorded=3),transaction(5,6,True,recorded=3),
    transaction(5,12,True,recorded=5),transaction(0,3,True,layout=False),
    transaction(9,13,err=7),transaction(8,11,err=6),transaction(8,11,True,err=7)]+
    [transaction(op,9,err=6) for op in [5,6,7]]+
    ['sq_budget(wal: 3, edit: 4, advance: true, layout: false)!=4','sq_budget(wal: 3, edit: 4, advance: true, layout: true)!=3'])
check('create',[f'sq_create(op: {i}, layout: true, failed: false)!={(i+1)%13}' for i in range(13)]+
    ['sq_create(op: 7, layout: false, failed: false)!=9','sq_create(op: 8, layout: true, failed: true)!=99'])
check('visit',[f'sq_visit(op: {a}, reply: {b})!={c}' for a,b,c in [(0,0,1),(1,0,0),(1,1,2),(1,2,3),(1,3,6),(1,4,7),(2,0,0),(2,1,1),(3,0,5),(3,1,4),(3,2,7),(4,1,1),(4,0,0)]])
check('snapshots',[f'sq_snapshot(op: {op}, nested: {n}, failed: false, index: {i}, length: 1)!={want}'.lower()
    for op,n,i,want in [(0,False,0,1),(1,False,1,2),(2,False,1,3),(2,True,1,4),(3,False,1,4),(4,True,0,5),(5,True,1,0),(5,False,1,7),(7,False,1,0)]]+
    ['sq_snapshot(op: 5, nested: true, failed: true, index: 0, length: 1)!=6'])
check('files',[f'sq_file(kind: {k}, missing: {a}, failed: {b}, regular: {c})!={r}'.lower()
    for k,a,b,c,r in [(0,True,True,False,0),(0,False,False,False,3),(0,False,False,True,100),
        (1,True,True,False,0),(1,False,True,False,2),(2,True,True,False,2),(3,True,True,False,0),(3,False,False,True,1)]]
    +[f'sq_io({k})!={r}' for k,r in enumerate([7,6,6,5,8])]
    +['not sq_lease(held: false, acquired: true, released: false)','sq_lease(held: true, acquired: false, released: true)',
    'not sq_journal(wal: true, mode: b"wal")','sq_journal(wal: true, mode: b"delete")','not sq_journal(wal: false, mode: b"delete")'])
check('connection',[f'sq_connect(op: {op}, admission: {a}, failed: false)!={r}'.lower() for op,a,r in [(0,True,1),(0,False,2),(1,True,4),(2,False,3),(3,False,5),(4,True,0),(5,False,0)]]+
    ['sq_connect(op: 1, admission: true, failed: true)!=6']+
    [f'sq_close(op: {op}, first: {a}, second: {b})!={r}' for op,a,b,r in [(0,0,0,3),(3,1,0,4),(4,1,1,1),(4,0,1,2),(4,0,0,0)]])
probe('credit',['var credit: FixedArray[u64, 2]=fixed_new()']+[
    f'if sq_charge(edit state: credit.as_mut_slice(), wal: {wal}, limit: 3, reserve: 5, entry: {entry}, end: {end}, bytes: {size})!={want}: return false'.lower().replace('sq_credit','sq_credit')
    for wal,entry,end,size,want in [(3,False,False,0,0),(6,False,False,0,2),(5,False,False,0,1),(4,True,False,65537,2),(4,True,False,65536,1),(4,False,True,0,0),(4,True,False,1,2)]])
probe('query_edges',['if not sq_query_edges(): return false'])
probe('native_edges',['if not sq_native_edges(): return false'])
probe('marker_boundaries',['if not sq_marker_boundaries(): return false'])
check('unbounded',['sq_bounds(tag: 0, upper: false)!=0','sq_bounds(tag: 0, upper: true)!=3'])
# The blob serial type grows by two. At each varint change exercise the
# last size below the threshold and the first size at or above it.
check('serial_edges', [f'sq_serial({n})!={size}' for width in range(1,5)
    for n,size in [((1<<(7*width-1))-7,width),((1<<(7*width-1))-6,width+1)]]
    + ['sq_serial(0)!=1','sq_serial(4294967295)!=5'])
check('delete_steps',[f'sq_delete(op: {op}, failed: {failed})!={next_op}' for op in range(3)
    for failed,next_op in [('false',(op+1)%3),('true',3)]])
check('scan_sql',['sq_scan_sql(false)!=16','sq_scan_sql(true)!=17'])
probe('nested_fallback',['if not sq_nested_fallback(): return false'])
# Change just one header condition at a time after the application ID matches.
def header_bytes(magic, n):
    raw=bytearray(n)
    raw[:len(magic)]=magic
    raw[68:72]=b'EXST'
    return 'b"'+''.join(f'\\x{x:02x}' for x in raw)+'"'
probe('header_loans', ['var one: FixedArray[u32, 1]=fixed_new()','var two: FixedArray[u32, 2]=fixed_new()']+[
    f'if sq_header(b: {header_bytes(magic,n)}, edit version: {dest}.as_mut_slice())!={want}: return false'
    for magic,n,dest,want in [(b'SQLite format 3',100,'one',0),(b'SQLite format 3',99,'one',13),
        (b'SQLite format 3',101,'one',13),(b'SQLite format 2',100,'one',13),(b'SQLite format 3',100,'two',13)]])
check('creation_end',['sq_create(op: 11, layout: true, failed: false)!=12',
    'sq_create(op: 12, layout: true, failed: false)!=0',
    'sq_create(op: 13, layout: true, failed: false)!=99',
    'sq_create(op: 12, layout: true, failed: true)!=99'])

# Check the actual typed records, in addition to the single transition table.
for name in ['handle', 'transaction', 'gather', 'credit_rows', 'labels']:
    probe(name + '_state', [f'if not sq_{name}_test(): return false'])
probe('raw_names',['if not sq_raw_names(): return false'])
check('fixed_names',[f'not sq_fixed_name(group: 2, slot: {i}, expected: b"{name}")'
    for i,name in enumerate(['store.sqlite-lock','selector','0','1','selector.stage','.stage',''])]
    + ['not sq_fixed_name(group: 3, slot: 0, expected: b"")'])
