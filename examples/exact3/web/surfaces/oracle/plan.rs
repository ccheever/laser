// Supply already-resolved plan facts to the unchanged private predicates.
mod plan {
    pub struct Fetch {pub headers:usize}
    pub struct Plan<'a> {
        pub fetches:Vec<Fetch>,
        pub pairs:&'a [(&'a str,&'a str)],
        pub nodes:&'a [&'a str],
    }
    impl<'a> Plan<'a> {
        pub fn fetch_parts(&self,i:usize)->impl Iterator<Item=(&'a str,&'a str)> {
            std::iter::once(self.pairs[i])
        }
    }
}
mod exact_kernel_style {pub enum PropId {SemanticTag}}
mod projection {
    pub mod props {
        pub fn literal(plan:&crate::plan::Plan<'_>,site:usize,_:crate::exact_kernel_style::PropId)->Option<String>{
            Some(plan.nodes[site].into())
        }
    }
}
fn plans(){
    let mime="application/vnd.exact.x3rs+bin";
    for pairs in [vec![],vec![("aCcEpT",mime)],vec![("A",mime),("Accept","")],vec![("accept","x"),("Accept",mime)],vec![("ACCEPT","application/vnd.exact.X3RS+bin")]] {
        for nodes in [vec![],vec!["remote-surface"],vec!["a","widget-surface"],vec!["Remote-surface","widget-surface "]]{
            let plan=plan::Plan{fetches:(0..pairs.len()).map(|headers|plan::Fetch{headers}).collect(),pairs:&pairs,nodes:&nodes};
            let mut inputs=vec![];
            for (k,v) in &pairs {inputs.extend([h(k.as_bytes()),h(v.as_bytes())]);}
            for (site,tag) in nodes.iter().enumerate(){
                inputs.push(h(tag.as_bytes()));
                let mut attrs=vec![];
                push_surface_attr(&plan,site,&mut attrs);
                if pairs.is_empty(){println!("tag\t{}\t{}",h(tag.as_bytes()),h(attrs.concat().as_bytes()));}
            }
            println!("plan\t{}\t{}\t{}",pairs.len(),inputs.join(","),u8::from(plan_uses_sdui(&plan)));
        }
    }
}
