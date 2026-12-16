use exact_game_web::Session;
use exact_game_web_sounding::{Args,Sounding};

fn new(ready:bool)->Session{
    let mut s=Session::new(1,1);
    if ready {
        s.bytes=exact_game_core::data::encode(&Args{bodies:64,..Default::default()});
        s.bytes.extend(exact_game_drift::SEED.to_le_bytes());
        assert_eq!(s.make::<Sounding>(),0,"{}",s.message);
    }
    s
}

// The original examples are included as modules by the launcher.
fn main(){
    let mut compared=0;
    for ready in [false,true] {
        for kind in [1,2] {
            let mut original=new(ready);
            let mut staged=new(ready);
            let exports=k::sounding_exports(kind).unwrap();
            assert_eq!(exports,if kind==1 {5} else {7});
            for call in [0,2,1,2,3,1,3,0] {
                if kind==1 && call!=0 {continue;}
                let expected=match (kind,call) {
                    (1,0)=>kept::resume_live(&mut original),
                    (2,0)=>rollback::resume_live(&mut original),
                    (2,1)=>rollback::sound_hold(&mut original),
                    (2,2)=>rollback::sound_rewind(&mut original),
                    (2,3)=>rollback::sound_confirm(&mut original),
                    _=>unreachable!(),
                };
                let actual=if call==0 {
                    assert_eq!(exports&1,1);
                    assert_eq!(page::sounding_resume(kind,0,false,false).unwrap(),3);
                    let completion=staged.shared().resume_live();
                    let failed=completion.is_err();
                    let poisoned=staged.shared().poisoned();
                    assert_eq!(page::sounding_resume(kind,1,failed,poisoned).unwrap(),4);
                    let host=staged.done(completion);
                    let result=page::sounding_resume(kind,2,failed,poisoned).unwrap();
                    assert_eq!(host,result);
                    result
                } else {
                    assert_ne!(exports&2,0);
                    let op=match call {
                        1=>sound::gwn_hold().unwrap(),
                        2=>sound::gwn_rewind().unwrap(),
                        3=>sound::gwn_confirm().unwrap(),
                        _=>unreachable!()
                    };
                    assert_eq!(op,call);
                    match op {
                        1=>staged.hold(),
                        2=>staged.rewind(),
                        3=>staged.confirm(),
                        _=>unreachable!(),
                    }
                };
                assert_eq!(actual,expected);
                assert_eq!(staged.message_bytes(),original.message_bytes());
                compared+=1;
            }
        }
    }
    println!("{compared}");
}
