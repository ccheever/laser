// The syntax ABI supplies strings. K interns their spellings as the
// first matching ordinal in the sorted byte index.
struct WhyLinks<'a> {
    components:&'a [Component],
    text:Vec<u8>,
    ends:Vec<u32>,
    ids:Vec<u32>,
    ordered:Vec<u32>,
}
impl<'a> WhyLinks<'a> {
    fn new(components:&'a [Component],providers:bool)->Self {
        let mut text=Vec::new();
        let mut ends=Vec::new();
        let mut component_ends=Vec::new();
        for c in components {
            let mut lend=|key:&str| {
                text.extend_from_slice(key.as_bytes());
                ends.push(u32::try_from(text.len()).unwrap());
            };
            if providers {for p in &c.provides {lend(&p.name);}}
            else {for p in &c.injects {lend(&p.name);}}
            component_ends.push(ends.len().try_into().unwrap());
        }
        let mut ids=vec![0;ends.len()];
        assert!(cli_k::cli_link_index(&text,&ends,&mut ids).unwrap());
        let mut start=0;
        let names:Vec<_>=ends.iter().map(|&end| {
            let key=&text[start..end as usize];
            start=end as usize;
            (cli_k::cli_link_query(&text,&ends,&ids,key).unwrap()>>32) as u32
        }).collect();
        // K freezes all component chains once per side. Both injectedBy
        // and blast propagation borrow the same immutable output.
        let mut ordered=vec![0;names.len()];
        assert!(cli_k::cli_component_links(u32::from(!providers),&names,&component_ends,&mut ordered).unwrap());
        Self{components,text,ends,ids,ordered}
    }

    fn get(&self,key:&str)->Vec<&'a str> {
        let span=cli_k::cli_link_query(&self.text,&self.ends,&self.ids,key.as_bytes()).unwrap();
        self.ordered[(span>>32) as usize..span as u32 as usize].iter().map(|&i|self.components[i as usize].name.as_str()).collect()
    }
}
