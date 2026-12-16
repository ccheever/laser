use std::{hint::black_box,time::Instant};
fn time(mut query:impl FnMut()->bool, expected:bool)->u128{
    let start=Instant::now();
    let mut hits=0;
    for _ in 0..50_000 {hits+=usize::from(black_box(query()));}
    assert_eq!(hits,if expected {50_000} else {0});
    start.elapsed().as_nanos()
}

fn main(){
    for position in [Some(0),Some(255),None] {
        let mut plan=Plan{nodes:vec![],bindings:vec![]};
        let (mut nodes,mut kinds,mut ids)=(vec![],vec![],vec![]);
        for site in 0..64 {
            let mut node=Node{node_type:4,bindings:vec![]};
            for i in site*4..site*4+4 {
                let id=if Some(i)==position {37} else {36};
                node.bindings.push(i);
                plan.bindings.push(Binding{kind:BindingKind::Prop,id});
                nodes.push(node.node_type);
                kinds.push(BindingKind::Prop as u8);
                ids.push(u32::from(id));
            }
            plan.nodes.push(node);
        }
        let rust=||has_virtualized_list(black_box(&plan));
        let mixed=||adapted(black_box(&plan));
        let loan=||transaction_k::web_transaction_virtualized(black_box(&nodes),
            black_box(&kinds),black_box(&ids)).unwrap();
        let expected=position.is_some();
        time(rust,expected);
        time(mixed,expected);
        time(loan,expected);
        println!("hit {position:?} 50000 queries 64 nodes 256 bindings column capacity {} bytes",
                 nodes.capacity()+kinds.capacity()+4*ids.capacity());
        println!("first rust_ns adapted_ns noise_rust_ns borrowed_ns");
        for i in 0..8 {
            let (first,a,b)=if i%2==0 {("rust",time(rust,expected),time(mixed,expected))}
            else {let b=time(mixed,expected);("adapted",time(rust,expected),b)};
            println!("{first} {a} {b} {} {}",time(rust,expected),time(loan,expected));
        }
    }
}
