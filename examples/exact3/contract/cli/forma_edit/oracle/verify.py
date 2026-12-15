from stage import *
import re, json, csv
def wasm(source,tests,run):
    names=re.findall(r'^pub fn (test_cli_\w+)\(\)',tests,re.M)
    body='\n@export_abi\npub fn cli_fe_wasm() -> u32:\n'
    body+=''.join(f'\tif not {name}(): return {j+1}\n' for j,name in enumerate(names))
    (work/'wasm_tests.lsrk').write_text(source+'\n'+tests+body+'\treturn 0\n')
    shutil.copy(here/'wasm.js',work)
    run(1,[os.environ['LASER'],'build','wasm_tests.lsrk','--target=wasm32','--lean','--release','--wasm-export','laser_cli_fe_wasm','--wasm-ld-arg','-zstack-size=1048576','-o','tests.wasm'])
    run(2,['node','wasm.js'])
    return len(names)
def mutations(source,tests,run):
    faults=[
        ('quote','x==9: escaped=116','x==9: escaped=110'),
        ('tag','b"set-param"): return 9','b"set-param"): return 10'),
        ('packet','s[p]!=3: return CLI_FE_NONE','s[p]!=2: return CLI_FE_NONE'),
        ('inverse','meta[1]=bn-head-tail','meta[1]=bn-head'),
        ('restore','if newline==1:', 'if newline==0:'),
        ('comment','r.cut=i','r.cut=i+1'),
        ('overlap','x==0 or y==0 or x==y','x==0 or y==0 or x!=y'),
        ('range','s[close]!=41','s[close]!=42'),
        ('param','if section==2 and indent==members','if section==3 and indent==members'),
        ('word','s[0]!=95','s[0]!=96'),
        ('split','b"unset-state"): tag=2','b"unset-state"): tag=1'),
        ('state','if not setting: return -8','if setting: return -8'),
        ('order','if stale:', 'if not stale:'),
        ('compare','if p<split: left=p/9','if p>=split: left=p/9'),
        ('row','if have.len==0: return 4','if have.len==0: return 5'),
        ('diff','s: fresh, sign: 43','s: fresh, sign: 45'),
        ('file_map','ids[mid]=p','ids[mid]=ids.at(mid)'),
        ('pair','p: i, key: b"before", edit w:', 'p: i, key: b"after", edit w:'),
        ('selection','if matches.len==1:', 'if matches.len==0:'),
        ('comments','if header==0: return 0','if header==0: return 1'),
    ]
    for label,a,b in faults:
        assert source.count(a)==1,(label,source.count(a))
        path=work/('fault_'+label+'.lsrk')
        section={'quote':'quote','tag':'ops','packet':'ops','range':'small','param':'param',
                 'split':'split','state':'state','order':'row','compare':'history','row':'row',
                 'comments':'comments','selection':'selection','file_map':'request','pair':'request'}.get(label,'small')
        cases=[item for item in tests.split('pub fn test_cli_fe_') if item.startswith(section+'_')]
        assert cases,section
        path.write_text(source.replace(a,b)+'\n'+''.join('pub fn test_cli_fe_'+item for item in cases))
        run(2,[os.environ['LASER'],'test',path.name],True)
    return len(faults)
