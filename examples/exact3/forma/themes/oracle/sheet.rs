// Compare each K sheet route with the actual input loop of the importer.
// Variable names here are unique so every output can be matched back to a
// block without relying on the order of the theme and own output vectors.
fn sheet_cases() {
    use import::{tailwind as t, shadcn as sh};
    let scripts = [
        "",
        ":root{--one:blue;--two:red;} .dark{--dark:black;}",
        "@theme default{--default:#abd;} @theme inline default{--in:5px;} .dark{--three:green;}",
        "@media print{.dark{--four:2px;}} .bad{--bad:5px;} .theme-gold{--gold:red;}",
        "@media (prefers-color-scheme:dark){:root{--media:1px;--color:red;}}",
        ":root{--first:0;} @theme{.bad{--inner:3px;}} @theme inline{--next:3px;} @theme{--end:blue;}",
        "@layer a{:root,.dark{--both:4px;}} @variant dark{--var:blue;}",
        "@custom-variant dark (.special); @variant dark {--other:black;} @theme{--d:red;}",
    ];
    for css in scripts {
        let (blocks, deep)=import::css_read(css);
        for tail in [false,true] {
            let mut callback=vec![tail as u8];
            u(&mut callback,deep.len() as u32);
            let (source,first,unmapped,entries,decls)=if tail {
                let (n,f,m,entries)=t::sheet_scan(css).unwrap();
                (n,f,m,entries,vec![])
            }else{
                let (n,m,d)=sh::sheet_scan(css).unwrap();
                (n,None,m,vec![],d)
            };
            let mut packet=vec![];
            let mut answer=vec![];
            u(&mut answer,source as u32);
            u(&mut answer,first.map_or(0,|i|i as u32+1));
            let custom=t::custom_variant(css);
            for block in &blocks{
                let context=if tail{t::context(block,custom.clone())}else{sh::context(block,None)};
                let mut reply=vec![];
                if context.starts_with(&3u32.to_le_bytes()){
                    let at=8+u32::from_le_bytes(context[4..8].try_into().unwrap()) as usize;
                    let dark=context[at]!=0;
                    let rules=block.context.iter().filter(|p|!p.starts_with('@')).collect::<Vec<_>>();
                    let selectors=import::engine::nested(&rules);
                    if tail {
                        match t::probe_rules(&selectors,!rules.is_empty()){
                            Ok(d)=>{u(&mut reply,0);u(&mut reply,if dark||d{4}else{0})}
                            Err(e)=>{u(&mut reply,1);reply.extend(e.as_bytes())}
                        }
                    }else{
                        match sh::targets(&selectors,dark){
                            Ok(ts)=>{
                                u(&mut reply,0);
                                for (theme,dark) in ts{
                                    u(&mut reply,dark as u32);
                                    string(&mut reply,&theme.unwrap_or_default())
                                }
                            }
                            Err(e)=>{u(&mut reply,1);reply.extend(e.as_bytes())}
                        }
                    }
                }
                u(&mut packet,block.decls.len() as u32);
                for b in [context,reply]{u(&mut packet,b.len() as u32);packet.extend(b)}
                let name=&block.decls[0].0;
                if let Some(x)=unmapped.iter().find(|x|x.name==*name){
                    u(&mut answer,1);string(&mut answer,&x.block);string(&mut answer,&x.why);
                }else if let Some((_,label,bits))=entries.iter().find(|x|x.0==*name){
                    u(&mut answer,2);string(&mut answer,label);u(&mut answer,*bits);
                }else if let Some((label,_,_,targets))=decls.iter().find(|x|x.1==*name){
                    u(&mut answer,3);string(&mut answer,label);let mut b=vec![];
                    for (theme,dark) in targets{
                        u(&mut b,*dark as u32);string(&mut b,theme.as_deref().unwrap_or_default());
                    }
                    u(&mut answer,b.len() as u32);answer.extend(b)
                }else{
                    assert!(!tail && block.context.iter().any(|s|s.starts_with("@theme")));
                    u(&mut answer,0)
                }
            }
            row(43,&packet,&callback,&answer)
        }
    }
}
