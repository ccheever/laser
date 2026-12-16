"""The generator and importers are private modules in the binary."""
from pathlib import Path
import os, re, json, shutil, subprocess

root=Path(__file__).resolve().parent
adapter=root/'adapter'
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
tree=target.parent/'emit-tree'
rust=Path(os.environ.get('RUST_TREE','.')).resolve()
cli=Path('contract/cli')
source=rust/cli/'src'
dest=tree/cli/'src'
work=target/'forma_emit'
modules=['forma_gen','forma_import','forma_export','forma_import_css']

def reference():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,
            ignore=lambda p,files: ['.git','target'] if Path(p)==rust else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
        (tree/'.emit-copy').touch()
    assert (tree/'.emit-copy').exists()
    shutil.copyfile(rust/cli/'Cargo.toml',tree/cli/'Cargo.toml')
    shutil.rmtree(tree/cli/'fe_capture',ignore_errors=True)
    shutil.rmtree(tree/cli/'fe_route',ignore_errors=True)
    for mod in modules+['main','lib']:
        shutil.copyfile(source/(mod+'.rs'),dest/(mod+'.rs'))
    for path in ['build.rs','src/fe.rs','src/emit.rs','src/designs.json']:
        (tree/cli/path).unlink(missing_ok=True)

def prepare():
    fixtures=target.parent/'fixtures'
    fixtures.mkdir(exist_ok=True)
    os.environ.update(CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',
                      TMPDIR=str(fixtures),FE_CAPTURE=str(work))

def append(module,*files):
    with (dest/(module+'.rs')).open('a') as f:
        for path in files:
            f.write('\n'+(root/path).read_text()+'\n')

def capture():
    global dest
    dest=tree/cli/'fe_capture'
    (tree/cli/'Cargo.toml').write_text((rust/cli/'Cargo.toml').read_text()+'\n[[test]]\nname="fe_oracle"\npath="fe_capture/main.rs"\n')
    if dest.exists(): shutil.rmtree(dest)
    shutil.copytree(source,dest)
    fixture=(rust/cli/'tests/it/forma_gen.rs').read_text()
    designs=list(dict.fromkeys(json.loads(x) for x in re.findall(r'"forma [^"\n]*?\\n[^"\n]*"',fixture)))
    designs.extend(['forma app\n','forma t\n\naxes\n  a = p | q\n  b = l | r\n\ntheme\n  ink = #123\n    when a=p: #234\n  paper = #777\n    when b=r: #345\n'])
    (dest/'designs.json').write_text(json.dumps(designs))
    (dest/'main.rs').open('a').write('\nmod fe;\n')
    import type_replay
    type_replay.capture(dest,rust/cli,root)
    append('fe','adapter/packet.rs','adapter/width.rs','capture.rs')
    append('forma_gen','adapter/design.rs','adapter/folding.rs','generate.rs')
    append('forma_export','adapter/entries.rs','export.rs')
    append('forma_import','adapter/op.rs','import.rs')
    append('forma_import_css','adapter/markers.rs','css.rs')

def replace(module,start,stop,body):
    f=dest/(module+'.rs')
    text=f.read_text()
    a=text.index(start)
    b=text.index(stop,a) if stop else len(text)
    f.write_text(text[:a]+body+'\n'+text[b:])

