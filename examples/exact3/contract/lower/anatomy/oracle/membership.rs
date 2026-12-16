// The harness embeds the original platform filter verbatim and inspects
// its result before the scan. The public description supplies export status.
fn membership_cases() {
    let mut file = contract_syntax::parse("component Card:\n  view\n    text \"Card\"\n").unwrap();
    let base = file.components.pop().unwrap();
    for i in 0..48 {
        file.components.clear();
        file.library_packages = match i % 6 {
            0 => vec!["kit", "kit/ui"],
            1 => vec!["kit/ui", "kit"],
            2 => vec!["", "é", "kit/"],
            3 => vec!["kitten", "kitten"],
            4 => vec!["kit", "é"],
            _ => vec![],
        }.into_iter().map(str::to_owned).collect();
        file.library = if i & 2 != 0 {
            vec!["", "kit/ui/v#Card", "app#A"]
        } else {
            vec!["kit/", "é/c", "kitten/c"]
        }.into_iter().map(str::to_owned).collect();
        let ids = [None, Some(""), Some("/"), Some("kit"), Some("kit/"), Some("kit/ui/v#Card"),
            Some("kit//c"), Some("kitten/c"), Some("é/c"), Some("app#A"), Some("Kit/x")];
        for j in 0..if i == 0 { 0 } else { ids.len() } {
            let mut c = base.clone();
            c.params.identity = ids[(i + j) % ids.len()].map(str::to_owned);
            c.slot = (i + j) & 1 != 0;
            if (i + j) & 4 != 0 {
                c.anatomy.parts.push(contract_syntax::anatomy::PartDecl {
                    name:"p".into(), groups:vec![], span:Span::default(),
                });
            }
            file.components.push(c);
        }
        let t = AnatomyNames::new(&file, &file.components);
        let flags: Vec<_> = file.components.iter().map(|c| {
            let d = contract_lower::anatomy::described(c, &file);
            u8::from(d.library) + 2*u8::from(d.library && c.slot) + 4*u8::from(!c.anatomy.is_empty())
        }).collect();
        let selected: Vec<_> = reference_packages(&file).iter().flat_map(|(c,p)| {
            let ordinal = file.components.iter().position(|item| std::ptr::eq(*c,item)).unwrap();
            [ordinal as u32,t.keys[p]]
        }).collect();
        println!("membership\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{flags:?}\t{selected:?}",
            t.text,t.ends,t.packages,t.exports,t.names,t.identities,t.slots,t.parts);
    }
}
