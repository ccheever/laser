"""Install source and provenance projections only in the scratch workspace."""
from pathlib import Path


def cut(s,a,b,replacement=""):
    start=s.index(a)
    return s[:start]+replacement+s[s.index(b,start):]


def authored(src):
    src=src.replace("    root: PathBuf,","    root: PathBuf,\n    index: Index,",1)
    src=cut(src,"impl File {","impl Sources {")
    src=src.replace("            |_| true,","            false,").replace("overlays, is_contract,","overlays, true,")
    src=src.replace("includes: impl Fn(&Path) -> bool,","only: bool,")
    src=src.replace("let mut files: BTreeMap","let mut index_store=Index::new();\n        let mut files: BTreeMap")
    src=cut(src,"            if matches!(\n                source.origin,","            let name = graph_name",'''            let overlay=overlays.iter().find(|(file,_)|file==path);
            let request=k::ses_sources_read(matches!(source.origin,contract::Origin::Builtin),
                matches!(source.origin,contract::Origin::Pinned(_)),only,is_contract(path),overlay.is_some()).unwrap();
            if request==0 {continue;}
''')
    src=cut(src,"            let file = if let Some((_, text))","            } else {",'''            let file = if request==1 {
                index_store.insert(&name,path.clone(),overlay.unwrap().1.as_bytes())
''')
    src=src.replace("File::new(path.clone(), &bytes)","index_store.insert(&name,path.clone(),&bytes)")
    src=src.replace("Self::graph_revision(&files, false)","index_store.digest(false)")
    src=src.replace("Self::graph_revision(&files, true),","index_store.digest(true),\n            index:index_store,")
    src=cut(src,"    fn graph_revision(","    pub fn revision(")
    src=src.replace("File::new(path, text.as_bytes())","self.index.insert(name,path,text.as_bytes())")
    src=src.replace("Self::graph_revision(&self.files, ","self.index.digest(")
    src=cut(src,"    /// Check the held inputs.","    pub(crate) fn file_revision(")
    src=cut(src,"    pub fn resolve(","    /// Find a literal id")
    src=cut(src,"    pub fn range(","    pub(crate) fn with_graph")
    src=cut(src,"    pub(crate) fn advance_graph","    pub fn apply(")
    src=src[:src.index("    fn shift(")]+"}\n"
    return src+Path("oracle/adapter/index.rs").read_text()+Path("oracle/adapter/shift.rs").read_text()


def provenance(src):
    src=src.replace('let (place, sites, nodes) = engine.mounted_at(&at.file, at.line, at.col?)?;', '''let col=ses_bindings::ses_provenance_request(at.col.is_some(),at.col.unwrap_or_default()).unwrap();
    let (place, sites, nodes) = engine.mounted_at(&at.file, at.line, u32::try_from(col).ok()?)?;''')
    return src[:src.index('    engine\n        .enclosing_callers(use_id)?')]+'''    let calls=engine.enclosing_callers(use_id)?.collect::<Vec<_>>();
    let mut bytes=Vec::new();
    let mut ends=Vec::new();
    for (path,_) in &calls {
        bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    if !ses_bindings::ses_provenance_callers(&bytes,&ends).unwrap(){ return None; }
    Some(calls.into_iter().map(|(file,[start,end])|Place{
        file:file.to_str().unwrap().into(),start,end
    }).collect())
}
'''


def install(tree):
    for name,replace in (("authored",authored),("provenance",provenance)):
        path=tree/("session/src/"+name+".rs")
        path.write_text(replace(path.read_text()))
