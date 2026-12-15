// Additional test binary in the scratch tree. The entire publisher module,
// including its own tests, is compiled from the pinned source.
extern crate alloc;
extern crate exact_core_engine;
#[path = "../src/publisher.rs"]
mod publisher;
use exact_scene::{Acknowledgement, Tables, Item, Node, Sides, Entry, Table, Removal};

fn item(node:u32,generation:u32,children:&[u32])->Item {
    Item {node:Node::new(node,generation,0,0,0.,0.,10.,10.),children:children.to_vec()}
}

#[test]
fn capture() {
    let mut p=publisher::Publisher::new(1,1).unwrap().fold_behind();
    let mut sides=Sides::default();
    sides.entries.insert(7,(Entry::new(7,0,0,0,0,1,0,0),"/7".into()));
    let initial=Tables {roots:vec![1],items:vec![item(1,1,&[2]),item(2,1,&[])],sides};
    let mut log=String::new();
    let whole=p.make(None,&initial).unwrap().unwrap();
    let mut revision=whole.header.revision;
    p.acknowledge(&Acknowledgement::new(1,revision,1)).unwrap();
    let mut delta=|p:&mut publisher::Publisher,items:Vec<Item>,entries:&[u64],gone:&[(u64,Table)]| {
        let mut rows=Sides::default();
        for &v in entries {
            rows.entries.insert(v,(Entry::new(v,0,0,0,0,1,0,0),format!("/{v}")));
        }
        if items.is_empty() && entries.is_empty() && gone.is_empty() {
            rows.labels.insert(2,(Default::default(),"a name".into()));
        }
        let change=publisher::Change {items:items.iter().collect(),rows,
            removals:gone.iter().map(|&(k,t)|Removal::new(k,t as u32)).collect(),replaces:vec![]};
        let r=p.change(&[1],change).unwrap().unwrap();
        revision=r.header.revision;
        p.acknowledge(&Acknowledgement::new(1,revision,1)).unwrap();
        log.push_str(&format!("{} {} {} {} {} {} {} {}\n",r.header.base,revision,
            r.header.tables,r.header.roots,r.nodes.len(),r.children.len(),r.utf8.len(),r.removals.len()));
    };
    delta(&mut p,vec![item(1,1,&[2,3]),item(3,1,&[])],&[8],&[]);
    delta(&mut p,vec![],&[],&[]);
    delta(&mut p,vec![item(1,1,&[2])],&[],&[(3|1<<32,Table::Node),(8,Table::Entry)]);
    assert_eq!(p.snapshot().tables(),initial);
    delta(&mut p,vec![item(2,1,&[])],&[],&[]);
    delta(&mut p,vec![item(1,1,&[])],&[],&[(2|1<<32,Table::Node)]);
    assert_eq!(p.snapshot().tables().items.len(),1);
    delta(&mut p,vec![item(1,1,&[4]),item(4,1,&[])],&[],&[]);
    assert_eq!(p.snapshot().tables().items.len(),2);
    delta(&mut p,vec![item(4,2,&[])],&[9],&[(4|1<<32,Table::Node),(7,Table::Entry)]);
    delta(&mut p,vec![item(4,2,&[])],&[],&[]);
    assert_eq!(p.snapshot().tables().items[1].node.generation,2);
    std::fs::write(std::env::var_os("CE_TRACE").unwrap(),log).unwrap();
}
