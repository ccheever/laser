// The syntax ABI supplies strings. K interns their spellings as the
// first matching ordinal in the sorted byte index.
struct WhyLinks<'a> {
    components:&'a [Component],
    text:Vec<u8>,
    ends:Vec<u32>,
    ids:Vec<u32>,
    names:Vec<u32>,
    component_ends:Vec<u32>,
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
        let names=ends.iter().map(|&end| {
            let key=&text[start..end as usize];
            start=end as usize;
            (cli_k::cli_link_query(&text,&ends,&ids,key).unwrap()>>32) as u32
        }).collect();
        Self{components,text,ends,ids,names,component_ends}
    }

    fn get(&self,mode:u32,key:&str)->Vec<&'a str> {
        let span=cli_k::cli_link_query(&self.text,&self.ends,&self.ids,key.as_bytes()).unwrap();
        let mut dst=vec![0;self.names.len()+1];
        assert!(cli_k::cli_component_links(mode,span,&self.names,&self.component_ends,&mut dst).unwrap());
        dst[1..][..dst[0] as usize].iter().map(|&i|self.components[i as usize].name.as_str()).collect()
    }
}
