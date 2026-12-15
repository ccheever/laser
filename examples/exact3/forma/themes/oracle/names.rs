fn classifiers(){
    use import::{astryx as a,shadcn,tailwind as t,forma_name};
    let keys=["--color-","--color-background-","--color-text-","--color-icon-","--color-syntax-",
        "--color-data-","--color-border","--color-overlay","--color-border-","--color-overlay-",
        "--focus-outline-color","--duration-","--spacing-","--radius-","--size-","--shadow-inset-",
        "--shadow-","--ease-","--font-family-","--font-size-","--font-weight-","--text-",
        "--border-width","--focus-outline-width","--focus-outline-offset","--focus-outline-style",
        "--astryx-theme-","--astryx-theme-abc-color-","--astryx-theme-xyz-","----","--chart-","--sidebar-",
        "--text-shadow-","--inset-shadow-","--leading-","--tracking-","--font-","--spacing","--radius","--shadow",
        "--breakpoint-","--container-","--blur","--drop-shadow","--perspective-","--aspect-","--animate-","--default-"];
    let mut seed=419u32;
    for (i,key) in keys.iter().enumerate(){
        for (j,tail) in ["","4","red-500","-3","base--font-weight","xx--","a-b-","a-8-3","tok-size","t-leading","q-weight","foo-min","1-max","äö💡","r-2n"].iter().enumerate(){
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let var=format!("{key}{tail}");
            let prefix=["","p","3.x"][(seed>>8) as usize%3];
            let name=|v:Vec<String>|forma_name(prefix,&v.iter().map(String::as_str).collect::<Vec<_>>());
            let emit=|op,k:&str,value:String|{
                let mut b=vec![];string(&mut b,k);b.extend(value.as_bytes());
                row(op,var.as_bytes(),prefix.as_bytes(),&b)
            };
            if i<30 || j<3{
                match a::kind(&var){
                    a::Kind::Colour(v)=>emit(0,"colour",name(v)),
                    a::Kind::Other(k,v)=>emit(0,k,name(v)),
                    a::Kind::Reported(r)=>emit(0,"reported",r)
                }
            }
            if (26..30).contains(&i) || j==0{emit(1,"local",a::local_name(&var,prefix))}
            if (29..32).contains(&i) || j==1{emit(2,"colour",name(shadcn::segments(&var)))}
            match t::kind(&var){
                t::Kind::Colour(v)=>emit(3,"colour",name(v)),
                t::Kind::Other(k,v)=>emit(3,k,name(v)),
                t::Kind::Reported(r)=>emit(3,if r.starts_with("a namespace"){"unnamed"}else{"reported"},r.to_owned())
            }
        }
    }
}
