"""Check the actual finite-values publication, including every mapped choice."""
import hashlib, json, os, shutil, subprocess, sys
from pathlib import Path
from integration import adapter, patch


def fixture(work, rust, lib, clean, harvest=False):
    stock=work/'stock'
    linked=work/'finite'
    for tree in (stock,linked):
        if not tree.exists():
            shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        (tree/'target').mkdir(exist_ok=True)
        test='web/tests/finite_values.rs'
        assert (tree/test).read_bytes()==(rust/test).read_bytes()
    patch(linked,rust)
    path='web/src/expr_finite.rs'
    src=(linked/path).read_text()
    start=src.index('    if scope.string_choices {',src.index('pub(super) fn finite_lower'))
    end=src.index('    let mut scope = scope.clone();',start)
    driver=src[end:src.index('    let mut cx = VisitCx',end)]
    suffix=src[src.index('/// Helper for '):]
    (linked/path).write_text(src[:start]+driver+(adapter/'finite.rs').read_text()+Path('oracle/record_fixture.rs').read_text()+'\n'+suffix)
    record={'commands':[]}
    args=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','lower_abi',
          '-L',f'native={lib}','-l','static=weblower',str(lib/'weblower.rs'),'-o',str(lib/'liblower_abi.rlib')]
    record['commands'].append(clean(' '.join(args)))
    subprocess.run(args,check=True)
    runner=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    rows=work/'finite-inputs.jsonl'
    rows.unlink(missing_ok=True)
    pages=[]
    for tree in (stock,linked):
        page=work/(tree.name+'-finite.html')
        page.unlink(missing_ok=True)
        env=dict(os.environ,EXACT_FINITE_PAGE=str(page),WEB_FINITE_ROWS=str(rows),
                 NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
        if tree==linked:
            env.update(LOWER_LIB=str(lib),RUSTC_WRAPPER=str((adapter/'wrapper.py').resolve()))
        cmd=runner+['cargo','test','--offline','--locked','-p','exact-static-web','--test','finite_values','--','--ignored']
        record['commands'].append(clean(' '.join(cmd)))
        result=subprocess.run(cmd,cwd=tree,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout,flush=True)
        result.check_returncode()
        assert '1 passed; 0 failed; 0 ignored' in result.stdout
        record[tree.name]={'passed':1,'page_bytes':page.stat().st_size}
        pages.append(page.read_bytes())
    assert pages[0]==pages[1]
    record['page_sha256']=hashlib.sha256(pages[0]).hexdigest()
    inputs=[json.loads(line) for line in rows.read_text().splitlines()]
    # Static style fragments can be folded away before publication.
    # Their oracle is the mapped Rust literal. Every conditional must
    # also occur verbatim in the unmodified Rust publication.
    for words,root,_,text,js in inputs:
        if root:
            assert js.encode() in pages[0]
        else:
            assert words==[0,0,0,0,0,len(text.encode())] and js==text
    record['rows']=len(inputs)
    record['choices']=sum(root!=0 for _,root,*_ in inputs)
    assert record['choices']==3 and len(inputs)==9
    vectors=Path('oracle/finite.jsonl')
    data=''.join(line+'\n' for line in sorted(set(rows.read_text().splitlines())))
    if harvest:
        vectors.write_text(data)
    assert vectors.read_text()==data
    record['unique']=len(data.splitlines())
    Path('oracle/fixture.json').write_text(json.dumps(record,indent=2)+'\n')
    return record
