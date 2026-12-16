use exact_game_core::Owner;
use std::cmp::Ordering;
use std::rc::Rc;

fn main(){
    let ordered=|name:&str,n:u32|{
        [(name.len() as u32).to_le_bytes().as_slice(),name.as_bytes(),&n.to_le_bytes()].concat()
    };
    let mut keys=vec![
        vec![],vec![0],vec![0,255],vec![255],vec![0],vec![0,255,1],vec![255;22],vec![255;23],
        ordered("sky",0),ordered("sky",1),ordered("sky",256),ordered("sky",u32::MAX),
        ordered("sky",1),ordered("sk",1),ordered("sky",1),vec![255;4],
    ];
    keys[14].extend([0,5]);
    let owners=keys.iter().enumerate().map(|(i,k)|{
        let scope=match i {3=>(1,0),7=>(0,u32::MAX),15=>(u32::MAX,0),_=>(0,7)};
        for word in [((scope.0 as u64)<<32)|scope.1 as u64,k.len() as u64,1+(i%7) as u64] {eprintln!("{word}");}
        for j in 0..24 {eprintln!("{}",k.get(j).copied().unwrap_or_default());}
        Owner::Instance{scope,key:Rc::from(k.as_slice())}
    }).collect::<Vec<_>>();
    for left in &owners {
        for right in &owners {
            println!("{}",match left.cmp(right){Ordering::Less=>1,Ordering::Equal=>2,Ordering::Greater=>3});
        }
    }
    for (owner,k) in owners.iter().zip(&keys) {
        println!("{}",k.iter().fold(0u64,|h,&v| h.wrapping_mul(65599).wrapping_add(v as u64)));
        println!("{}",owner.ordered_ordinal("sky").map_or(u64::MAX,u64::from));
    }
}
