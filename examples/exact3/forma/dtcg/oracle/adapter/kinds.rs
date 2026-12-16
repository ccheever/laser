// Each colour request goes to the same checker as a standalone literal.
// The native adapter only transports replies. K chooses the candidate,
// including whether to try a hex fallback.
fn converted(ty:&str,v:&Value,colour:bool)->Option<Result<String,String>>{
    let mut tape=0u32.to_le_bytes().to_vec();
    super::json_wire(v,&mut tape);
    let mut answers=Vec::new();
    let mut room=tape.len().max(256);
    loop{
        let mut out=vec![0;room];
        let n=laser_forma::forma_dtcg_value(
            &tape,ty.as_bytes(),&answers,colour,&mut vec![0;room/4],
            &mut vec![0;room],&mut out,
        ).unwrap();
        if n==u32::MAX{
            room=room.checked_mul(2).unwrap();
            continue
        }
        let text=std::str::from_utf8(&out[4..n as usize]).unwrap();
        match super::word(&out,0){
            0=>return Some(Ok(text.to_owned())),
            1=>return Some(Err(text.to_owned())),
            2=>match colour_literal(text){
                None=>super::u(&mut answers,0),
                Some(answer)=>{
                    super::u(&mut answers,1+u32::try_from(answer.len()).unwrap());
                    answers.extend(answer.as_bytes());
                }
            }
            3=>return None,
            _=>unreachable!("bad DTCG reply"),
        }
    }
}

pub(super) fn text(ty:&str,v:&Value)->Result<String,String>{
    converted(ty,v,false).unwrap()
}

pub(crate) fn colour(value:&Value)->Option<String>{
    converted("color",value,true).map(Result::unwrap)
}
