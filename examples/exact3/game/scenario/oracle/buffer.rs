use super::*;
use exact_game_core::{Game,Identity,Input,Registration,World};
struct Counter;
impl Game for Counter {
    type Args=();
    fn registration()->Registration{Registration::new()}
    fn setup(_: &mut World,_:&()){}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
pub fn vectors(){
    let d=Scenario::new("count",Start::new(&(),5,Identity::default()))
        .step(Step::advance(3)).expect(Expect::pin(Pin::default()))
        .step(Step::advance(4)).expect(Expect::pin(Pin::default())).drive().unwrap();
    let encoded=d.encode();

    let mut buf=DriveBuffer::new(u32::try_from(encoded.len()).expect("length exceeds field width"));
    buf.input.copy_from_slice(&encoded);
    for number in [0,1,2,7,u32::MAX,0]{
        buf.history(number);
        let n=buf.run::<Counter>();
        let mut data=number.to_le_bytes().to_vec();
        data.extend(n.to_le_bytes());
        if n==u32::MAX {
            data.extend(&buf.refusal);
        }else{
            let hashes=drive_history::<Counter>(&encoded,History::ALL[number as usize]).unwrap();
            for hash in hashes {
                for x in [hash.tick.0,hash.world,hash.emitted] {data.extend(x.to_le_bytes());}
            }
            for x in &buf.pins {data.extend(x.to_le_bytes());}
        }
        vector("buffer",&data);
    }
}
