use cli_k as k;
// Standalone differential harness. The installed adapter uses the
// combined crate's identical name_table binding.
#[link(name="name_table",kind="static")]
unsafe extern "C" {}
#[path="abi/name_table.rs"] mod ids;

impl Refused {
    pub(crate) fn hides(&self, e: &CompileError) -> bool {
        self.hidden.iter().any(|(source,h)| {
            let (first,last) = h.lines.unwrap_or_default();
            k::cli_refused_hides(e.id.as_bytes(),e.message.as_bytes(),h.name.as_bytes(),
                h.kind.as_bytes(),h.component.is_some(),h.lines.is_some(),*source,first,last,
                e.span.source_id,e.span.line).unwrap()
        })
    }

    pub(crate) fn join<T>(&self, result: Result<T, Vec<CompileError>>) -> Result<T, Vec<CompileError>> {
        let data = self.data_words.len();
        let syntax = self.errors.len();
        let later=result.as_ref().err().map(Vec::as_slice).unwrap_or_default();
        let all:Vec<_>=self.data_words.iter().chain(&self.errors).chain(later).collect();
        let mut bytes=Vec::new();
        let mut ends=vec![0];
        for name in all.iter().flat_map(|e|[e.id.as_bytes(),e.message.as_bytes()])
            .chain(self.hidden.iter().flat_map(|(_,h)|[h.name.as_bytes(),h.kind.as_bytes()])) {
            bytes.extend_from_slice(name);
            ends.push(u32::try_from(bytes.len()).unwrap());
        }
        let mut names=vec![0;ends.len()-1];
        let mut scratch=vec![0;names.len()];
        let count=ids::cli_import_ids(false,&bytes,&ends[1..],&mut names,&mut scratch).unwrap();
        assert!(count>=0);
        let mut raw=Vec::new();
        let mut stops=Vec::new();
        for e in &all {
            if let Some(path)=&e.file {raw.extend_from_slice(path.as_os_str().as_encoded_bytes())}
            stops.push(u32::try_from(raw.len()).unwrap());
        }
        let mut paths=vec![0;all.len()];
        let count=ids::cli_import_ids(true,&raw,&stops,&mut paths,&mut scratch).unwrap();
        assert!(count>=0);
        let mut keys=Vec::new();
        for (i,e) in all.iter().enumerate() {
            let path=e.file.as_ref().map(|_|paths[i]).unwrap_or(u32::MAX);
            keys.extend([names[2*i],names[2*i+1],path,e.span.source_id,e.span.line,e.span.col]);
        }
        let mut flags=vec![0;later.len()];
        if syntax>0 && !self.whole {
            let mut hidden=Vec::new();
            for (i,(source,h)) in self.hidden.iter().enumerate() {
                let (first,last)=h.lines.unwrap_or_default();
                let offset=2*(all.len()+i);
                hidden.extend([names[offset],names[offset+1],h.component.is_some() as u32,
                    h.lines.is_some() as u32,*source,first,last]);
            }
            assert!(k::cli_import_suppression(&bytes,&ends,&keys[(data+syntax)*6..],&hidden,&mut flags).unwrap());
        }
        let mut order = vec![0;all.len()];
        let n=k::cli_refused_join(data.try_into().unwrap(),syntax.try_into().unwrap(),
            self.whole,&keys,&flags,&mut order).unwrap();
        if n == -4 { return result; }
        Err(order[..usize::try_from(n).unwrap()].iter().map(|&i| all[i as usize].clone()).collect())
    }
}
