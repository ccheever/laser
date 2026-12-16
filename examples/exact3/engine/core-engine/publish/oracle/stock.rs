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

// Ask the stock comparison to encode one changed item. No application
// occurs here, so nonfinite fields can reach the comparison unaltered.
#[test]
fn geometry_bits(){
    let mut seed=0x4ab47211u32;
    let mut records=String::new();
    for axis in 0..4 {
        for i in 0..24 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let bits=[0,0x80000000,0x7f800000,0xff800000,0x7fc01234,1,0x80000001,0x3f800000];
            let a=if i<16 { bits[i%8] } else {seed};
            let b=if i<8 || i>=16 && i%2==0 {a} else if i<16 {bits[(i+1)%8]} else {seed^0x12345};
            let make=|x| {
                let mut v=[0f32;4];
                v[axis]=f32::from_bits(x);
                let n=Node::new(1,1,0,0,v[0],v[1],v[2],v[3]);
                Tables{roots:vec![1],items:vec![Item{node:n,children:vec![]}],..Default::default()}
            };
            let delta=publisher::Publisher::compared(Default::default(),&make(a),&make(b)).unwrap();
            let result=delta.map(|r|{
                assert_eq!(r.nodes.len(),1);
                let n=r.nodes[0];
                [n.x,n.y,n.width,n.height][axis].to_bits() as u64
            }).unwrap_or(u64::MAX);
            records.push_str(&format!("{axis} {a} {b} {result}\n"));
        }
    }
    let path=std::path::PathBuf::from(std::env::var_os("CE_TRACE").unwrap());
    std::fs::write(path.with_extension("geometry"),records).unwrap();
}

#[test]
fn repeated_receipt_does_not_consume_the_next_flight(){
    let mut p=publisher::Publisher::new(7,1).unwrap();
    p.set_generation(9);
    p.set_generation(0);
    let first=p.make(None,&Tables::default()).unwrap().unwrap().header;
    assert_eq!(first.generation,9);
    let ack=Acknowledgement::new(7,first.revision,9);
    p.acknowledge(&ack).unwrap();
    p.acknowledge(&ack).unwrap();
    let second=p.empty_delta(&[]).unwrap().header;
    p.acknowledge(&ack).unwrap();
    assert!(!p.based());
    p.acknowledge(&Acknowledgement::new(7,second.revision,9)).unwrap();
    p.refused();
    assert!(!p.based());
    assert!(p.empty_delta(&[]).is_err());
}

#[test]
fn zero_sign_alone_is_not_a_scene_change(){
    let mut a=Tables{roots:vec![1],items:vec![item(1,1,&[])],..Default::default()};
    let mut b=a.clone();
    b.items[0].node.x=-0.0;
    assert!(publisher::Publisher::compared(Default::default(),&a,&b).unwrap().is_none());
    a.items[0].node.x=f32::from_bits(1);
    assert!(publisher::Publisher::compared(Default::default(),&a,&b).unwrap().is_some());
}

#[cfg(feature="development")]
#[test]
fn input_stamp_lifetime(){
    let mut p=publisher::Publisher::new(7,1).unwrap();
    assert_eq!(p.canonical_stamp(),(false,false,false));
    p.mark_input_stamp();
    assert_eq!(p.canonical_stamp(),(false,false,true));
    p.forget_input_stamp();
    assert_eq!(p.canonical_stamp(),(false,false,false));
}
