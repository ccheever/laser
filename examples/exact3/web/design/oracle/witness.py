"""Post-call witnesses from the test-only linked archive, never the benchmarks."""
from stage import root,work
from collections import Counter
import hashlib, json, re, os, subprocess

# Attribute calls to their adapter expression. In particular, pair_color and
# edit_tokens call the same K symbol. One must not witness the other.
trace=r'''
#[track_caller]
fn design_observe(op: &'static str) {
    use std::io::Write;
    let loc=std::panic::Location::caller();
    thread_local! {
        static SITES: std::cell::RefCell<std::collections::HashSet<(&'static str,u32,&'static str)>>=Default::default();
    }
    if !SITES.with(|s|s.borrow_mut().insert((loc.file(),loc.line(),op))) {return}
    let Some(dir)=std::env::var_os("DESIGN_WITNESS") else { return };
    let file=std::path::Path::new(loc.file()).file_name().unwrap().to_str().unwrap();
    let name=format!("{file}:{}:{op}\n",loc.line());
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(dir).unwrap();
    f.write_all(name.as_bytes()).unwrap();
}
'''
owners={'storage':'logabi/log.rs','imports':'mapabi/imports.rs','styles':'styleabi/styles.rs'}

def instrument(path,owner=None):
    lines=[]
    n=0
    current=None
    for line in (work/path).read_text().splitlines():
        decl=re.match(r'\s*pub fn (?:r#(\w+)|(web_design_\w+))\(',line)
        if decl:
            current=owner+'.'+decl[1] if owner else decl[2]
            assert current
            lines.append('#[track_caller]')
        lines.append(line)
        if current and re.search(r'unsafe \{ (?:laser_web_design_\w+|method\d+)\(',line):
            lines.append(f'crate::design_observe("{current}");')
            current=None
            n+=1
    assert n and not current
    dest=work/('trace_'+(owner or 'editdep')+'.rs')
    dest.write_text('\n'.join(lines)+'\n'+trace)
    return dest.name

def owner_links():
    for owner,path in owners.items():
        lib='design_'+owner
        subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name',lib,
                        '-O',instrument(path,owner),'-L','.','-l','static='+lib,'-o','lib'+lib+'.rlib'],cwd=work,check=True)

def entries(src):
    files=['tokens.rs','bridge.rs']
    seen={}
    while files:
        file=files.pop()
        if file in seen: continue
        text=(src/file).read_text()
        files.extend(re.findall(r'include!\("(\w+\.rs)"\)',text))
        owner={'storage.rs':'storage','design_styles.rs':'styles','imports.rs':'imports'}.get(file)
        names=[]
        if owner:
            methods=re.findall(r'^\s*fn (\w+)\(', (root/(owner+'.lsrk')).read_text(),re.M)
            names=[(m.start(1),owner+'.'+m[1]) for m in re.finditer(r'\.('+'|'.join(methods)+r')\(\s*0\s*[,)]',text)]
        names.extend((m.start(1),m[1]) for m in re.finditer(r'k::(web_design_\w+)\(',text))
        seen[file]=dict(sha256=hashlib.sha256(text.encode()).hexdigest(),
                        sites=[f"{file}:{text.count(chr(10),0,pos)+1}:{name}" for pos,name in sorted(names)])
    return seen

def verify(variant,src):
    data=entries(src)
    expected=json.loads((root/'oracle/entries.json').read_text())[variant]
    assert data==expected,('changed adapter body or missing K entry',variant)
    sites={site for f in data.values() for site in f['sites']}
    return sites

def save(variant,src,labels):
    sites=verify(variant,src)
    calls=Counter()
    for label in labels:
        path=work/(label+'.trace')
        calls.update(path.read_text().splitlines())
    assert calls and not calls.keys()-sites,sorted(calls.keys()-sites)
    rows={name:calls[name] for name in sorted(sites)}
    print(variant,'unseen',[name for name,n in rows.items() if not n],flush=True)
    (work/(variant+'.sites')).write_text(json.dumps(rows,indent=2))

def supplemental(src,variant):
    # Append only for the separately named probe invocation. The original
    # Rust test suites have already run on the unmodified test tree.
    from integrate import execute
    path=src/'tokens.rs'
    original=path.read_text()
    if variant!='stock': verify(variant,src)
    extra=(root/'oracle/audit_calls.rs').read_text()
    if variant=='owners':
        extra+='''\n#[test]
fn audit_long_document() {
    let mut census=crate::census::Census::design();
    let css="x".repeat(320);
    census.edit_sheets.insert("index".into(),css.clone());
    assert_eq!(take_shape(&mut census).css(1).unwrap(),crate::output::document_sheet(&css));
}
'''
    try:
        path.write_text(original+'\n'+extra)
        result=execute('probe-'+variant,variant!='stock',extra=['--lib','tokens::audit_'])
        assert result['passed'] and not result['exit'],result
    finally:
        path.write_text(original)
