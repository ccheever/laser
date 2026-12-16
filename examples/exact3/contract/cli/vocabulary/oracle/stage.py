from pathlib import Path
import re,shutil

def join(root,work,modules):
    for p in (root/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(p,work/p.name)
    src='\n'.join((root/(p+'.lsrk')).read_text() for p in modules)
    vendor=['shared','lex/text','lex/lib','lex/grammar_table','members/tool','members/idioms']
    deps=''
    for name in vendor:
        rel=name+'.lsrk'
        path=root/'vendor/syntax'/rel
        assert path.read_bytes()==(root/'../../syntax'/rel).read_bytes()
        deps+=path.read_text()+'\n'
    # Syntax uses two spaces, the CLI join uses tabs. Preserve literal bytes.
    deps=re.sub('^( +)',lambda m:'\t'*(len(m[1])//2),deps,flags=re.M)
    imports='import base_validate, base_case, base_compare, base_scalar\nfrom "radix.lsrk" import base_nibble\nfrom "number.lsrk" import base_digits'
    return src.replace('import base_validate',imports)+'\n'+deps

modules='bytes frames writer guides recipes concepts roster functions carddata card'.split()

def functions(root,work,rust,run,lit,capture):
    import os,subprocess
    from link import link
    from replay import replay
    os.environ['CARGO_PROFILE_RELEASE_LTO']='false'
    os.environ['EXACT_ROOT']=str(rust)
    msgs=run(2,'cargo','build','--offline','--locked','--release','--manifest-path',rust/'Cargo.toml','-p','contract','--bin','contract','--message-format=json')
    (work/'build.jsonl').write_text(msgs)
    args=link(msgs.splitlines(),['contract','exact_plan'])
    (work/'link.args').write_text('\n'.join(args)+'\n')
    shutil.copy(root/'oracle/functions.rs',work)
    run(2,'rustc','--edition=2021','-Cpanic=abort','-O','functions.rs','@link.args')
    vec=run(2,'./functions',work.parent/'release/contract')
    path=root/'oracle/functions.tsv'
    if capture: path.write_text(vec)
    assert vec==path.read_text()
    src=join(root,work,modules)
    (work/'catalogue.lsrk').write_text(src)
    run(1,os.environ['LASER'],'build','catalogue.lsrk','--release','--lean','--static-lib','libcatalogue.a','--emit-abi','catabi')
    (work/'funcs.lsrk').write_text(src+'\n'+replay(vec,lit))
    run(2,os.environ['LASER'],'test','funcs.lsrk','--pilot-fuel','200000000')
    small='\n'.join(s for s in vec.splitlines() if s.split('\t')[1] in ('slice','sortBy','length','path') or s.startswith('card\t'))
    for a,b in [('count-i<=optional','count-i<optional'),('if span[i]==46','if span[i]==47'),('b"ops: "','b"Ops: "')]:
        assert src.count(a)==1
        (work/'fm.lsrk').write_text(src.replace(a,b)+'\n'+replay(small,lit))
        run(2,os.environ['LASER'],'test','fm.lsrk','--pilot-fuel','200000000',mutant=True)

def full(root,work,modules):
    src=join(root,work,modules)
    assert (root/'vendor/syntax/tree/state.lsrk').read_bytes()==(root/'../../syntax/tree/state.lsrk').read_bytes()
    src+='\n'+re.sub('^( +)',lambda m:'\t'*(len(m[1])//2),(root/'vendor/syntax/tree/state.lsrk').read_text(),flags=re.M)
    lower=['foundation/bytes','foundation/style_table','foundation/style_names','tags/tables','tags/lookup','tags/spelling']
    for name in lower:
        path=root/'vendor/lower'/(name+'.lsrk')
        assert path.read_bytes()==(root/'../../lower'/(name+'.lsrk')).read_bytes()
        data=re.sub('^from .*\n','',path.read_text(),flags=re.M)
        src+='\n'+re.sub('^( +)',lambda m:'\t'*(len(m[1])//2),data,flags=re.M)
    src=re.sub('^from "text.lsrk".*\n','',src,flags=re.M)+'\n'+(root/'vendor/base/text.lsrk').read_text()
    return 'from "cursor.lsrk" import base_append\n'+src.replace('import base_nibble','import base_nibble, base_padded')
