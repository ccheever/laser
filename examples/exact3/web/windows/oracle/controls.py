"""Rebuild the reference publications and reproduce pre-web failures."""
from pathlib import Path
import os,sys,platform,tempfile,json,subprocess,hashlib,shlex,re
from grouped import sheets

def stock(work,stage):
    rust=Path(os.environ['RUST_TREE']).resolve()
    runner=['python3','-B','../oracle/offline.py'] if platform.system()=='Linux' else []
    from drag_publish import publish
    products,calls=publish(work,rust,os.environ,runner,False)
    assert not calls
    height=Path("oracle/drag_products.json")
    if 'record' in sys.argv: height.write_text(json.dumps(products,indent=2)+'\n')
    assert products==json.loads(height.read_text())
    stage["drag"]=dict(files=len(products),exit=0)
    groups=Path(tempfile.mkdtemp(dir=work,prefix='stock-groups-'))
    env=dict(os.environ,EXACT_GROUPED_OUT=str(groups),EXACT_GROUPED_SOURCE='http://127.0.0.1:8080',
             EXACT_KEYED_STACK_OUT=tempfile.mkdtemp(dir=work,prefix='stock-keyed-'),RUST_TEST_THREADS='2')
    for package,name,args in [
        ('exact-static-web','grouped_list',['--ignored']),
        ('exact-static-web','keyed-stack',['--ignored']),
        ('exact-painted','pixels',['--exact','display_lists_draw_exact2s_pixels']),
        ('exact-web-routes-check','routes',['--exact','declared_split::declared_split_byte_record'])]:
        cmd=runner+['cargo','test','--offline','--locked','--manifest-path',str(rust/'Cargo.toml'),
              '-p',package,'--test',name,'--']+args
        path=work/('stock-'+name+'.log')
        with path.open('w') as log:
            case_env=env
            if name=='routes':
                case_env=dict(env,NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
            result=subprocess.run(cmd,env=case_env,stdout=log,stderr=subprocess.STDOUT)
        data=path.read_text(errors='replace')
        summary=re.findall(r'(?m)^test result: .*',data)
        print('stock',name,summary[-1:] or data[-400:],flush=True)
        stage[name]={'command':shlex.join(cmd).replace(str(rust),'$RUST_TREE'),'exit':result.returncode,'summary':summary[-1:]}
        failed=re.findall(r'^test (.+) \.\.\. FAILED$',data,re.M)
        stage[name]['failed_tests']=sorted(failed)
        assert summary and result.returncode==(101 if failed else 0),(name,data[-600:])
        if result.returncode!=0:
            detail='---- '+data.split('\n---- ',1)[-1]
            detail=detail.replace(str(rust),'$RUST_TREE').replace(str(work),'$TMPDIR')
            detail=detail.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
            Path('oracle/failures/stock-'+name+'.txt').write_text(detail.rstrip()+'\n')
        if name=='grouped_list':
            assert result.returncode==0 and summary,data[-600:]
            products={str(f.relative_to(groups)):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(groups.rglob('*')) if f.is_file()}
            compared=sheets(groups)
            if 'record' in sys.argv:
                Path('oracle/products.json').write_text(json.dumps(products,indent=2)+'\n')
                Path('oracle/sheets.json').write_text(compared)
            assert products==json.loads(Path('oracle/products.json').read_text())
            assert compared==Path('oracle/sheets.json').read_text()
            stage[name]['files']=len(products)

    # Reproduce failures from the linked batch logs independently.
    names=['every_browser_fixture_script_parses_without_a_browser','control_publication_matches_main_bytes',
           'long_list_fixture_writes_both_declarations_and_zero_extra_script_logic',
           'static_long_list_emits_declarations_and_zero_script']
    cmd=runner+['cargo','test','--manifest-path',str(rust/'Cargo.toml'),'--offline','--locked',
                '--no-fail-fast','-p','exact-static-web','--test','authored_data','--test','list_decl','--']+names
    with (work/'stock-list-browser.log').open('w') as fp:
        result=subprocess.run(cmd,env=dict(os.environ,RUST_TEST_THREADS='2',
            NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve())),stdout=fp,stderr=subprocess.STDOUT)
    control=(work/'stock-list-browser.log').read_text(errors='replace')
    stage['list-browser']=dict(command=shlex.join(cmd).replace(str(rust),'$RUST_TREE'),exit=result.returncode,
                             summary=re.findall(r'^test result: .*',control,re.M))
    failed=re.findall(r'^test (.+) \.\.\. FAILED$',control,re.M)
    stage['list-browser']['failed_tests']=sorted(failed)
    assert len(stage['list-browser']['summary'])==2 and result.returncode==(101 if failed else 0),control[-600:]
    if result.returncode:
        control=control.replace(str(rust),'$RUST_TREE').replace(str(work),'$TMPDIR')
        control=control.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
        start=control.find('     Running tests/')
        report=control[max(0,start):]
        Path('oracle/failures/stock-list-browser.txt').write_text('\n'.join(line.rstrip() for line in report.splitlines())+'\n')

if __name__=='__main__':
    work=Path(os.environ['TMPDIR']).resolve()
    data={}
    stock(work,data)
    (work/'controls.json').write_text(json.dumps(data,indent=2)+'\n')
