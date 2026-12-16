"""Harvest tests whose subjects are the lowerer and link predicates."""
from pathlib import Path
import json
import os
import subprocess
import harness as h
import cases

NAMES=['invalid_edge_sets_fail_at_the_declaration','plan_uses_refresh_predicate_is_p9_opt_in',
       'admission_refuses_non_scroll_refresh_and_non_native_emit_targets']


def capture(config):
    tests=h.package/'tests'
    edge=(h.rust/tests/'scroll_edge.rs').read_text()
    refresh=(h.rust/tests/'pull_to_refresh.rs').read_text()
    src=Path('oracle/direct.rs').read_text()
    src+=refresh[refresh.index('fn compile_source('):refresh.index('fn boot(')]
    for name in NAMES:
        stock=edge if name==NAMES[0] else refresh
        start=stock.index('#[test]\nfn '+name+'(')
        case=stock[start:stock.index('\n}',start)+2]
        case=case.replace('exact_core_link::plan_uses_refresh(', 'uses(')
        case=case.replace('assert_eq!(err.id,', 'save(json!(["edge",declaration,err.id])); assert_eq!(err.id,')
        if name==NAMES[-1]:
            case=case[:-1]+'''
    save(json!(["emit",exact_core_link::emit(&valid_scroll).is_ok(),
        exact_core_link::emit_terminal(&valid_scroll).is_ok(),
        exact_core_link::emit_native(&valid_scroll,false,false,false,false).is_ok(),
        exact_core_link::emit_native(&valid_scroll,false,false,true,false).is_ok()]));
}'''
        src+='\n'+case+'\n'
    (h.tree/tests/'ce_direct.rs').write_text(src)
    raw=h.work/(config+'-direct.jsonl')
    raw.unlink(missing_ok=True)
    env=dict(h.env,RUSTFLAGS=' '.join('--cfg '+f for f in cases.configs[config]),CE_DIRECT=str(raw))
    log=h.work/(config+'-direct.log')
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development',
         '--test','ce_direct','--','--test-threads=1']
    with log.open('w') as stream:
        result=subprocess.run(cmd,cwd=h.tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    assert result.returncode==0,log.read_text()[-1600:]
    return raw,h.verify(' '.join(cmd),log.read_text(),NAMES)


def source():
    import plan_cases
    files=['../vendor/base/006/text.lsrk','vendor/schema/types.lsrk','vendor/schema/rom.lsrk',
           'vendor/schema/common.lsrk','vendor/schema/build/rows.lsrk','vendor/schema/scroll_edge.lsrk',
           'vendor/link/common.lsrk','vendor/link/words.lsrk','vendor/link/tables.lsrk','vendor/link/nodes.lsrk']
    code,used=plan_cases.select(Path('.'),files)
    assert set(used)==set(files),set(files)-set(used)
    return code.replace('pub fn ','fn ')


def verify(path):
    import replay
    data=list(map(json.loads,path.read_text().splitlines()))
    rows=[row for row in data if row[0]!='emit']
    assert len(rows)==14
    code=Path('oracle/plan.lsrk').read_text()
    def raw(b):
        return 'b"'+''.join('\\x%02x'%i for i in b)+'"'
    for i,row in enumerate(rows):
        if row[0]=='edge':
            _,decl,diagnostic=row
            name,value=decl.split('=',1)
            assert diagnostic=='lower-attr-value' and name in ('-exact-scroll-edge-effect-style','-exact-scroll-edge-effect-hidden')
            call=f'ce_edge_case(style:{str(name.endswith("style")).lower()},value:{raw(json.loads(value).encode())})'
        else:
            _,nodes,bindings,events,pool,sites,used,errors=row
            emit=16
            line=data.index(row)
            if line+1<len(data) and data[line+1][0]=='emit':
                emit=sum(int(b)<<i for i,b in enumerate(data[line+1][1:]))
            call=(f'ce_refresh_case(node_data:{replay.encode(nodes)},binding_data:{replay.encode(bindings)},'
                  f'pool:{raw(pool)},events:{raw(events)},expected:{replay.encode(sites)},'
                  f'used:{str(used).lower()},missing:{errors},emission:{emit})')
        code+=f'\n@export_abi\nfn test_ce_direct_{i}() -> bool:\n\treturn {call}\n'
    stock=source()
    mutant=stock.replace('events[h+j]!=36','events[h+j]==36')
    result=replay.verify(h.work,'direct',stock,code,len(rows),mutant,'invert refresh event test')
    assert stock.count('if (automatic&48)!=0 and ((soft|hard)&10)!=0: return SC_NONE')==1
    test=h.work/'direct.lsrk'
    try:
        mutant=stock.replace('if (automatic&48)!=0','if (automatic&48)==0')
        test.write_text(mutant+code)
        cmd=[os.environ['LASER'],'test',test.name,'--json','--native-timeout-ms','3600000']
        neg=subprocess.run(cmd,cwd=h.work,capture_output=True,text=True)
        checks=json.loads(neg.stdout)
        assert neg.returncode==1 and not checks['ok'] and checks['failed']>0
        assert [(e['path'],e['status']) for e in checks['entries']]==[(test.name,'complete')]
        result['edge_failures']=checks['failed']
        result['commands'].append('allow logical automatic beside physical edges')
    finally:
        test.write_text(stock+code)
    return result
