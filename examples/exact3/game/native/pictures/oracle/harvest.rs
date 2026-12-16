extern crate exact_game_native_pictures;
mod pictures {include!(env!("TINY_PICTURE_SRC"));}
include!("schedule.rs");
fn main(){
    cases(|a,b,w,h|{
        match pictures::differs(a,b,[w,h]){
            Err(_)=>[0;10],
            Ok(None)=>[1,0,0,0,0,0,0,0,0,0],
            Ok(Some(d))=>{
                let [l,t,r,b]=d.within;
                let ([x,y],a,z)=d.first;
                [1,d.pixels as u32,d.largest.into(),l,t,r,b,y*w+x,u32::from_le_bytes(a),u32::from_le_bytes(z)]
            }
        }
    },event)
}
