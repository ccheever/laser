// Only associated constants cross this compile-time bridge.
include!(concat!(env!("W"), "/abi/post.rs"));
fn main(){
    for id in 0..9 {
        let code=gp_effect(id).unwrap();
        print!("effect {id} {code}");
        for field in 0..(code&15){print!(" {}",gp_field(id,field).unwrap());}
        println!();
        let mut row=[0;10];
        for i in 0.. {
            if !gp_step(id,i,0,&mut row).unwrap(){break}
            for j in 0..3{
                assert!(gp_step(id,i,j,&mut row).unwrap());
                print!("step {id} {i} {j}");
                for v in row {print!(" {v}");}
                println!();
            }
        }
    }
}
