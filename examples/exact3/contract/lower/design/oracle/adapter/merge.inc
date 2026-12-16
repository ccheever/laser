        let blocks:Vec<_>=design.axes.iter().map(|a|(0,&a.name))
            .chain(design.dials.iter().map(|d|(1,&d.name)))
            .chain(design.params.iter().map(|t|(2,&t.name)))
            .chain(design.exports.iter().flatten().map(|e|(3,e))).collect();
        let named:Vec<_>=design.tokens.iter().map(|t|(4,&t.name)).chain(design.icons.iter().map(|t|(5,&t.name))).collect();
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
        let mut lines=Vec::new();
        let mut ends=Vec::new();
        for token in design.tokens.iter().chain(&design.icons) {
            lines.extend([token.name.line,token.value.line]);
            for w in &token.whens {lines.extend([w.line,w.value.line]);}
            ends.push(u32::try_from(lines.len()).unwrap());
        }
        let count=crate::ffi::cl_theme_package_rows(k.try_into().unwrap(),&decisions[blocks.len()+1..],&ends,&mut lines).unwrap();
        assert_ne!(count,u32::MAX);
        let mut input=lines.into_iter();
        let mut emitted=0;
        for (items,dst) in [(design.tokens,&mut merged.tokens),(design.icons,&mut merged.icons)]{
            for mut t in items {
                t.name.line=input.next().unwrap();
                t.value.line=input.next().unwrap();
                for w in &mut t.whens {w.line=input.next().unwrap();w.value.line=input.next().unwrap();}
                if t.name.line!=u32::MAX {dst.push(t);emitted+=1;}
            }
        }
        assert_eq!(emitted,count);
