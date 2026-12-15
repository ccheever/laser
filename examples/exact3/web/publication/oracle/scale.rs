// The original private bundle helper and serde_json come from the same
// inputs as modules.rs. Compare whole modules, including both stylesheets.
mod k {
    include!(env!("BINDINGS"));
}
include!(env!("PRIVATE_TAG"));

mod decisions {
    #[derive(Clone,Copy)]
    enum ColdEntries { Automatic, Full, CompareDeferred }
    include!(env!("PRIVATE_POLICY"));

    pub fn run() {
        for mask in 0..1u32<<17 {
            let f=|i| mask & (1u32<<i) != 0u32;
            for cold in 0..3 {
                let got=super::k::web_publication_regions(cold,f(0),f(1),f(2),f(3),
                    f(4),f(5),f(6),f(7),f(8),f(9),f(10),f(11),f(12),f(13),f(14),f(15),f(16)).unwrap();
                assert_eq!(got,regions(cold as usize,mask),"cold={cold} mask={mask}");
            }
        }
    }
}
fn main() {
    decisions::run();
    let mut seed=1212002u32;
    let mut next=|n:usize| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize%n
    };
    let atoms=["", "x", "z-9", "x-hello", "font-face", "z-.", "É", "🌉", "\0", "\t", "\x7f",
        "\u{301}", "\u{200b}", "\r\n", "\"", "\\", "\n", "a-", "body{}", "?q", ":root", "html,body",
        "@media (min-width:", "document.activeElement", "document.currentScript", "scrollTo(", "new ResizeObserver("];
    let mut dst=vec![0;32768];
    let mut count=0u32;
    for i in 0..1_000_000 {
        let mut text=String::new();
        for _ in 0..next(6) {text.push_str(atoms[next(atoms.len())]);}
        text.push(char::from(next(256) as u8));
        let present=i%8!=0;
        let tag=if present {text.as_str()} else {""};
        let usage=if present && !valid_custom_element_tag(tag) {
            format!("--element {tag:?} must be a valid custom element name containing `-`")
        } else { String::new() };
        let n=k::web_publication_embed_usage(false,present,tag.as_bytes(),&mut dst).unwrap();
        assert_eq!(n,usage.len() as i64,"case {i} {tag:?}");
        assert_eq!(&dst[..n as usize],usage.as_bytes(),"case {i} {tag:?}");
        let errors=[1,0,1];
        let ids=[atoms[next(atoms.len())],atoms[next(atoms.len())],&text];
        let mut groups=std::collections::BTreeMap::new();
        let mut names=Vec::new();
        let ends=ids.map(|s| {
            *groups.entry(s).or_insert(0u32)+=1;
            names.extend_from_slice(s.as_bytes());
            names.len() as u32
        });
        let want=groups.iter().map(|(k,v)|format!("{k}: {v}")).collect::<Vec<_>>().join("; ");
        let n=k::web_publication_summary(&names,&ends,&errors,&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"case {i} {ids:?}");
        assert_eq!(&dst[..n as usize],want.as_bytes(),"case {i} {ids:?}");
        let mode=next(3);
        let press_haptic=next(2)!=0;
        let shape_data=format!("<s>{text}</script>");
        let activation=format!("<script>(()=>{{{text}}})();</script>");
        let html=format!("{text}{shape_data}{activation}");
        let page=Page{html,shape_data,activation,press_haptic};
        let plan=Plan{router:(next(2)!=0).then_some(())};
        let embed=EmbedBuild{history:[HistoryMode::Document,HistoryMode::Memory,HistoryMode::Hash][mode],custom_element:(next(2)!=0).then(||"x-tag".to_owned())};
        let hash="fedcba9876543210";
        let want=bundle_module(&plan,&page,&text,&embed,Some(hash));
        let n=k::web_bundle_module(page.html.as_bytes(),page.shape_data.as_bytes(),page.activation.as_bytes(),text.as_bytes(),
            hash.as_bytes(),embed.custom_element.as_deref().unwrap_or_default().as_bytes(),mode as u32,plan.router.is_some(),press_haptic,&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"case {i} mode {mode} {text:?}");
        if &dst[..n as usize]!=want.as_bytes() {
            let at=dst.iter().zip(want.bytes()).take_while(|(a,b)|**a==*b).count();
            panic!("case {i} mode {mode} {text:?} first difference {at}");
        }
        count+=1;
    }
    println!("{count}");
}
