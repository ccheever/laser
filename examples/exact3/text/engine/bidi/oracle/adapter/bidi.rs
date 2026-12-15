const TE_CLASSES: [C;23]=[AL,AN,B,BN,CS,EN,ES,ET,FSI,L,LRE,LRI,LRO,NSM,ON,PDF,PDI,R,RLE,RLI,RLO,S,WS];
fn isolate(c:C)->bool { engine_k::te_bidi_isolate(c as u32).unwrap() }
fn removed(c:C)->bool { engine_k::te_bidi_removed(c as u32).unwrap() }
fn direction(level:u8)->C { TE_CLASSES[engine_k::te_bidi_direction(level as u32).unwrap() as usize] }
pub fn controls(mode: UnicodeBidi, dir: Direction) -> (&'static str, &'static str) {
    fn decode(value:u32)->&'static str {
        match value {
            0=>"",0x2068=>"\u{2068}",0x2069=>"\u{2069}",0x202b=>"\u{202b}",0x202a=>"\u{202a}",
            0x202c=>"\u{202c}",0x2067=>"\u{2067}",0x2066=>"\u{2066}",0x202e=>"\u{202e}",
            0x202d=>"\u{202d}",0x202e2068=>"\u{2068}\u{202e}",0x202d2068=>"\u{2068}\u{202d}",
            0x2069202c=>"\u{202c}\u{2069}", _=>panic!("bad control pair"),
        }
    }
    let p=engine_k::te_controls(mode as u32,dir as u32).unwrap();
    (decode(p as u32),decode((p>>32) as u32))
}
