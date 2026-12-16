use exact_game_core::{data,CueKey,Tick};
use exact_game_web::Session;
use exact_game_web_fixture::{Args,Drift};
exact_game_web_sound::export!(exact_game_audio::Audio::new());
exact_game_web_sound::rollback!();
fn made()->Session {
    let mut s=Session::new(1,1);
    s.bytes=data::encode(&Args::default());
    s.bytes.extend(exact_game_drift::SEED.to_le_bytes());
    assert_eq!(s.make::<Drift>(),0);
    s
}
fn batch(x:&mut WebSound) {
    let len=sound_output_len(x);
    assert_eq!(sound_output(x),x.output.as_ptr());
    let escaped=x.output.iter().map(|v|format!("\\x{v:02x}")).collect::<String>();
    println!("\tif gwn_length(b\"{escaped}\")!={len}: return false");
}
fn main(){
    let mut seed=535u32;
    for i in 0..6 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s=made();
        let mut other=made();
        let mut missing=Session::new(1,1);
        println!("pub fn test_sound_{i}() -> bool:");
        println!("\tif gwn_admit(false)!={}: return false",!sound_new(&mut missing).is_null());
        let ptr=sound_new(&mut s);
        println!("\tif gwn_admit(true)!={}: return false",!ptr.is_null());
        let mut x=unsafe{Box::from_raw(ptr)};
        sound_sounds(&mut x);
        batch(&mut x);
        let rate=[0,1,44100,48000,seed%96000,96000][i];
        sound_open(&mut x,rate);
        println!("\tvar state: FixedArray[u64, 10]=fixed_new()");
        println!("\tif not snd_open(edit s: state.as_mut_slice(),rate: {rate}): return false");
        println!("\tif state[1]!={rate} or state[2]!=1: return false");
        println!("\tvar counts: FixedArray[u64, 6]=fixed_new()");
        for op in 0..5 {
            if op==1 {println!("\t// hold {}",sound_hold(&mut s)); s.advance(1);}
            if op==2 {println!("\t// rewind {}",sound_rewind(&mut s));}
            if op==3 {println!("\t// confirm {}",sound_confirm(&mut s));}
            if op==4 {sound_close(&mut x);}
            let shell=if op==2 {&mut other} else {&mut s};
            let code=sound_take(&mut x,shell);
            println!("\t// {op} {:?} {:?}",shell.code,shell.message);
            println!("\tif gwn_take(completed: 0,status: 0)!=3 or gwn_take(completed: 1,status: 0)!=4: return false");
            println!("\tif gwn_take(completed: 2,status: {code})!={code}: return false");
            batch(&mut x);
            for (j,v) in x.counts.iter().enumerate(){println!("\tcounts[{j}]={v}");}
            for j in (0..=6).chain([u32::MAX,seed]){
                println!("\tif gwn_count(counts: counts.as_slice(),i: {j})!={}: return false",sound_count(&x,j));
            }
        }
        println!("\tif not snd_close(edit s: state.as_mut_slice()) or state[1]!=0 or state[5]!=0: return false");
        for n in 0..i {x.ledger.push(CueKey{tick:Tick(n as u64),kind:7,source:None,n:n as u32});}
        let keys=sound_keys(&mut x);
        assert_eq!(keys,x.ledger.words().as_ptr());
        println!("\tif gwn_words({i})!={}: return false",sound_keys_len(&x));
        println!("\treturn gwn_hold()==1 and gwn_rewind()==2 and gwn_confirm()==3");
    }

    println!("pub fn test_gwn_width_sound() -> bool:");
    for n in [0u64,1,858993459,858993460,4294967295,4294967296,u64::MAX] {
        let len=n as u32;
        let wrapped=len.wrapping_mul(5);
        let checked=len.checked_mul(5).map(u64::from).unwrap_or(1u64<<32);
        println!("\tif gwn_abi_len({n})!={len}: return false");
        println!("\tif gwn_ledger(length: {n},checked: false)!={wrapped}: return false");
        println!("\tif gwn_ledger(length: {n},checked: true)!={checked}: return false");
    }
    println!("\treturn true");
}
