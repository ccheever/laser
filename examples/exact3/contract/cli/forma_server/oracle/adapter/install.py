from pathlib import Path
import shutil

base=Path(__file__).resolve().parent

def snippet(name): return (base/(name+'.rs')).read_text()

def splice(s,start,end,replacement):
    a=s.index(start)
    return s[:a]+replacement+'\n'+s[s.index(end,a):]

def command(s):
    s=splice(s,'    if args.first()', "    // The app's components",snippet('command'))
    s=s.replace('let (path, src) = match design(Path::new(&input)) {','''let path=design(Path::new(&input));
    let fold=crate::fs_ffi::cli_fs_fold(tag==14,path.is_some(),app.inline,!params.is_empty(),!app.packages.is_empty()).unwrap();
    let (path,src)=match path {''')
    s=s.replace('app.inline && !app.packages.is_empty() && verb != "fmt"','fold==1')
    s=s.replace('(!params.is_empty() || !app.packages.is_empty()) && verb != "fmt"','fold>=3')
    s=s.replace('if verb == "fmt"','if fold==2').replace('!rest.is_empty()','option.is_some()')
    s=s.replace('match (params.is_empty(), app.packages.is_empty())','match fold')
    s=s.replace('(true, true) =>','5 =>').replace('(_, false) =>','3 =>').replace('(false, true) =>','_ =>')
    s=s.replace('match (verb, rest)','match (tag,option)').replace('("check", [])','(11,None)')
    s=s.replace('("eval", [])','(12,None)').replace('("eval", [flag, modes]) if flag == "--mode"','(12,Some(modes))')
    s=s.replace('("ir", [])','(13,None)').replace('("ir", [flag, out]) if flag == "-o"','(13,Some(out))')
    s=splice(s,'    let mut pins = Vec::new();','    let Some(tuple)',snippet('modes'))
    s=s.replace('if formatted == src {','let choice=crate::fs_ffi::cli_fs_format(src.as_bytes(),formatted.as_bytes(),check).unwrap();\n    if choice==0 {').replace('if check {','if choice==1 {')
    s=splice(s,'    if input.extension()', '    contract::design_path(&root)', '''    let root=match crate::fs_ffi::cli_forma_design(input.as_os_str().as_encoded_bytes(),input.is_dir(),false).unwrap(){
        0=>return Some(input.to_owned()), 1=>input.join("app.contract"), _=>input.to_owned()
    };''')
    s=s.replace('let mut svgs: Vec<','let svgs: Vec<')
    s=splice(s,'    svgs.sort_unstable();','\n}',snippet('svgs'))
    s=s.replace('(!params.is_empty() || app.failed || !app.packages.is_empty()).then_some(built)','crate::fs_ffi::cli_forma_admission(!params.is_empty(),app.failed,!app.packages.is_empty()).unwrap().then_some(built)')
    s=splice(s,'    if let Some((app, design_path)) = app {','    match result {',snippet('admission'))
    s=s[:s.index('    if input.is_dir() {',s.index('fn app_contract'))]+'''    match crate::fs_ffi::cli_forma_design(input.as_os_str().as_encoded_bytes(),input.is_dir(),true).unwrap() {
        0=>input.to_owned(), 1=>input.join("app.contract"),
        _=>input.parent().unwrap_or(Path::new(".")).join("app.contract")
    }
}
'''+snippet('packet')
    s=s.replace('input.as_os_str().as_encoded_bytes(),input.is_dir()', 'extension_bytes(input),input.is_dir()')
    s=s.replace('Path::new(&input).extension().is_some_and(|e| e == "forma")',
        'crate::fs_ffi::cli_forma_design(extension_bytes(Path::new(&input)),false,false).unwrap()==0')
    s=splice(s,'    let tokens = folding\n        .tokens','    ExitCode::SUCCESS',snippet('eval'))
    s=s.replace('    if app.tokens.is_empty() && app.library.is_empty() {',
        '''    let flags=app.library.iter().map(|(_,_,d)|u8::from(d.library)).collect::<Vec<_>>();
    let plan=crate::fs_ffi::cli_fs_ir_plan(!app.tokens.is_empty(),&flags).unwrap();
    if plan==0 {''')
    s=s.replace('if !app.tokens.is_empty() || app.library.iter().any(|(_, _, d)| d.library) {','if plan&1!=0 {')
    s=s.replace('if !app.library.is_empty() {','if plan&2!=0 {')
    s=s.replace('exact_forma::parse(', 'crate::fs_design::parse(')
    s=s.replace('exact_forma::format(', 'crate::fs_design::format(')
    s=s.replace('exact_forma::check(&src, &contract_lower::forma_vocab())',
        'crate::fs_design::parse(&src).and_then(|d|exact_forma::check_design(d, &contract_lower::forma_vocab()))')
    s=splice(s,'            let design = &folding.design;', '            ExitCode::SUCCESS',snippet('checked'))
    s=splice(s,'            let lines: Vec<&str>', '                eprintln!("contract forma: a profile',
        """            let lines=all.iter().map(|d|d.line).collect::<Vec<_>>();
            if crate::fs_ffi::cli_fs_profiled(src.as_bytes(),&lines).unwrap() {""")
    s=splice(s,'            let (design, other)', '\n        }\n    }\n}',snippet('refusals'))
    return s+'\n'+snippet('path')

