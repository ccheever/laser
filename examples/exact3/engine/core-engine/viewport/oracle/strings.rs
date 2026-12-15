include!("matches.rs");

// Includes every byte, malformed UTF-8, removed separators, prefix and
// suffix edits, repeated soft hyphens and exact literal hits.
fn strings(){
    use std::borrow::Cow;
    use LayoutRefusalKey::*;
    let keys=[GridTrackLimit,WritingMode,PositionedBlockAlignment,UnlinkedFlex,UnlinkedGrid,UnlinkedInline,
              UnlinkedColumns,UnlinkedSolver,Space,Fragmentation,Length,Leaf,Node,FontRange];
    let mut atoms=vec!["","resizes-content","resizes-visual","overlays-content","on-drag",
        "interactive","on-drag-with-accessory","interactive-with-accessory",
        "\u{ad}","\u{34f}","😀","\r\n","\0","-","\u{ad}\u{ad}"];
    atoms.extend(keys.map(|key|key.key()));
    let mut seed=0x9beeaa5du32;
    let mut count=0u32;
    let mut invalid=0u32;
    let mut bytes=Vec::new();
    let mut dst=[0;1024];
    for i in 0u32..1_000_000 {
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
        bytes.clear();
        let base=atoms[next()%atoms.len()].as_bytes();
        bytes.extend_from_slice(base);
        match i%8 {
            0=>bytes.push(i.wrapping_div(8) as u8),
            1=>bytes.truncate(next()%(1+base.len())),
            2=>bytes.insert(next()%(1+base.len()),next() as u8),
            3|4=>for _ in 0..next()%16 {
                bytes.extend_from_slice(atoms[next()%atoms.len()].as_bytes());
            },
            5=>for _ in 0..next()%96 {bytes.push((next()>>16) as u8)},
            6 if !bytes.is_empty()=>{
                let at=next()%bytes.len();
                bytes[at]^=1+(next()%255) as u8;
            },
            _=>{}
        }
        let h=next()%3;
        let s=std::str::from_utf8(&bytes).ok();
        let key=s.and_then(LayoutRefusalKey::named);
        let tag=key.map_or((next()%16) as u32,|k|k as u32);
        let fix=ce_layout_refusal(tag,&bytes).unwrap();
        if let Some(key)=key {
            assert_eq!(key.fix(),[Node,GridTrackLimit,FontRange][fix as usize].fix(),"{i} {bytes:?}");
        }else{assert_eq!(fix,34,"{i} {bytes:?}");}
        let policy=ce_keyboard_policy(&bytes).unwrap();
        let dismissal=ce_viewport_dismissal(&bytes).unwrap();
        assert_eq!(policy,s.and_then(original_policy).map_or(3,|p|p as u32),"{i} {bytes:?}");
        assert_eq!(dismissal,s.map_or(0,original_dismissal),"{i} {bytes:?}");
        let got=ce_viewport_shown(h as u32,&bytes,&mut dst).unwrap();
        if let Some(text)=s {
            let expected=exact_schema::Hyphens::ALL[h].shown(Cow::Borrowed(text));
            assert_eq!(got,matches!(expected,Cow::Owned(_)) as u32,"{i} {bytes:?}");
            let answer=if got==0 {bytes.as_slice()}else{&dst[..bytes.len()]};
            assert_eq!(answer,expected.as_bytes(),"{i} {bytes:?}");
        }else{
            invalid+=1;
            assert_eq!(got,u32::MAX,"{i} {bytes:?}");
        }
        count+=1;
    }
    println!("{count} {invalid}");
}
