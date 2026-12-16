fn shape_packet(query:Option<&(Option<u32>,String)>, keys:impl ExactSizeIterator<Item=(Option<u32>,impl AsRef<str>)>)->Pack {
    let mut p=Pack::default();
    p.word(query.is_some() as u32);
    p.count(keys.len());
    p.word(query.and_then(|x|x.0).unwrap_or(u32::MAX));
    p.opt(query.map(|x|x.1.as_str()));
    for (file,name) in keys {
        p.word(file.unwrap_or(u32::MAX));
        p.string(name.as_ref());
    }
    p
}
impl Graph {
    fn shape_index(&self, key:Option<&(Option<u32>,String)>)->String {
        let keys=self.shapes.iter().map(|((id,name),_)|(*id,name));
        project(shape_packet(key,keys),cli_k::cli_symbol_shape_index)
    }
}
