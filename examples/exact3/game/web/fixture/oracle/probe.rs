use exact_game_core::data;
use exact_game_web::Session;
use refusal_probes::{Args,Probe,resume_live};

fn main(){
    for mode in [0,100,101,102,103,104,105] {
        let mut s=Session::new(1,1);
        s.bytes=data::encode(&Args{panic_at:mode,..Args::default()});
        s.bytes.extend(0u64.to_le_bytes());
        let mut stages=vec![s.make::<Probe>()];
        if stages.last()==Some(&0) { stages.push(s.attach(0,544.,544.,1.)); }
        if stages.last()==Some(&0) { stages.push(s.advance(1)); }
        if stages.last()==Some(&0) { stages.push(s.frame(0,1.)); }
        assert_eq!(stages.last()==Some(&0),mode==0,"{mode} {stages:?} {}",s.message);
        print!("{mode} {stages:?} {:?} ",s.message);
        let status=resume_live(&mut s);
        println!("{status} {} {:?}",s.panicked(),s.message);
    }
}
