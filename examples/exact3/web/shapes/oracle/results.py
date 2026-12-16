"""Use the web lead's Cargo target counts and panic-site comparison."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

sys.path.append(str(Path('../oracle').resolve()))
from integration import totals, diagnostics
from controls import errors, location_differences


def clean(text):
    for key in ('LASER','TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME'):
        text=text.replace(os.environ[key],'$'+key)
    return text.replace(sys.executable,'python3')


def environment():
    return dict(os.environ, RUST_TEST_THREADS='2',
                NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')


def runner():
    if os.environ.get('WEB_NO_NETWORK')=='1':
        return [sys.executable,'-B','../oracle/offline.py']
    return []


def message_differences(linked,stock):
    """Compare the first diagnostic line after each panic, ignoring temp names."""
    def messages(log):
        text=re.sub(r'/\.tmp[\w-]+/', '/.tmp/', clean(log))
        return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at [^\n]+:\n([^\n]+)",text))
    left,right=messages(linked),messages(stock)
    return sorted(name for name in errors(linked) if name not in left or left[name]!=right.get(name))


def restore_stock(work):
    tree=work/'stock-tree'
    rust=Path(os.environ['RUST_TREE'])
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    shutil.rmtree(tree/'web/src')
    shutil.copytree(rust/'web/src',tree/'web/src')
    shutil.copyfile(rust/'web/build.rs',tree/'web/build.rs')
    shutil.copyfile(rust/'web/Cargo.toml',tree/'web/Cargo.toml')
    (tree/'web/build-shapes.rs').unlink(missing_ok=True)
    return tree


def report(work, linked):
    """Retain raw Cargo failures even when stock matches."""
    packages=('exact-static-web','exact-web-routes-check')
    result={}
    for i,package in enumerate(packages):
        entry=linked[str(i)]
        text=(work/f'adapter{i}.log').read_text()
        assert totals(text)=={k:v for k,v in entry.items() if k in ('passed','failed','ignored')}
        result[package]=entry
        if entry['exit'] or not entry.get('passed'):
            entry['output']=diagnostics(package,text,clean)
        failed=errors(text)
        entry['failed_names']=sorted(failed)
        targets=sorted(set(re.findall(r'-p '+package+r' (--lib|--test [\w-]+)`',text)))
        if not targets or not failed:
            continue
        # Use an unmodified copy, including build.rs and the entire web source.
        tree=restore_stock(work)
        cmd=runner()+['cargo','test','--offline','--locked','--no-fail-fast',
                      '--manifest-path',str(tree/'Cargo.toml'),'-p',package,
                      *(word for target in targets for word in target.split()),
                      '--','--exact',*sorted(failed)]
        print(package,'retrying',len(failed),'on stock',flush=True)
        path=work/f'control{i}.log'
        with path.open('w') as stream:
            rc=subprocess.run(cmd,env=environment(),stdout=stream,stderr=subprocess.STDOUT).returncode
        output=path.read_text()
        stock=errors(output)
        entry['stock']=dict(totals(output),exit=rc,failed_names=sorted(stock),cmd=clean(' '.join(cmd)),
            output=diagnostics('stock-'+package,output,clean),
            only_linked=sorted(failed-stock),only_stock=sorted(stock-failed),
            location_differences=location_differences(text,output),
            message_differences=message_differences(text,output))
    return result
