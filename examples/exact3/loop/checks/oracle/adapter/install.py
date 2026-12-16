"""Replace selected bodies only in the scratch workspace. Never patch tests."""
from pathlib import Path
import re, shutil

here = Path(__file__).resolve().parent
def fragment(name):
    return (here/(name+".rs")).read_text()

def between(text,a,b,replacement):
    start=text.index(a)
    return text[:start]+replacement+text[text.index(b,start):]

def install(tree,dest,stage):
    base=tree/"loop/src"
    src=dest/"loop/src"
    def save(name,text):
        p=src/(name+".rs")
        if not p.is_file() or p.read_text()!=text:
            p.write_text(text)
    def original(name):
        return (base/("checks/"+name+".rs")).read_text()
    k=(stage/"abi/checks.rs").read_text()
    calls=[]
    def intercept(m):
        name=m[1]
        if name in ("digest","hash"): return m[0]
        calls.append(name)
        if name=="find":
            return m[0]+'\nif std::env::var("LOOP_CHECKS_BYPASS").as_deref()==Ok("find") {return Ok(u64::from(u32::MAX));}'
        return m[0]+f'\nif std::env::var("LOOP_CHECKS_BYPASS").as_deref()==Ok("{name}") {{return Ok(Default::default());}}'
    k=re.sub(r'pub fn lo_checks_(\w+)\([^\n]+\{',intercept,k)
    save("checks/k",k+'\n#[link(name="checks", kind="static")] unsafe extern "C" {}\n')
    save("checks/substitutes",fragment("substitutes"))
    f=(base/"checks.rs").read_text()
    f=f.replace("under, validate_path, AppendLine", "under, AppendLine")
    f=f.replace('mod declared;',  '''mod k;
fn validate_path(path:&str) -> Result<(),String> {
    if k::lo_checks_exemption_path(path.as_bytes()).unwrap() { return Ok(()); }
    Err(format!("path {path:?} must be a nonempty repository-relative path"))
}
fn span(s:&str,w:u64) -> &str {
    let i=(w>>32) as usize;
    &s[i..i+(w as u32 as usize)]
}
mod declared;''')
    f=f.replace("self.name.is_empty() || self.command.is_empty() || self.outputs.is_empty()",
                "!k::lo_checks_validate(self.name.as_bytes(),self.command.len() as u32,self.outputs.len() as u32).unwrap()")
    f=between(f,"if integration_commands.is_none_or","generators(root,",
        """if k::lo_checks_gate(integration_commands.map_or(u32::MAX,u32::from),
                report.findings.len() as u32,report.unchecked.len() as u32).unwrap() {
                """)
    f=f.replace("let source = is_source(name, input.bytes()?);",
        "let flags=k::lo_checks_inspect(name.as_bytes(),input.bytes()?).unwrap(); let source=flags&1!=0;")
    f=f.replace("content.lines().count() > 1500","flags&8!=0").replace("is_binary(name)","flags&2!=0")
    f=f.replace("input.bytes()?.contains(&0) && !source && !is_text(name)","flags&16!=0")
    f=between(f,"let basename = Path::new(name)", "patterns.scan(name", """let vendor=flags&96!=0 && (flags&32==0 || table.vendor.is_empty() ||
        table.vendor.iter().any(|v| under(name,&v.path)));
    """)
    f=between(f,"fn is_binary(","struct Patterns","")
    f=between(f,"fn reserved(domain:", "fn generators(", """fn reserved(domain:&str)->bool {
    k::lo_checks_reserved(domain.as_bytes()).unwrap()
}

""")
    f=f.replace("expected.is_none() || generated_hash.as_deref().map(str::trim) != expected",
        "k::lo_checks_drift(expected.is_some() && generated_hash.is_some(),expected.unwrap_or_default().as_bytes(),generated_hash.as_deref().unwrap_or_default().as_bytes()).unwrap()")
    f=between(f,"    trailer: Regex,", "    colors: Regex,","")
    f=between(f,'            (\n                "internal-host",','            (\n                "home-path",',"")
    f=between(f,"            legal: Regex::new", "            colors: Regex::new","")
    f=between(f,"            author: Regex::new","        })\n    }\n\n    fn scan","")
    f=between(f,"        let lines: Vec<_> = text.lines()", "            for matched in",fragment("privacy"))
    f=f.replace("inputs::digest([","scope_digest([")
    f=f.replace("inputs::content_key(inputs, &inputs.keys().cloned().collect(), &identity)", "revision_key(inputs,&identity)")
    f=between(f,"        for name in inputs.keys() {\n            if owners.row", "                report.finding(", """        let mut text=Vec::new();
        let paths:Vec<_>=owners.owner.iter().map(|o| append_span(&mut text,o.path.as_bytes())).collect();
        for name in inputs.keys() {
            let end=k::lo_checks_unowned(&paths,&text,name.as_bytes()).unwrap();
            if end!=u32::MAX {
""")
    f=f.replace("name.split('/').next().unwrap()\n                    ),","&name[..end as usize]\n                    ),")
    assert "&name[..end as usize]" in f
    save("checks",f+"\n"+fragment("scope")+"\n"+fragment("contract"))
    f=original("format")
    f=between(f,"let mut stops =", "return batch(commands,", """let stops:Vec<_>=results.iter().filter_map(|r| r.as_ref().err()).filter(|e|stopped(e)).collect();
    let machine=stops.iter().filter(|e| e.starts_with(MACHINE_LIMIT)).count();
    if k::lo_checks_retry(workers as u64,stops.len() as u64,machine as u64).unwrap() {
        """)
    f=between(f,"let paired =", "let swift:", """let mut marks:Vec<_>=lines.values().map(|l| k::lo_checks_marker(l.as_bytes()).unwrap()).collect();
        let nums:Vec<_>=lines.keys().copied().collect();
        let count=k::lo_checks_conflicts(&mut marks).unwrap() as usize;
        for &i in &marks[..count] {
            refusals.push((file.into(),nums[i as usize],"conflict-marker","resolve the conflict and remove its markers; quote or indent intentional examples".into()));
        }
    }
    """)
    f=f.replace("let changed = unified_old_lines(&text);","")
    f=between(f,"// Old line numbers", "let fix =\n            format!(\"rustfmt changes","")
    for lines,swift in [("added_lines","true"),("added","false")]:
        f=between(f,"for &line in "+lines+".intersection","refusals.push",
                  "for line in overlap("+swift+",&text,&"+lines+") { {\n                ")
    f=f[:f.index("fn unified_old_lines(")]+fragment("format")
    save("checks/format",f+"\nuse super::k;\n")
    f=original("file_cache").replace("use sha2::{Digest, Sha256};","")
    f=between(f,"const PACK_SIZE","type Pack","")
    f=between(f,"let Some(stem)", "let path = entry.path()", """let Some(name)=name.to_str() else { continue };
            let kind=k::lo_checks_entry(name.as_bytes()).unwrap();
            if kind==0 {continue;}
            let stem=&name[..name.len()-5];
            if kind==2 {
                let digest=&stem[5..];
                """)
    f=f.replace('digest.eq_ignore_ascii_case(&format!("{:x}", Sha256::digest(&bytes)))',
                'k::lo_checks_pack_valid(&bytes,digest.as_bytes()).unwrap()').replace("else if is_digest(stem)", "else")
    f=f.replace("cache.paths.len() > PACK_LIMIT","k::lo_checks_cache(0,cache.paths.len() as u64,0).unwrap()==2")
    f=f.replace("self.fresh.len() == PACK_SIZE","k::lo_checks_cache(1,self.paths.len() as u64,self.fresh.len() as u64).unwrap()!=0")
    f=f.replace("if self.fresh.is_empty() {","let op=k::lo_checks_cache(2,self.paths.len() as u64,self.fresh.len() as u64).unwrap(); if op==0 {")
    f=f.replace("self.paths.len() < PACK_LIMIT","op==1")
    f=between(f,"fn is_digest(","fn read_pack(","")
    f=between(f,"let path = directory.join(","#[cfg(test)]","let path=publish(directory,&bytes)?;\n    ")
    f=between(f,"type Pack =", "pub(super) struct FileCache",fragment("index")+"\n")
    f=f.replace("use std::collections::{BTreeMap, BTreeSet};","")
    f=f.replace("BTreeSet<String>","Index<()>").replace("BTreeSet<PathBuf>","Index<PathBuf>")
    f=f.replace("BTreeSet::new()","Index::default()").replace("Pack::new()","Pack::default()")
    f=f.replace("self.packed.contains_key(fingerprint)","self.packed.get(fingerprint).is_some()")
    f=f.replace("self.loose.contains(fingerprint)","self.loose.get(fingerprint).is_some()")
    f=f.replace("cache.loose.insert(stem.into())","cache.loose.insert(stem.as_bytes(),())")
    f=f.replace("self.fresh.insert(fingerprint.into(), report)","self.fresh.insert(fingerprint.as_bytes(), report)")
    for prefix,path in [("cache","path"),("self","path"),("self","replacement")]:
        f=f.replace(f"{prefix}.paths.insert({path});",f"{prefix}.paths.insert({path}.as_os_str().as_encoded_bytes(),{path}.clone());")
    f=f.replace("for path in std::mem::take(&mut self.paths) {", """let old=std::mem::take(&mut self.paths);
        for (_,slot) in old.ordered() {
            let path=old.values[slot].as_ref().unwrap().clone();""")
    save("checks/file_cache",f+"\nuse super::k;\n"+fragment("cache"))
    f=original("exemptions").replace("use crate::{under, validate_path};","").replace("use std::collections::BTreeSet;","")
    f=between(f,"pub(super) fn apply(", "report.by_category.clear()",fragment("exemptions"))
    f=between(f,"// A row is reported","report.finding(path", """let path=FILE;
    for row in stale {
        let line=k::lo_checks_header(text.as_bytes(),row as u64).unwrap() as usize;
        """)
    save("checks/exemptions",f+"\nuse super::k;\n")
    f=original("declared").replace("crate::tree::digest([","super::scope_digest([").replace("use crate::under;","").replace("use regex::Regex;","")
    f=f.replace("use std::path::{Component, Path, PathBuf};","use std::path::Path;")
    f=between(f,"let include = Regex", "let mut findings","")
    f=f.replace("file, input, &include","file, input").replace("    include: &Regex,","")
    f=between(f,"for capture in include.", "findings.push((",fragment("declared"))
    f=f.replace('p == "." || !under(p, &package.directory)','k::lo_checks_declared(p.as_bytes(),package.directory.as_bytes(),true).unwrap()')
    for expr in ["target","&target"]:
        f=f.replace('p == "." || under('+expr+', p)','k::lo_checks_declared(p.as_bytes(),target.as_bytes(),false).unwrap()')
    save("checks/declared",f[:f.index("fn normalize(")]+"\nuse super::k;\n")
    for p in (base/"checks/tests").glob("*.rs"):
        assert p.read_bytes()==(src/"checks/tests"/p.name).read_bytes()
    assert (base/"checks/tests.rs").read_bytes()==(src/"checks/tests.rs").read_bytes()
    return calls
