from stage import *
import re, json, csv
def wasm_driver(tests):
    names=re.findall(r'^pub fn (test_cli_\w+)\(\)',tests,re.M)
    body='\n@export_abi\npub fn cli_fe_wasm() -> u32:\n'
    body+=''.join(f'\tif not {name}(): return {j+1}\n' for j,name in enumerate(names))
    return len(names),body+'\treturn 0\n'
def wasm(source,tests,run):
    count,driver=wasm_driver(tests)
    (work/'wasm_tests.lsrk').write_text(source+'\n'+tests+driver)
    shutil.copy(here/'wasm.js',work)
    run(1,[os.environ['LASER'],'build','wasm_tests.lsrk','--target=wasm32','--lean','--release','--wasm-export','laser_cli_fe_wasm','-o','tests.wasm'])
    run(2,['node','wasm.js'])
    return count
def mutations(source,tests,run):
    import fast
    faults=[
        ('missing_restore','files..<limit:', 'files..<rows.len:'),
        ('first_missing','\t\t\tbreak\n\treturn cli_fe_done(w)\n\n@export_abi\npub fn cli_edit_plan','\treturn cli_fe_done(w)\n\n@export_abi\npub fn cli_edit_plan'),
        ('component','indent<=top','indent<top'),
        ('colon',' or cli_fe_same(a: code, b: b"params:")',''),
        ('plan','for phase in 1..<4:', 'for phase in 2..<4:'),
        ('m2','indent<=members','indent<members'),
        ('m4','(side==0 or side>3)','(side==0)'),
        ('m11','row_pad<=pad','row_pad<pad'),
        ('m12','if j<s.len and s[j]==58: j+=1','if false: j+=1'),
        ('m13','(not state and s[close]==9)','(s[close]==9)'),
        ('clamp','if column>s.len: column=s.len','if false: column=s.len'),
        ('quote','x==9: escaped=116','x==9: escaped=110'),
        ('tag','b"set-param"): return 9','b"set-param"): return 10'),
        ('packet','s[p]!=3: return CLI_FE_NONE','s[p]!=2: return CLI_FE_NONE'),
        ('inverse','meta[1]=bn-head-tail','meta[1]=bn-head'),
        ('restore','if newline==1:', 'if newline==0:'),
        ('comment','r.cut=i','r.cut=i+1'),
        ('overlap','x==0 or y==0 or x==y','x==0 or y==0 or x!=y'),
        ('range','s[close]!=41','s[close]!=42'),
        ('param','if section==2 and indent==members','if section==3 and indent==members'),
        ('word','not cli_param_word(s.tail(name+5)','false and not cli_param_word(s.tail(name+5)'),
        ('split','b"unset-state"): tag=2','b"unset-state"): tag=1'),
        ('state','if not setting: return -8','if setting: return -8'),
        ('order','if result.status==6: return -4', 'if result.status!=6: return -4'),
        ('compare','x: left): return -1','x: right): return -1'),
        ('row','if have.len==0: return 4','if have.len==0: return 5'),
        ('diff','s: fresh, sign: 43','s: fresh, sign: 45'),
        ('file_map','ids[mid]=p','ids[mid]=ids.at(mid)'),
        ('pair','p: i, key: b"before", edit w:', 'p: i, key: b"after", edit w:'),
        ('selection','if matches.len==1:', 'if matches.len==0:'),
        ('comments','if header==0: return 0','if header==0: return 1'),
    ]
    # Use the same production set as the sampled sweep, captured before
    # the background process can refresh the ledger.
    changed=os.environ.get('FE_MUTATION_FILES')
    if changed is not None:
        selected=[Path(n).read_text() for n in changed.split()]
        faults=[f for f in faults if any(f[1] in body for body in selected)]
    for label,a,b in faults:
        assert source.count(a)==1,(label,source.count(a))
        path=work/('fault_'+label+'.lsrk')
        section={'first_missing':'plan','missing_restore':'plan','component':'param','colon':'param','plan':'plan','m2':'param','m11':'state','m12':'state','m13':'state','quote':'quote','tag':'ops','packet':'ops','range':'small','param':'param','word':'param',
                 'split':'split','state':'state','order':'row','compare':'history','row':'row',
                 'comments':'comments','selection':'selection','file_map':'request','pair':'request'}.get(label,'small')
        cases=[item for item in tests.split('pub fn test_cli_fe_') if item.startswith(section+'_')]
        assert cases,section
        vectors=''.join('pub fn test_cli_fe_'+item for item in cases)
        extra=vectors+wasm_driver(vectors)[1]
        for baseline in (True,False):
            path.write_text(fast.focused(source if baseline else source.replace(a,b),extra,work))
            run(1,[os.environ['LASER'],'build',path.name,'--target=wasm32','--lean','--wasm-export','laser_cli_fe_wasm','-o','tests.wasm'])
            run(2,['node','wasm.js'],not baseline)
    return len(faults)
