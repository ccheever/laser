import toolchain
from group import *
from source import *

from inputs import imports

def flag(x): return str(bool(x)).lower()
def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    src.extend(path.read_text() for path in sorted(folder.glob('*_checks.lsrk')))
    for i,(tag,*args) in enumerate(data):
        calls=[]
        if tag=='recover':
            corpus,count,doc,digest,tape,expected=args
            calls.append(f'lc_ledger_test_recovery(corpus: {corpus}, count: {count}, doc: {raw(doc)}, digest: {raw(digest)}, tape: {words(tape)}, expected: {expected})')
        elif tag=='html':
            html,err,n,p,text=args
            calls.append(f'lc_representatives_test_html(s: {raw(html)}, err: {raw(err)}, n: {words(n)}, p: {words(p)}, text: {raw(bytes(text))})')
        elif tag=='binding':
            calls.append(f'lc_reduce_test_binding(expected: {raw(args[0])})')
        elif tag=='cluster':
            ledger,file,binding,expected=args
            calls.append(f'lc_reduce_test_cluster(ledger: {raw(ledger)}, file: {raw(file)}, binding: {raw(binding)}, expected: {raw(expected)})')
        elif tag=='summary':
            corpus,set_id,rows,keys,output,error=args
            calls.append(f'lc_ledger_test_summary(corpus: {corpus}, set_id: {set_id}, rows: {words(rows)}, data: {raw(keys)}, output: {raw(output)}, error: {raw(error)})')
        elif tag=='score':
            kind,node,count,orig,key,got,reason,index,row,err=args
            calls.append(f'lc_ledger_test_score(tag: {kind}, node: {node}, count: {count}, orig: {words(orig)}, key: {raw(key)}, got: {words(got)}, reason: {raw(reason)}, index: {index}, row: {raw(row)}, err: {raw(err)})')
        elif tag=='label':
            calls.append(f'lc_ledger_test_label(i: {args[0]}, s: {raw(args[1])})')
        elif tag=='strata':
            nodes,p,x,answer=args
            bits=sum(1<<j for j,v in enumerate(answer) if v)
            calls.append(f'lc_ledger_test_strata(nodes: {words(nodes)}, props: {words(p)}, extra: {words(x)}, bits: {bits})')
        elif tag=='shape':
            from shape_vectors import shape_calls
            calls.extend(shape_calls(args))
        elif tag=='matched':
            set_id,s,status,ids=args
            calls.append(f'lcl_test_matched(set_id: {set_id}, s: {raw(s)}, status: {status}, ids: {words(ids)})')
        elif tag=='cli':
            argv,unwind,action,value,answer=args
            calls.append(f'lcl_test_cli(argc: {len(argv)}, verb: {raw(argv[0])}, arg: {raw((argv+[""])[1])}, unwind: {flag(unwind)}, action: {action}, value: {hex(value)}, expected: {raw(answer)})')
        elif tag in ('runs','floor'):
            if tag=='runs': a,answer=args; b=[]; set_id=0; refresh=False
            else: a,b,set_id,refresh,answer=args
            calls.append(f'lcl_test_seeds(a: {words(a)}, b: {words(b)}, runs: {flag(tag=="runs")}, refresh: {flag(refresh)}, set_id: {set_id}, expected: {raw(answer)})')
        else:
            kind=['diff','fields','verify'].index(tag)
            a,*rest,answer=args
            b,key=(rest+['',''])[:2]
            calls.append(f'lcl_test_text(kind: {kind}, a: {raw(a)}, b: {raw(b or "")}, key: {raw(key)}, found: {flag(b is not None)}, expected: {raw(answer)})')
        for j,call in enumerate(calls):
            src.append(f'pub fn test_lc_ledger_{i}_{j}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def extra():
    adapter=read('adapter').replace('let mut t = Tree::default();','if std::env::args().len()>1{return String::new()}let mut t = Tree::default();',1)
    assert 'args().len()' in adapter
    exe=compile_oracle('ledger_native',dry()+'use adapter as lc_ledger; mod adapter {'+adapter+pack.replace('fn pack(', 'pub(super) fn pack(')+bridge()+read('report')+'}\n'+read('native')+read('grammar')+read('vectors')[read('vectors').index('fn audit_shapes('):],native_modules,['ledger'])
    stats=json.loads(run(exe))
    assert b'shape bypass' in run(exe,'skip',failure=True)
    stats['bypass_refused']=True
    return stats

faults={
    'decl_refusal':('if not lcs_decl(p:, x:, i: 6*i, calc: false, edit dst:, edit pos:): return false', 'if not lcs_decl(p:, x:, i: 6*i, calc: false, edit dst:, edit pos:): return true'),
    'matched_list':('seeds[n]=first+as_u64(i)','seeds[n]=first'),
    'percent_width':('i: 6*i, calc: false, edit dst:', 'i: 6*i, calc: true, edit dst:'),
    'zero_delta':('if delta>=0:', 'if delta>0:'),
    'natural_image':('if e==3:\n\t\tlet _=lcl_add(s: b"@natural="','if e>=3:\n\t\tlet _=lcl_add(s: b"@natural="'),
    'jump_depth':('or depth>opened:', 'or depth>opened+1:'),
    'unsigned_node':('bits: node, is_signed: false','bits: node, is_signed: true'),
    'bad_floor':('b": invalid floor seed "','b": invalid seed "'),
    'quote':('if x==34 or x==92:', 'if x==34 and x==92:'),
    'temp':('b"tmp-"','b"tmp_"'),
    'read_error':('b"read "','b"open "'),
    'refused_debug':('b"the engine now reads Refused("','b"the engine now reads Trapped("'),
    'comments':('file[at]!=35','file[at]==35'),
    'bad_seed':('b"bad seed"', 'b"bad row"'),
    'frames_text':('if dst[i]==9: dst[i]=32\n\treturn n','if dst[i]==9: dst[i]=9\n\treturn n'),
    'context':('if display==14: context=parent','if display==13: context=parent'),
    'notice':('b"read clusters: "', 'b"read cluster: "'),
    'observe':('row[2]=bits', 'row[2]=0'),
    'mask':('projected[p+13]=as_i32(row.piece_first)','projected[p+13]=frames[p+13]'),
    'session':('count!=r.count','count==r.count'),
    'plan':('info[i*2+1]=child.child_count','info[i*2+1]=0'),
    'attribution':('row[0]!=35 and base_compare', 'row[0]==35 and base_compare'),
    'compact':('if dst[i]==9: dst[i]=32', 'if dst[i]==9: dst[i]=9'),
    'stop':('if op==11: return 1','if op==11: return 0'),
    'details':('b"expected refusal "', 'b"expected "'),
    'finish':('if rows[8*i]==0:', 'if rows[8*i]!=0:'),
    'replies':('if state[1]!=0:', 'if state[1]==0:'),
    'declarations':('if cmp<0:', 'if cmp>0:'),
    'winner':('return counts[a]>counts[b]','return counts[a]<counts[b]'),
    'batch':('state[3]+=state[2]-at','state[3]+=state[2]'),
    'witness':('if lc_reduce_kept(want:, got:):','if not lc_reduce_kept(want:, got:):'),
    'recover':('as_u32(frames[row.first])==count','as_u32(frames[row.first])!=count'),
    'promotion':('if op==2: span[1]=first+1','if op==1: span[1]=first+1'),
    'score':('score[0]=ids.len','score[0]=ids.len+1'),
    'rank':('return a[i]>b[i]', 'return a[i]<b[i]'),
    'refresh':('if r.expected!=0:', 'if r.expected==0:'),
    'verify':('op==4 and not failed', 'op==4 and failed'),
    'dimension':('d[0]>65535','d[0]>65536'),
    'entity':('prefix: b"&gt;"','prefix: b"&zz;"'),
    'nesting':('b"expected closing span"', 'b"expected closing div"'),
    'spelling':('b"unknown declaration "','b"bad declaration "'),
    'generation':('let key=b"generation "', 'let key=b"generation!"'),
    'membership':('if found!=1:', 'if found==1:'),
    'bound':('b"# layout corpus clusters; "', 'b"# corpus clusters; "'),
    'admission':('b": accepted "','b": allowed "'),
    'variety':('projection: j, edit counts:', 'projection: 0, edit counts:'),
    'scenario':('index: 26+scenario','index: 25+scenario'),
    'recapture':('b"Recaptured "','b"Replayed "'),
    'dispatch':('if req.op!=13:', 'if req.op==13:'),
    'digest':('base_compare(a: digest, b: actual.as_slice())!=0','base_compare(a: digest, b: actual.as_slice())==0'),
    'refused':('return as_i32(reading.tag+1)','return as_i32(reading.tag)'),
    'row':('b"unpublished\\t"','b"unpublished "'),
    'visible':('if visible.len==1','if visible.len==2'),
    'stratum':('b"right-to-left"','b"left-to-right"'),
    'splice':('children[2*i]!=target','children[2*i]==target'),
    'grid':('props[i]==43 and not item','props[i]==43 and not grid'),
    'delta':('return as_i64(actual)-as_i64(expected)','return as_i64(expected)-as_i64(actual)'),
    'key':('b"@natural="','b"@natural:"'),
    'marker':('b"+text"','b"+letter"'),
    'newline':('b"  final newline changed"','b"newline changed"'),
    'runs':('seeds[i-1]+%1','seeds[i-1]+%2'),
    'overlap':('last<first or first<next','last<first or first+1<next'),
    'floor':('if not refresh and not lcl_missing','if refresh and not lcl_missing'),
    'fields':('offsets[14]=start','offsets[14]=0'),
    'verdict':('b"the cluster key is now "','b"cluster key changed "'),
    'command':('b"refresh-ledger"','b"refresh"'),
    'seed':('action==5 or action==6','action==5 or action==7'),
}
def challenge():
    from mutants import challenge
    data=lzma.decompress((folder/'cases.jsonl.xz').read_bytes())
    return challenge(imports+production('ledger'),suite(list(map(json.loads,data.splitlines()))),faults)

if sys.argv[1:]==['definitions']:
    pass
elif sys.argv[1:]==['native']:
    print(extra())
elif sys.argv[1:]==['mutants']:
    challenge()
else:
    verify('ledger',modules,suite,{},extra,imports,support() if sys.argv[1:] in ([],['full']) else '')
    if sys.argv[1:] in ([],['full']):
        path=folder.parent/'evidence.json'
        report=json.loads(path.read_text())
        assert report['differential']['row_scans_and_seeds']>=1_000_000
        # Compare the committed Debug transitions with this exact toolchain.
        ranges=OUT/'debug_ranges'
        run('rustc','--edition=2024','-O',folder/'debug_ranges.rs','-o',ranges)
        table=run(ranges).strip()
        assert table in (folder.parent/'ledger_batch.lsrk').read_bytes().splitlines()
        report['debug_table_sha256']=hashlib.sha256(table).hexdigest()
        report['mutations']=challenge()
        from vendor import check_base
        report['base']=check_base()
        from provenance import verify as checked_sweeps
        report['sweeps']=checked_sweeps()
        report['commands']=COMMANDS
        path.write_text(json.dumps(report,indent=2)+'\n')
