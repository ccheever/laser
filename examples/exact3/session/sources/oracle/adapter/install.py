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
                source_problem(3,&path.to_string_lossy(),""))?;
            sources.seal((rank+1).try_into().unwrap(),0);
""")
    src=src.replace("            |_| true,","            false,").replace("overlays, is_contract,","overlays, true,")
    src=src.replace("includes: impl Fn(&Path) -> bool,","only: bool,")
    src=src.replace("let mut files: BTreeMap<String, File> = BTreeMap::new();","let mut graph_store=Self::open(root);")
    src=cut(src,"            if matches!(\n                source.origin,","            let name = graph_name",'''            let overlay=overlays.iter().find(|(file,_)|same_path(file,path));
            let request=k::ses_sources_read(matches!(source.origin,contract::Origin::Builtin),
                matches!(source.origin,contract::Origin::Pinned(_)),only,is_contract(path),overlay.is_some()).unwrap();
            if request==0 {continue;}
''')
    src=cut(src,"            let file = if let Some((_, text))","            } else {",'''            if request==1 {
                graph_store.store(&name,path,overlay.unwrap().1.as_bytes(),false)?
''')
    src=src.replace('format!("{name}: {error}; restore this source before reopening")',
                    'source_problem(5,&name,&error.to_string())')
    src=cut(src,"                File::new(path.clone(), &bytes)", "    pub(crate) fn contracts(", """                graph_store.store(&name,path,&bytes,false)?
            }
        }
        graph_store.seal(0,0);
        Ok(graph_store)
    }
""")
    src=cut(src,"        self.files\n            .get_key_value(","    pub(crate) fn public_error(","""        self.index.contracts()
    }

    pub fn name_at(&self,path:&Path)->Option<&str>{
        self.index.path_rank(path).map(|rank|self.index.name(rank))
    }

""")
    src=cut(src,"    pub fn root(","    pub(crate) fn file_revision(")
    src=src.replace("&self.root,", "self.root(),")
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
    return src[:src.index("impl Provenance for CoreEngine")] + Path("oracle/adapter/provenance.rs").read_text()


def install(tree):
    for name,replace in (("authored",authored),("provenance",provenance)):
        path=tree/("session/src/"+name+".rs")
        path.write_text(replace(path.read_text()))
