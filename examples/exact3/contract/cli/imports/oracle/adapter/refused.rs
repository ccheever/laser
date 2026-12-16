use cli_k as k;
use std::collections::HashMap;

#[derive(Default)]
struct Text<'a> {
    bytes: Vec<u8>,
    ends: Vec<u32>,
    ids: HashMap<&'a str,u32>,
}

impl<'a> Text<'a> {
    fn intern(&mut self, word: &'a str) -> u32 {
        if self.ends.is_empty() { self.ends.push(0); }
        *self.ids.entry(word).or_insert_with(|| {
            self.bytes.extend_from_slice(word.as_bytes());
            self.ends.push(self.bytes.len().try_into().unwrap());
            u32::try_from(self.ends.len()-2).unwrap()
        })
    }
}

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
        let mut keys = vec![];
        let mut strings = Text::default();
        let mut paths = HashMap::new();
        let later = result.as_ref().err().map(Vec::as_slice).unwrap_or_default();
        let all: Vec<_> = self.data_words.iter().chain(&self.errors).chain(later).collect();
        for e in &all {
            let next = u32::try_from(paths.len()).unwrap();
            let path = *paths.entry(&e.file).or_insert(next);
            keys.extend([strings.intern(&e.id),strings.intern(&e.message),path,
                e.span.source_id,e.span.line,e.span.col]);
        }
        let mut flags = vec![0;later.len()];
        if syntax>0 && !self.whole {
            let mut hidden=Vec::new();
            for (source,h) in &self.hidden {
                let (first,last)=h.lines.unwrap_or_default();
                hidden.extend([strings.intern(&h.name),strings.intern(&h.kind),
                    h.component.is_some() as u32,h.lines.is_some() as u32,*source,first,last]);
            }
            assert!(k::cli_import_suppression(&strings.bytes,&strings.ends,
                &keys[(data+syntax)*6..],&hidden,&mut flags).unwrap());
        }
        let mut order = vec![0;all.len()];
        let n=k::cli_refused_join(data.try_into().unwrap(),syntax.try_into().unwrap(),
            self.whole,&keys,&flags,&mut order).unwrap();
        if n == -4 { return result; }
        Err(order[..usize::try_from(n).unwrap()].iter().map(|&i| all[i as usize].clone()).collect())
    }
}
