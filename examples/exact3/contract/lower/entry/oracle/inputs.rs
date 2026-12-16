fn boundary() {
    let mut random=0x1af293f3u32;
    let mut lines=vec![0,1,u32::MAX];
    for edge in [1<<28, (1<<28)+(1<<20), 1<<29] {
        lines.extend([edge-1,edge,edge+1]);
    }
    for _ in 0..24 {
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        lines.push(random);
    }
    for line in lines {
        let v=contract_lower::package_line(line).map_or(u64::MAX, |(x,y)| ((x as u64)<<32)|u64::from(y));
        println!("line\t{line}\t{v}");
    }
    println!("scale\t{}",contract_lower::BASE_SCALE.join("|"));
    println!("limit\t{}",contract_lower::MAX_REFUSALS);
    for holes in [0u32,1,2,21] {
        for mapped in [false,true] {
            for instances in [false,true] {
                let mut file=contract_syntax::parse("component App\n  view\n    text \"hi\"\n").unwrap();
                let mut checked=contract_types::check_all(&file,true,contract_lower::tags::style,None).unwrap();
                let analysis=contract_analyze::check(&checked).unwrap();
                if !instances { checked.expanded.instances.clear(); }
                let contract_types::Checked{types,expanded,..}=checked;
                for line in 0..holes {
                    file.names.vnext_mut().holes.push(contract_syntax::Span::point(line+1,2));
                }
                let check=contract_types::Checked{file:&file,types,expanded};
                let errors=contract_lower::lower_all(&check,&analysis,None,mapped,contract_lower::Profile::Web,None).err().unwrap_or_default();
                let message=errors.first().map_or_else(||"-".to_string(),|e|format!("{}|{}",e.id,e.message));
                for (i,e) in errors.iter().enumerate() {
                    assert_eq!(format!("{}|{}",e.id,e.message),message);
                    if holes!=0 { assert_eq!(e.span,contract_syntax::Span::point(i as u32+1,2)); }
                }
                println!("gate\t{holes}\t{mapped}\t{instances}\t{}\t{message}",errors.len());
            }
        }
    }
}
