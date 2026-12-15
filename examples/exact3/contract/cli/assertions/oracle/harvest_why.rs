use contract_syntax::{Node,Stmt};
use std::collections::{BTreeMap,BTreeSet};
include!("edges.rs");

fn why_vectors() {
    for s in [include_str!("preview.contract"),r#"component App:
  state n = 1
  derive z = twice + 1
  derive twice = n + n
  derive both = z + twice
  resource results = load(both) as shape number when n > 0
  derive x = y + n
  derive y = x
  provide:
    copy = results
  view:
    column:
      text(z)
      text(twice)
"#] {
        let f=contract_syntax::parse(s).unwrap();
        let c=f.components.iter().find(|c| c.name=="Root" || c.name=="App").unwrap();
        let injectors=BTreeMap::from([("copy".into(),vec!["Child".into(),"Á".into(),"Child".into()])]);
        for target in ["n","count","twice","x","y","results","copy","doubled","unknown"] {
            let edges=reader_edges(c,target,&injectors);
            let mut answer=Vec::new();
            for name in component_blast_radius(c,target,&injectors) {
                answer.extend_from_slice(name.as_bytes());
                answer.push(0);
            }
            println!("blast\t{}\t{}\t{}\t{}",hex(c.name.as_bytes()),hex(target.as_bytes()),hex(&edges),hex(&answer));
        }
    }
}