def install():
    global dest
    dest=tree/cli/'src'
    reference()
    (dest/'main.rs').open('a').write('\nmod fe;\n')
    (tree/cli/'build.rs').write_text('''fn main() {
    let lib=std::env::var("FE_CAPTURE").unwrap();
    println!("cargo:rustc-link-search=native={lib}");
    println!("cargo:rustc-link-lib=static=emit");
    println!("cargo:rerun-if-changed={lib}/libemit.a");
}''')
    shutil.copyfile(work/'abi/emit.rs',dest/'emit.rs')
    append('fe','adapter/packet.rs','adapter/width.rs','adapter/pairs.rs','adapter/call.rs','adapter/sheet.rs')
    replace('forma_gen','use std::fmt::Write;', 'use std::path','')
    replace('forma_gen','pub fn camel','/// A length, a type token','')
    replace('forma_gen','/// A value as CSS outside','pub fn run','')
    replace('forma_gen','    let Some(path) = design.or_else(', ' else {\n        eprintln!("contract forma gen: {input}', '    let Some(path) = gen_path(&params,design,app,root,&contract)')
    replace('forma_gen','        .or_else(|e| match path.exists()', '        .map_err(|e| vec!', '        .or_else(|e| gen_read_error(&params,path.exists(),e))')
    append('fe','adapter/app_design.rs')
    append('forma_gen','adapter/folding.rs','adapter/generate.rs','adapter/path_choice.rs')
    replace('forma_export','const KEPT_BYTES:', '/// The baselines kept','')
    replace('forma_export','pub fn baselines','/// A directory','')
    replace('forma_export','fn kept_files','#[cfg(test)]','')
    replace('forma_export','/// Keep '+chr(96)+'exported','/// The baselines kept','')
    replace('forma_export','        if n > left','        // (a read','''        let remaining=ffi::cli_fe_charge(left,n).unwrap();
        if remaining<0 { break; }
        left=remaining as u64;''')
    f=dest/'forma_export.rs'
    f.write_text(f.read_text()
                 .replace('take(KEPT)','take(ffi::cli_fe_retained(false).unwrap() as usize)')
                 .replace('kept_within(design, KEPT_BYTES)','kept_within(design, ffi::cli_fe_limit().unwrap())'))
    append('forma_export','adapter/entries.rs','adapter/export.rs','adapter/commit.rs')
    replace('forma_import','pub(crate) fn marks_only','/// One import','')
    replace('forma_import','/// An operation as','#[cfg(test)]','')
    replace('forma_import','    // A held re-import recomputed:', '    if !request["marks"]', (adapter/'request.rs').read_text())
    replace('forma_import','    let kind = field("kind")','    // A baseline the client carries',(adapter/'files.rs').read_text())
    replace('forma_import','    if prefix.is_some_and','    Some(match kind', '''    let why=crate::fe::text(crate::fe::ffi::cli_fe_prefix,prefix.unwrap_or("").as_bytes());
    if !why.is_empty() {
        return Some(Err(vec![exact_forma::Diagnostic {
            id:"forma-import-source",message:why,line:1,col:1,
        }]));
    }''')
    replace('forma_import','            if kind.is_dir() {','                let name = p',"""            let tag=match (kind.is_dir(),file,kind.is_symlink()) {
                (true,_,_)=>1, (_,true,false)=>2, (_,true,true)=>3, _=>0
            };
            let step=crate::fe::ffi::cli_fe_source_step(tag,out.len() as u32,entry.file_name().as_encoded_bytes()).unwrap();
            match step {
                1 => stack.push(p),
                3 => return Err(std::io::Error::other("more than 10,000 JSON files")),
                2 => {""")
    replace('forma_import','                out.push((name, std::fs::read_to_string(&p)?));','fn import_json',"""                out.push((name, std::fs::read_to_string(&p)?));
                }
                _ => {}
            }
        }
    }
    Ok(source_pairs(&out.iter().flat_map(|(n,t)|[n.as_str(),t.as_str()]).collect::<Vec<_>>(),false))
}
""")
    append('forma_import','adapter/op.rs','adapter/import.rs','adapter/sources.rs')
    replace('forma_import_css','/// One custom property declaration read','/// The source\'s name','')
    replace('forma_import_css','fn without_block','/// A token\'s mark','')
    replace('forma_import_css','/// The indent of the',None,'')
    append('lib','adapter/overlay.rs')
    css='forma_import_css'
    replace(css,'    let whole = !app.tokens', '    let canonical =', (adapter/'select_css.rs').read_text())
    replace(css,'        let (mut dropped, mut outside)', '    };\n    let say_refused', (adapter/'retry.rs').read_text())
    path=dest/(css+'.rs')
    path.write_text(path.read_text()
        .replace('let block = first..first + tokens.len();','let mut lease=contract::FeCache::default();')
        .replace('fn checked(', 'fn checked(lease: &mut contract::FeCache,')
        .replace('match checked(&text,', 'match checked(&mut lease,&text,')
        .replace('let (said, folded) = match checked', 'let (said, folded, header) = match checked')
        .replace('Vec<exact_forma::Checked>), String>', 'Vec<exact_forma::Checked>, Vec<u8>), String>')
        .replace('said.collect(), Vec::new()', 'said.collect(), Vec::new(), css_header(app,false,12)')
        .replace('said.collect(), folding.tokens', 'said.collect(), folding.tokens, header'))
    append(css,'adapter/markers.rs','adapter/css.rs','adapter/read.rs',
           'adapter/refusal_fields.rs','adapter/admission.rs')
    append('fe','adapter/args.rs')
    for mod,(stop,bindings) in commands.items():
        body='''pub fn run(args: &[String]) -> ExitCode {
    let values=match crate::fe::args(crate::fe::ffi::cli_'''+mod+'''_run,args,USAGE) {
        Ok(v)=>v,
        Err(status)=>return status,
    };
    '''+bindings
        replace(mod,'pub fn run(args: ',stop,body)

commands={
    'forma_gen':('    let app = Path::new(&input);','''let [target,input,out,_]=values;
    let (target,input,out)=(target.unwrap(),input.unwrap(),out.map(PathBuf::from));'''),
    'forma_export':('    if kind != "dtcg"','''let [kind,input,out,_]=values;
    let (kind,input)=(kind.unwrap(),input.unwrap());'''),
    'forma_import':('    // The source\'s files:', '''let [kind,source,app,prefix]=values;
    let (kind,source)=(kind.unwrap(),source.unwrap());'''),
    'forma_import_css':('    let css = match std::fs', '''let [_,source,app,_]=values;
    let source=PathBuf::from(source.unwrap());
    let app=app.map(PathBuf::from);'''),
}
