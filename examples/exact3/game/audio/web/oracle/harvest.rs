use exact_game_audio::Audio;
use exact_game_core::{CueKey,Tick};
#[cfg(plain)]
exact_game_audio_web::exports!(open_plain);
#[cfg(not(plain))]
exact_game_audio_web::exports!(open);

fn main() {
    let kind=if cfg!(plain) {"plain"} else {"mixer"};
    let mut seed=71u32;
    for i in 0..6 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=[0,1,u32::MAX,2,seed,seed][i];
        let mut p=unsafe{ Box::from_raw(player_new(48000,60,i as u32,bits)) };
        println!("pub fn test_{kind}_{i}() -> bool:");
        println!("\tif gaw_{kind}()!={}: return false",if cfg!(plain) {2} else {1});
        println!("\tif gaw_held({bits})!={}: return false",p.held);
        player_clock(&mut p,!bits);
        player_pause(&mut p,bits);
        println!("\tif gaw_held({})!={} or gaw_pause({bits})!={}: return false",!bits,p.held,p.paused);
        let level=[0,999,1000,1001,u16::MAX,seed as u16][i];
        let failed=player_volume(&mut p,level);
        println!("\t// volume {level}");
        println!("\tif gaw_volume({})!={failed}: return false",failed!=0);
        println!("\tvar buf: FixedArray[u8, 8]=fixed_new()");
        for n in [4,4,2,8,0] {
            let old=p.input.len();
            for j in 0..8 {
                if j<old {p.input[j]=j as u8+1;}
                println!("\tbuf[{j}]={}",j+1);
            }
            let ptr=player_input(&mut p,n);
            assert_eq!(ptr,p.input.as_mut_ptr());
            println!("\tif gaw_resize(old: {old},edit bytes: buf.as_mut_slice().take_mut({n}))!={}: return false",p.input.len());
            for (j,byte) in p.input.iter().enumerate(){
                println!("\tif buf[{j}]!={byte}: return false");
            }
        }
        if i%2==0 {p.input=Audio::new().encode();}
        let opened=player_open(&mut p);
        p.input.clear();
        let pushed=player_push(&mut p,seed as u64);
        assert_eq!(player_render(&mut p,8),p.output.as_ptr());
        println!("\t// open {opened}, push {pushed}, render {:?}",p.output);
        let size=player_message_len(&p);
        assert_eq!(player_message(&p),p.receipt.bytes.as_ptr());
        println!("\tif gaw_length(b\"{}\")!={size}: return false",p.receipt.bytes.iter().map(|x|format!("\\x{x:02x}")).collect::<String>());
        println!("\tvar counts: FixedArray[u64, 34]=fixed_new()");
        for (j,x) in p.all().iter().enumerate(){println!("\tcounts[{j}]={x}");}
        for j in (0..=34).chain([u32::MAX,seed]){
            println!("\tif gaw_count(counts: counts.as_slice(),which: {j})!={}: return false",player_count(&p,j));
        }
        for n in 0..i { p.ledger.push(CueKey{tick:Tick(n as u64),kind:7,source:None,n:n as u32}); }
        let keys=player_keys(&mut p);
        assert_eq!(keys,p.ledger.words().as_ptr());
        println!("\tif gaw_words({i})!={}: return false",player_keys_len(&p));
        println!("\treturn true");
    }

    println!("pub fn test_gaw_width_{kind}() -> bool:");
    for n in [0u64,1,858993459,858993460,4294967295,4294967296,u64::MAX] {
        let len=n as u32;
        let wrapped=len.wrapping_mul(5);
        let checked=len.checked_mul(5).map(u64::from).unwrap_or(1u64<<32);
        println!("\tif gaw_abi_len({n})!={len}: return false");
        println!("\tif gaw_ledger(length: {n},checked: false)!={wrapped}: return false");
        println!("\tif gaw_ledger(length: {n},checked: true)!={checked}: return false");
    }
    println!("\treturn true");
}
