        let blocks:Vec<_>=design.axes.iter().map(|a|(0,&a.name,"an axis: axes are the app's alone (D11); the app declares it and the package's `when` lines name it"))
            .chain(design.dials.iter().map(|d|(1,&d.name,"a dial: dials are the app's alone (D11)")))
            .chain(design.params.iter().map(|t|(2,&t.name,"a `params` line: a param's value is the app's to set, in the app's design; a package declares its components' params and their defaults (`component … params`)")))
            .chain(design.exports.iter().flatten().map(|e|(3,e,"an `exports` line: what a build keeps of a package's tokens is D7's rule, as for the app's")))
            .collect();
        let named:Vec<_>=design.tokens.iter().map(|t|(4,&t.name,"token")).chain(design.icons.iter().map(|t|(5,&t.name,"icon"))).collect();
        let pack=|dst:&mut Vec<u8>,kind:u8,s:&str|{
            dst.push(kind);
            dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            dst.extend(s.as_bytes());
        };
        let mut app=Vec::new();
        for n in &own {pack(&mut app,4,n);}
        for n in &own_icons {pack(&mut app,5,n);}
        let mut names=Vec::new();
        for &(tag,t,_) in blocks.iter().chain(&named) {pack(&mut names,tag,&t.value);}
        let mut decisions=vec![0;1+blocks.len()+named.len()];
        let status=crate::ffi::cl_theme_packages_merge(k.try_into().unwrap(),source.text.lines().count().try_into().unwrap(),package.as_bytes(),design.name.as_bytes(),&app,&names,&mut decisions).unwrap();
        assert!(status<=1);
        match decisions[0] {
            1=>{
                refused.push(refuse("forma-package-block",1,1,format!("the package `{package}`'s design: an app reads at most {} package designs of at most {} lines each",(crate::params::LINE-LINE)/BAND,BAND-1)));
                continue;
            }
            2=>refused.push(refuse("forma-package-name",1,1,format!("the package `{package}`'s design is `forma {}`; a package's design is named for its package: `forma {ns}`",design.name))),
            _=>{}
        }
        for ((_,t,why),action) in blocks.iter().chain(&named).zip(&decisions[1..]) {
            let name=&t.value;
            match action {
                2=>refused.push(refuse("forma-package-block",t.line,t.col,format!("`{name}` in the package `{package}`'s design is {why}"))),
                3=>refused.push(refuse("forma-package-name",t.line,t.col,format!("`{name}`: a package's {why} is named under its package (`{ns}.…`){}",if shared(name) {"; a role or base name is the app's to set"} else {""}))),
                _=>{}
            }
        }
        if status!=0 {continue;}
        let mut selected=decisions[blocks.len()+1..].iter();
        let line=|n|banded(k,n);
        let mut add=|t: &mut forma::Token|{
            t.name.line=line(t.name.line);
            t.value.line=line(t.value.line);
            for w in &mut t.whens { w.line=line(w.line); w.value.line=line(w.value.line); }
        };
        for (items,dst) in [(design.tokens,&mut merged.tokens),(design.icons,&mut merged.icons)]{
            for mut t in items {
                if *selected.next().unwrap()==0 {add(&mut t);dst.push(t);}
            }
        }
