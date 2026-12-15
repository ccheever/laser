// Reproduce any failure from the iteration and PRNG state printed below.
use exact_game_music::*;
#[allow(dead_code)]
mod k {include!(env!("K_BINDINGS"));}
fn next(s:&mut u64)->u32 {
    *s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*s>>32) as u32
}
fn main(){
    let mut s=0xa358_5711_65c4_dbad;
    let mut counts=[0usize;4];
    let mut block=[0;1032];
    let mut bytes=[0;48];
    let mut a=[0f32;2048];
    let mut b=a;
    for i in 0..1_000_000_u32 {
        let state=s;
        let t=next(&mut s);
        let mut total=u64::from(next(&mut s))+1;
        let mut start=0;
        let mut end=total;
        let ch=1+(t&1) as u16;
        let mut channels=ch;
        let mut rate=next(&mut s)|1;
        let mut bar=next(&mut s)|1;
        let mut len=40+(i as usize%9);
        bytes[..4].copy_from_slice(b"EXM1");
        bytes[6..8].copy_from_slice(&(t as u16).to_le_bytes());
        match t%16 {
            0=>len=(t as usize>>8)%40,
            1=>bytes[(i%4) as usize]=(t>>16) as u8,
            2=>channels=(t>>8) as u16,
            3=>rate=0, 4=>bar=0, 5=>total=0, 6=>start=end, 7=>end+=1,
            8=>{total=u64::from(u32::MAX)*1024+u64::from(i&1);end=total;},
            9=>{total=u64::MAX;end=total;},10=>{channels=0;rate=0;bar=0;end=0;},
            11=>{rate=0;bar=0;start=end;},12=>{start=u64::from(t);end=u64::from(next(&mut s));},
            _=>start=u64::from(next(&mut s))%end,
        }
        bytes[4..6].copy_from_slice(&channels.to_le_bytes());
        bytes[8..12].copy_from_slice(&rate.to_le_bytes());
        bytes[12..20].copy_from_slice(&total.to_le_bytes());
        bytes[20..28].copy_from_slice(&start.to_le_bytes());
        bytes[28..36].copy_from_slice(&end.to_le_bytes());
        bytes[36..40].copy_from_slice(&bar.to_le_bytes());
        let data=&bytes[..len];
        let h=k::game_music_parse(data).unwrap();
        let got=match h.error {
            0=>Ok(Exm1Header{channels:u16::try_from(h.channels).unwrap(),sample_rate:h.rate,frames_per_bar:h.bar,total_frames:h.total,loop_start_frame:h.start,loop_end_frame:h.end,block_count:h.blocks}),
            1=>Err(BlockError::Truncated),2=>Err(BlockError::BadMagic),
            3=>Err(BlockError::InvalidChannels(u16::try_from(h.channels).unwrap())),4=>Err(BlockError::InvalidRate),
            5=>Err(BlockError::InvalidBarFrames),6=>Err(BlockError::InvalidLoop{start:h.start,end:h.end,total:h.total}),
            c=>panic!("unexpected {c}: {data:?}"),
        };
        assert_eq!(parse_exm1_header(data),got,"header {i} state {state:x} input {data:?}");
        counts[usize::from(got.is_err())]+=1;
        let width=if ch==1 {516} else {1031};
        let frames=match i%16 {0=>0,1=>1024,2=>1023,_=>next(&mut s)%33};
        let index=if i%17==0 {u32::MAX} else {i%3};
        let hdr=Exm1Header{channels:ch,sample_rate:48000,total_frames:u64::from(index)*1024+u64::from(frames),loop_start_frame:0,loop_end_frame:1024,frames_per_bar:100,block_count:3};
        let mut n=width;
        let mut dst=(frames as usize)*2;
        for c in block.chunks_exact_mut(4).take(2+frames as usize/4) { c.copy_from_slice(&next(&mut s).to_le_bytes()); }
        block[2]%=89;block[6]%=89;
        match (t>>5)%10 {
            0=>n-=1,1=>n+=1,2=>n=(i as usize)%width,3=>dst=dst.saturating_sub(1),
            4=>block[2]=i as u8,5=>block[6]=i as u8,6=>{block[2]=88;block[6]=88;},_=>()
        }
        let src=&block[..n];
        a[..dst].fill(2.);b[..dst].fill(2.);
        let reference=decode_exm1_block(&hdr,index,src,&mut a[..dst]);
        let code=k::game_music_decode(src,&mut b[..dst],ch.into(),frames).unwrap();
        let result=match code {
            0=>Ok(frames as usize),1=>Err(BlockError::Truncated),2=>Err(BlockError::BufferTooSmall),
            256..=511=>Err(BlockError::CorruptStepIndex(u8::try_from(code-256).unwrap())),
            _=>panic!("unexpected {code} at {i} state {state:x}"),
        };
        if reference!=result || !a[..dst].iter().zip(&b[..dst]).all(|(x,y)|x.to_bits()==y.to_bits()) {
            panic!("decode {i} state {state:x} header {hdr:?} index {index} dst {dst} input {src:?}, Rust {reference:?}, K {result:?}");
        }
        counts[2+usize::from(result.is_err())]+=1;
    }
    for (name,pair) in ["parse_exm1_header","decode_exm1_block"].into_iter().zip(counts.chunks_exact(2)) {
        assert!(pair[0]>0 && pair[1]>0);
        println!("{name} {} inputs, {} successes, {} refusals",pair[0]+pair[1],pair[0],pair[1]);
    }
}
