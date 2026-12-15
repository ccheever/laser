// Borrowed component name projections. K orders the declaration IDs
// and finds both bounds of the requested name.
struct WhyLinks<'a> {
    text:Vec<u8>,
    ends:Vec<u32>,
    names:Vec<&'a str>,
    ids:Vec<u32>,
}

impl<'a> WhyLinks<'a> {
    fn new(rows:impl Iterator<Item=(&'a str,&'a str)>)->Self {
        let mut text=Vec::new();
        let mut ends=Vec::new();
        let mut names=Vec::new();
        for (key,name) in rows {
            text.extend_from_slice(key.as_bytes());
            ends.push(text.len().try_into().unwrap());
            names.push(name);
        }
        let mut ids=vec![0;names.len()];
        assert!(cli_k::cli_link_index(&text,&ends,&mut ids).unwrap());
        Self{text,ends,names,ids}
    }
    fn get(&self,key:&str)->Vec<&'a str> {
        let span=cli_k::cli_link_query(&self.text,&self.ends,&self.ids,key.as_bytes()).unwrap();
        self.ids[(span>>32) as usize..span as u32 as usize].iter()
            .map(|&id|self.names[id as usize]).collect()
    }
}
