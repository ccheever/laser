import os,re,shutil,subprocess,collections,json
from pathlib import Path

def put(path,body):
    if path.is_symlink(): path.unlink()
    if not path.exists() or path.read_text()!=body: path.write_text(body)

def overlay(root,work,tree):
    adapter=root/'oracle/adapter'
    tool=work/'linked/apple/tool'
    build=tool/'src/build'
    build.mkdir(exist_ok=True,parents=True)
    reference=tree/'apple/tool/src/build'
    for directory in (tool.parents[1],tool.parent,tool,tool/'src',build):
        origin=tree/directory.relative_to(tool.parents[1])
        for entry in origin.iterdir():
            dest=directory/entry.name
            if entry.name in ('.git','target') or dest.exists() or dest.is_symlink(): continue
            dest.symlink_to(entry)
    put(tool/'src/lib.rs',(reference.parent/'lib.rs').read_text())
    if work.name=='providers': providers(root,tool,reference)
    put(tool/'src/build.rs',(reference.parent/'build.rs').read_text()+'\npub(crate) mod origin_k;\n')
    put(build/'origin_k.rs',(adapter/'bridge.rs').read_text())
    src=(reference/'origin.rs').read_text()
    put(build/'origin.rs',src[:src.index('pub(super) fn compile_for_build_in')]+(adapter/'origin.rs').read_text())
    src=(reference/'origin_product.rs').read_text()
    test=src[src.index('#[cfg(test)]'):src.index('pub(super) fn link(')]
    put(build/'origin_product.rs',src[:src.index('/// Link the Notebook')]+(adapter/'product.rs').read_text()+'\n'+test)
    src=(reference/'account_origin.rs').read_text()
    pre=src[:src.index('/// The sign-in record an account product carries')]
    # Materialize static references required by the upstream test API.
    # K's ROM is the only source of the text and the result order.
    labels=re.findall(r'if i==[0-9]+: return ks_append.*word: b("[^"]+")', (root/'account.lsrk').read_text())
    assert len(labels)==11
    pre+='#[cfg(test)]\nconst ORIGIN_LABELS:[&str;11]=['+','.join(labels)+'];\n'
    put(build/'account_origin.rs',pre+(adapter/'account.rs').read_text()+'\n'+src[src.index('#[cfg(test)]\n#[path'):])
    if work.name=='providers': selected_inputs(root,build)
    for path in ('account_origin_tests.rs','origin_tests.rs','origin_product_tests.rs'):
        assert (build/path).read_bytes()==(reference/path).read_bytes()
    abi=(work/'abi/group.rs').read_text()
    def trace(m):
        return m[0]+'\n    super::trace("'+m[1]+'");'
    abi=re.sub(r'^pub fn (at_\w+)\(.*?\) -> Result<.*?\{',trace,abi,flags=re.M)
    put(work/'traced.rs',abi)
    return re.findall(r'super::trace\("(at_\w+)"',abi)

def integrated(root,work,tree,env):
    entries=overlay(root,work,tree)
    results=[]
    for title,pkg,suite,filters in [
        ('library','exact-apple-tool',['--lib'],['origin']),
        ('accounts','exact-apple-tool',['--test','account_origin','--test','account_simulator'],[]),
        ('dependent','exact-cli',['--test','table'],['apple_collection_preflight_selects_the_standalone_product']),
    ]:
        trace=work/(title+'.trace')
        trace.unlink(missing_ok=True)
        cmd=['cargo','test','--offline','--locked','--config','profile.test.package.exact-apple-tool.codegen-units=253','-p',pkg,*suite,'--','--test-threads=1',*filters]
        if work.name=='providers':
            cmd[5]=cmd[5].replace('253','251')
        settings=dict(env,ORIGIN_WORK=str(work),ORIGIN_LINK='1',ORIGIN_TRACE=str(trace),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
        out=work/(title+'.log')
        print(' '.join(cmd),flush=True)
        with out.open('w') as f:
            code=subprocess.call(cmd,cwd=tree,env=settings,stdout=f,stderr=subprocess.STDOUT)
        log=out.read_text()
        counts=re.findall(r'test result: \w+. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
        calls=collections.Counter(trace.read_text().splitlines()) if trace.exists() else {}
        result=dict(command=' '.join(cmd),exit=code,calls=calls,passed=sum(int(x[0]) for x in counts),
                    ignored=sum(int(x[2]) for x in counts),failed=sum(int(x[1]) for x in counts))
        if code or not counts or not calls:
            result['error']=log[-3000:].replace(str(work),'$WORK').replace(str(tree),'$TREE')
        results.append(result)
        print(result,flush=True)
        if not counts and code: break
    data=dict(suites=results,unobserved=sorted({e for e in entries if e.startswith(('at_origin_', 'at_selected','at_build_target_origin_archive','at_admit_ios_collection'))}-set().union(*(r['calls'] for r in results))))
    (root/('joined.json' if work.name=='providers' else 'integration.json')).write_text(json.dumps(data,indent=2)+'\n')
    return data

def providers(root,tool,reference):
    def extract(body,head,indent=''):
        a=body.index(head)
        b=body.index('\n'+indent+'}',a)+len(indent)+2
        return body[a:b]
    # The selection lane already maintains the wire adapters. Supply
    # the same archive from this group's private build.
    sel=(reference.parent/'selection.rs').read_text()
    for name,unit,indent in [('fn for_envelope(','origin_impl','    '),('fn swift_origin_registry(','queries','')]:
        body=(root/'../selection/oracle/adapter'/(unit+'.rs')).read_text()
        call=extract(body,name,indent).replace('crate::at_bridge::','crate::build::origin_k::')
        sel=sel.replace(extract(sel,name,indent),call)
    put(tool/'src/selection.rs',sel)
    ledger=(reference.parent/'ledger.rs').read_text()
    live=extract(ledger,'pub fn live_symbols(')
    put(tool/'src/ledger.rs',ledger.replace(live,(root/'oracle/adapter/live.rs').read_text()))

def selected_inputs(root,build):
    # Reuse the selection owner's row projection and eight checked calls
    # only at origin call sites. Leave unrelated consumers on their paths.
    adapter=root/'../selection/oracle/adapter'
    header=(adapter/'views.rs').read_text()
    views=header[:header.index('\n}',header.index('pub fn project('))+2]
    code=['pub mod checks {','use crate::build::origin_k as k;',
          'use exact_plan::{EventKind,Plan};','mod at_views {',views,'}','use at_views::project;']
    for module,names in [
        ('queries',['native','alerts','separator_keys']),
        ('fields',['field_submit','field_policy','field_completion','field_handles']),
        ('canvas',['app_drawers_requested']),
    ]:
        text=(adapter/(module+'.rs')).read_text()
        for name in names:
            start=text.rfind('\n',0,text.index('fn '+name+'('))+1
            body=text[start:text.index('\n}',start)+2]
            code.append(body.replace('super::at_views::','at_views::').replace('crate::at_bridge::','k::'))
    bridge=build/'origin_k.rs'
    put(bridge,bridge.read_text()+'\n'+'\n'.join(code)+'\n}\n')
    auth=build/'account_origin.rs'
    put(auth,auth.read_text().replace('use crate::selection;','use super::origin_k::checks as selection;'))
    origin=build/'origin.rs'
    put(origin,origin.read_text().replace('crate::selection::app_drawers_requested','k::checks::app_drawers_requested'))
