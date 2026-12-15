fn main(){
    for (which,red,page) in [(false,true,background()),(true,true,sheet(true)),(true,false,sheet(false))]{
        print!("atlas {which} {red} ");
        for b in page{print!("{b:02x}")}
        println!();
    }
    for check in [None,Some(())]{
        for checked in 0..4{
            for edits in 0..4{
                for resized in [false,true]{
                    println!("verify {} {resized} {checked} {edits} {}",check.is_some(),verify(check,checked,edits,resized));
                }
            }
        }
    }
}
