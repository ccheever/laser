        let blocks:Vec<_>=design.axes.iter().map(|a|(0,&a.name))
            .chain(design.dials.iter().map(|d|(1,&d.name)))
            .chain(design.params.iter().map(|t|(2,&t.name)))
            .chain(design.exports.iter().flatten().map(|e|(3,e))).collect();
        let named:Vec<_>=design.tokens.iter().map(|t|(4,&t.name)).chain(design.icons.iter().map(|t|(5,&t.name))).collect();
        let pack=|dst:&mut Vec<u8>,kind:u8,s:&str|{
            dst.push(kind);
            dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            dst.extend(s.as_bytes());
        };
        let mut app=Vec::new();
        for n in &own {pack(&mut app,4,n);}
        for n in &own_icons {pack(&mut app,5,n);}
        let mut names=Vec::new();
        for &(tag,t) in blocks.iter().chain(&named) {pack(&mut names,tag,&t.value);}
        let mut decisions=vec![0;1+blocks.len()+named.len()];
        let status=crate::ffi::cl_theme_packages_merge(k.try_into().unwrap(),source.text.lines().count().try_into().unwrap(),package.as_bytes(),design.name.as_bytes(),&app,&names,&mut decisions).unwrap();
        assert!(status<=1);
        let mut emit=|kind:u32,line,col,name:&str|{
            let mut message=vec![0;2*package.len()+name.len()+256];
            let answer=crate::ffi::cl_theme_package_diagnostic(kind,package.as_bytes(),name.as_bytes(),&mut message).unwrap();
            let id=match answer>>32{1=>"forma-package-block",2=>"forma-package-name",_=>unreachable!()};
            message.truncate(answer as u32 as usize);
            refused.push(refuse(id,line,col,String::from_utf8(message).unwrap()));
        };
        match decisions[0] {
            1=>{emit(7,1,1,"");continue;}
            2=>emit(6,1,1,&design.name),
            _=>{}
        }
        for ((tag,t),action) in blocks.iter().chain(&named).zip(&decisions[1..]) {
            if *action>=2 {emit(u32::from(*tag),t.line,t.col,&t.value);}
        }
        if status!=0 {continue;}
        let mut selected=decisions[blocks.len()+1..].iter();
        let line=|n|banded(k,n);
        let add=|t: &mut forma::Token|{
            t.name.line=line(t.name.line);
            t.value.line=line(t.value.line);
            for w in &mut t.whens { w.line=line(w.line); w.value.line=line(w.value.line); }
        };
        for (items,dst) in [(design.tokens,&mut merged.tokens),(design.icons,&mut merged.icons)]{
            for mut t in items {
                if *selected.next().unwrap()==0 {add(&mut t);dst.push(t);}
            }
        }
