"""Install source and provenance projections only in the scratch workspace."""
from pathlib import Path


def cut(s,a,b,replacement=""):
    start=s.index(a)
    return s[:start]+replacement+s[s.index(b,start):]


def authored(src):
    src=cut(src,"#[derive(Clone, Debug)]\npub struct Sources","impl Sources {")
    src=src.replace("    sync::Arc,","")
    src=cut(src,"            sources.design = Some(","        }\n        Ok(sources)", """
            let rank=sources.index.path_rank(&path).ok_or_else(||
                format!("The selected design {} is absent from the source graph.",path.display()))?;
            sources.seal((rank+1).try_into().unwrap(),0);
""")
    src=src.replace("            |_| true,","            false,").replace("overlays, is_contract,","overlays, true,")
    src=src.replace("includes: impl Fn(&Path) -> bool,","only: bool,")
    src=src.replace("let mut files: BTreeMap<String, File> = BTreeMap::new();","let mut index_store=Index::new();")
    src=cut(src,"            if matches!(\n                source.origin,","            let name = graph_name",'''            let overlay=overlays.iter().find(|(file,_)|same_path(file,path));
            let request=k::ses_sources_read(matches!(source.origin,contract::Origin::Builtin),
                matches!(source.origin,contract::Origin::Pinned(_)),only,is_contract(path),overlay.is_some()).unwrap();
            if request==0 {continue;}
''')
    src=cut(src,"            let file = if let Some((_, text))","            } else {",'''            let file = if request==1 {
                index_store.insert(&name,path.clone(),overlay.unwrap().1.as_bytes())
''')
    src=src.replace("File::new(path.clone(), &bytes)","index_store.insert(&name,path.clone(),&bytes)")
    src=src.replace("if let Some(previous) = files.get(&name)","if let (Some(previous),_) = file").replace(
        "if previous.path != file.path","if !same_path(&previous,path)").replace("            files.insert(name, file);","")
    src=cut(src,"        Ok(Self {\n            root: root.into()", "    pub(crate) fn contracts(", """        Ok(Self::open(root,index_store))
    }
""")
    src=cut(src,"        self.files\n            .get_key_value(","    pub(crate) fn public_error(","""        self.index.contracts()
    }

    pub fn name_at(&self,path:&Path)->Option<&str>{
        self.index.path_rank(path).map(|rank|self.index.name(rank))
    }

""")
    src=cut(src,"    pub fn root(","    pub fn local_imports(")
    src=src.replace("&self.root,", "self.root(),").replace("path.starts_with(&self.root)","path.starts_with(self.root())")
    src=cut(src,"    fn graph_revision(","    pub(crate) fn file_revision(")
    src=src.replace("self.files.get(file).map(|file| file.revision.as_str())","self.index.revision(file)")
    src=cut(src,'        if file.starts_with("exact:")','        self.index.revision(file)')
    src=cut(src,"    pub fn mounted_identity(","    pub(crate) fn caller(")
    src=cut(src,"    fn unique_slice(","    pub(crate) fn slice(")
    src=cut(src,"    pub(crate) fn slice(","    pub fn resolve(")
    src=cut(src,"    pub fn resolve(","fn is_contract(","}\n\n")
    src=cut(src,"fn source_name(","/// A checked single literal")
    src=src[:src.index("/// A checked single literal")]
    return src+Path("oracle/adapter/index.rs").read_text()+Path("oracle/adapter/shift.rs").read_text()+Path("oracle/adapter/anchors.rs").read_text()+Path("oracle/adapter/names.rs").read_text()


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