def server(s):
    s=s.replace('use sha2::{Digest, Sha256};','').replace('pub const PROTOCOL: &str = "forma/1.18";','').replace('"protocol": PROTOCOL','"protocol": protocol()')
    s=splice(s,'pub fn run(args:', '    let mut server =','pub fn run(dir: PathBuf) -> ExitCode {')
    s=splice(s,'fn read_line(', '/// An inverse',snippet('line')+snippet('digest'))
    s=splice(s,'Ok(Some(Some(bytes))) =>','            Err(e) => {','''Ok(Some(Some(bytes))) => match crate::fs_ffi::cli_fs_route(&bytes).unwrap() {
                14=>vec![error("a request is UTF-8")],
                15=>continue,
                tag=>server.routed(std::str::from_utf8(&bytes).unwrap(),tag)
            },''')
    s=s.replace('    fn handle(&mut self, line: &str) -> Vec<Value> {','''    #[cfg(test)]
    fn handle(&mut self,line:&str)->Vec<Value>{
        self.routed(line,crate::fs_ffi::cli_fs_route(line.as_bytes()).unwrap())
    }
    fn routed(&mut self,line:&str,tag:u32)->Vec<Value>{''')
    s=s.replace('match request["method"].as_str() {','match tag {')
    s=s.replace('Some(m @ ("resolve" | "explain" | "uses")) => {','3..=5 => {\n                let m=request["method"].as_str().unwrap();')
    s=s.replace('Some("import-plan") if crate::forma_import::marks_only(&request)','12')
    for name,tag in [('hello',1),('describe',2),('propose',6),('scrub-fold',7),('transaction',8),('undo',9),('compare',10),('revert-plan',11),('export',13)]:
        s=s.replace(f'Some("{name}") =>',f'{tag} =>')
    s=s.replace('other => vec![reply(Err(', '_ => vec![reply(Err(').replace('other.unwrap_or("(none)")','request["method"].as_str().unwrap_or("(none)")')
    s=splice(s,'        let (mut pending, mut moved','                return Err(format!(\n                    "{} changed since',snippet('recover'))
    s=splice(s,'    fn commit(\n','    fn stop(',snippet('commit'))
    s=s[:s.index('    fn complete_or_exit(')].rstrip()
    s=s[:s.rindex('    }')+5]+'\n}\n'
    from adapter import revisions
    return revisions.install(s,splice,snippet)

def install(work,tree,cli):
    src=tree/cli/'src'
    for name,fn in [('forma.rs',command),('forma_serve.rs',server)]:
        path=src/name
        path.write_text(fn(path.read_text()))
    with (src/'main.rs').open('a') as f: f.write('\nmod fs_ffi;\nmod fs_history;\nmod fs_design;\n')
    shutil.copy(work/'abi/server.rs',src/'fs_ffi.rs')
    shutil.copy(work/'history_abi/history.rs',src/'fs_history.rs')
    conversion=(work/'convert.rs').read_text()
    shutil.copy(work/'design_abi/design.rs',src/'fs_parser.rs')
    (src/'fs_design.rs').write_text('use exact_forma::*;\nmod k {include!("fs_parser.rs");}\n'+conversion)
    import hashlib
    joined=''.join((src/f).read_text() for f in ['forma.rs','forma_serve.rs'])
    assert hashlib.sha256(joined.encode()).hexdigest()==(base.parent/'callers.sha256').read_text().strip()
    (tree/cli/'build.rs').write_text('''fn main(){
        let folder=std::env::var("FS_BUILD").unwrap();
        println!("cargo:rustc-link-search=native={folder}");
        println!("cargo:rustc-link-lib=static=server");
        println!("cargo:rustc-link-lib=static=history");
        println!("cargo:rustc-link-lib=static=design");
        println!("cargo:rerun-if-changed={folder}/libdesign.a");
        println!("cargo:rerun-if-changed={folder}/libhistory.a");
        println!("cargo:rerun-if-changed={folder}/libserver.a");
    }''')
