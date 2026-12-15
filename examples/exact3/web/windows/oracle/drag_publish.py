"""Publish accepted fixed and finite choices against both libraries."""
from pathlib import Path
import hashlib,json,os,subprocess,tempfile,shutil
from collections import Counter

def publish(work,tree,env,runner,linked):
    cmd=runner+['cargo','build','--offline','--locked','--manifest-path',str(tree/'Cargo.toml'),
        '-p','exact-static-web','--message-format=json']
    files=subprocess.check_output(cmd,env=env,text=True)
    deps=set()
    for item in map(json.loads,files.splitlines()):
        for file in item.get('filenames',[]):
            if file.endswith(('.rlib','.so','.dylib')):
                lib=Path(file)
                deps.add(lib.parent)
                if lib.name.startswith('libexact_static_web'): web=lib
    exe=work/('publish-linked' if linked else 'publish-stock')
    args=['-Ldependency='+str(p) for p in sorted(deps)]
    if linked: args+=['-Ldependency='+str(work)]
    subprocess.run(['rustc','--edition=2021','oracle/drag_publish.rs','--extern','exact_static_web='+str(web),
        *args,'-o',exe],check=True)
    src=tree/'web/tests'
    app=(src/'height_drag.rs').read_text().split('const APP: &str = r#"',1)[1].split('"#;',1)[0]
    varying=app.replace('transition="height 120ms ease"','transition=(sheetPx > 300 ? "height 120ms ease" : "height 500ms ease")')
    duplicate=varying+varying.splitlines(keepends=True)[-1]
    cases={'default':(src/'fixtures/height-drag.contract').read_text(),'fixed':app,'varying':varying,'duplicate':duplicate}
    root=Path(tempfile.mkdtemp(dir=work,prefix='height-'))
    trace=root/'published.trace'
    products={}
    for name,text in cases.items():
        base=root/name
        folder=base/'app'
        folder.mkdir(parents=True)
        shutil.copyfile(tree/'apps/web-fixture/events/app.json',folder/'app.json')
        (folder/'app.contract').write_text(text)
        subprocess.run(runner+[str(exe),str(base)],check=True,env=dict(env,WINDOWS_TRACE=str(trace)))
        for mode in ['dev','release']:
            for f in sorted((base/mode).rglob('*')):
                if f.is_file(): products[str(f.relative_to(root))]=hashlib.sha256(f.read_bytes()).hexdigest()
    observed=Counter(row.split('\t')[-1] for row in trace.read_text().splitlines()) if trace.exists() else {}
    print('height publication',linked,len(products),dict(observed),flush=True)
    return products,dict(observed)
