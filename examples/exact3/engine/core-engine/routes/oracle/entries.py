"""Build-time provenance for the installed adapter, independent of installer templates.

The reviewed manifest describes individual functions, including helpers shared
by several Rust methods. Runtime differential and corruption tests live separately.
"""
import collections,hashlib,re,subprocess,sys
from pathlib import Path as P

modules=('covered','dialogs','routing')
manifest=P(__file__).with_name('adapter-entries.tsv')
pattern=re.compile(r'(?m)^([ \t]*)(?:pub(?:\([^)]*\))? )?fn (\w+)[<(]')

def functions(src):
    # The pinned modules have balanced braces within strings. Ignore line comments.
    counts=collections.Counter()
    last=0
    for m in pattern.finditer(src):
        assert m.start()>=last,m[2]
        start=src.index('{',m.end())
        depth=0
        for brace in re.finditer(r'//[^\n]*|"(?:(?:\\.)|[^"\\])*"|[{}]',src[start:]):
            if brace[0]=='{':depth+=1
            if brace[0]=='}':
                depth-=1
                if not depth:break
        assert depth==0
        last=start+brace.end()
        counts[m[2]]+=1
        key=m[2]+('#'+str(counts[m[2]]) if counts[m[2]]>1 else '')
        yield key,(m.start(),start+1,last,src[m.start():last])

def inventory(root):
    for mod in modules:
        src=(root/(mod+'.rs')).read_text()
        for key,(a,b,c,fn) in functions(src):
            calls=re.findall(r'\b(?:k|routes_k::route)::((?:ce_|cr_)\w+)\(',fn)
            yield mod+'.'+key,(hashlib.sha256(fn.encode()).hexdigest(),','.join(calls) or '-')

def verify(root):
    expected={k:(digest,calls) for k,digest,calls in (line.split('\t') for line in manifest.read_text().splitlines())}
    actual=dict(inventory(root))
    for k in sorted(set(expected)|set(actual)):
        if expected.get(k)!=actual.get(k):
            sys.exit('routes entry mismatch '+k)
    return len(actual)

def controls(rust,tree,stage):
    from harvest import pkg,write
    root=tree/pkg
    dep=root/'routes-k'
    src=root/'src'
    # Build the actual dependency. Verify all installed functions before
    # compiling any substituted engine body, even if its old types were removed.
    build=dep/'build.rs'
    initial=build.read_text()
    verify(src)
    write(dep/'entries.py',P(__file__).read_text())
    write(dep/manifest.name,manifest.read_text())
    code=initial.replace('fn main(){','''fn main(){
        for file in ["../src/covered.rs","../src/dialogs.rs","../src/routing.rs","entries.py","adapter-entries.tsv"] {
            println!("cargo:rerun-if-changed={file}");
        }
        let status=std::process::Command::new("python3").args(["-B","entries.py","../src"]).status().unwrap();
        assert!(status.success(),"route adapter entry changed");''')
    assert code!=initial
    cmd=['cargo','check','--offline','--locked','-p','routes-k']
    def build_one(fault=None):
        p=subprocess.run(cmd,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if fault is None:
            assert not p.returncode,p.stdout[-1200:]
        else:
            assert p.returncode and ('routes entry mismatch '+fault+'\n') in p.stdout,(fault,p.stdout[-1200:])
    refused={}
    try:
        write(build,code)
        build_one()
        for mod in modules:
            path=src/(mod+'.rs')
            stock=dict(functions((rust/pkg/'src'/path.name).read_text()))
            normal=path.read_text()
            try:
                for key,(a,b,c,body) in functions(normal):
                    if key.startswith('reference_'):continue
                    if key in stock and stock[key][3]==body: continue
                    ident=mod+'.'+key
                    if key in stock:
                        # Keep the entire K path, substitute the stock body as
                        # the returned answer. Skip the K path in the F1 trial.
                        old=stock[key][3]
                        if ident=='covered.covered':
                            fault=old
                            kind='stock'
                        else:
                            fault=normal[a:b]+'\nlet _ = (|| {'+normal[b:c-1]+'})();\n'+old[old.index('{')+1:]
                            kind='stock_after_adapter'
                    else:
                        # A new helper has no stock function to restore.
                        fault=normal[a:b]+' return; '+normal[b:c]
                        kind='early_return'
                    write(path,normal[:a]+fault+normal[c:])
                    build_one(ident)
                    refused[ident]=kind
            finally:
                write(path,normal)
        build_one()
    except BaseException:
        write(build,initial)
        raise
    # Keep the guard installed for all subsequent Cargo builds. The next
    # clean install regenerates the dependency before the next trial.
    assert refused['covered.covered']=='stock'
    print('Adapter build controls refused',len(refused),collections.Counter(refused.values()),flush=True)
    stage['entry_controls']=dict(command=' '.join(cmd),entries=len(refused),refused=refused)

if __name__=='__main__':
    verify(P(sys.argv[1]))
