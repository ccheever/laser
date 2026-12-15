fn source_groups<'a>(
    name:&'a str,
    roots:&BTreeSet<PathBuf>,
    owners:&BTreeSet<PathBuf>,
)->impl Iterator<Item=&'a Path>{
    let mut data=Vec::new();
    let mut ends=Vec::new();
    let mut flags=Vec::new();
    let mut rows=Vec::new();
    for path in Path::new(name).ancestors(){
        let kind=u8::from(roots.contains(path))|u8::from(owners.contains(path))<<1;
        if kind==0{continue}
        data.extend_from_slice(path.as_os_str().as_encoded_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
        flags.push(kind);
        rows.push(path);
    }
    let pair=ci::at_catalogue_scope(name.as_bytes(),&data,&ends,&flags).unwrap();
    [pair as u32,(pair>>32) as u32].into_iter().filter(|i|*i!=0).map(move|i|rows[i as usize-1])
}

// Serialize each field once in Cargo order. The K caller builds its
// own identifier index and resolves edges by byte identity.
struct CatalogueGraph<'a> {
    source: &'a [Node],
    text: Vec<u8>,
    nodes: Vec<ci::AtCiGraphRow>,
    deps: Vec<ci::AtCiGraphRow>,
    kinds: Vec<u8>,
    ends: Vec<u32>,
}

impl<'a> CatalogueGraph<'a> {
    fn new(source: &'a [Node]) -> Self {
        fn row(text: &mut Vec<u8>, value: &str, end: usize) -> ci::AtCiGraphRow {
            let start = u32::try_from(text.len()).unwrap();
            text.extend_from_slice(value.as_bytes());
            ci::AtCiGraphRow { start, stop: text.len().try_into().unwrap(), end: end.try_into().unwrap() }
        }
        let (mut nodes, mut deps, mut text) = (Vec::new(), Vec::new(), Vec::new());
        let (mut kinds, mut ends) = (Vec::new(), Vec::new());
        for node in source {
            for dep in &node.deps {
                for kind in &dep.dep_kinds {
                    kinds.extend_from_slice(kind.kind.as_deref().unwrap_or("").as_bytes());
                    ends.push(kinds.len().try_into().unwrap());
                }
                deps.push(row(&mut text, &dep.pkg, ends.len()));
            }
            nodes.push(row(&mut text, &node.id, deps.len()));
        }
        Self { source, text, nodes, deps, kinds, ends }
    }

    fn walk(&self, id: &'a str) -> Result<Vec<(&'a str,bool)>> {
        let mut order = vec![0; self.nodes.len()+1];
        let n = ci::at_catalogue_walk(id.as_bytes(), &self.text, &self.nodes, &self.deps,
            &self.kinds, &self.ends, &mut order, &mut vec![0; self.nodes.len()]).unwrap();
        if n <= 0 { return Err("missing archive dependency node".into()); }
        let count=n as u32 as usize;
        let mut visits:Vec<_>=order[..count].iter()
            .map(|i| (self.source[*i as usize].id.as_str(),true)).collect();
        if n>>32==1 {
            let incoming=order[count];
            let unresolved=if incoming==u32::MAX { id } else {
                self.source.iter().flat_map(|node| &node.deps)
                    .nth(incoming as usize).unwrap().pkg.as_str()
            };
            visits.push((unresolved,false));
        }
        Ok(visits)
    }
}
