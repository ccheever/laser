// The pinned derive crate parses the Rust syntax. Only the token emission
// below is new. Every declaration here is a Rust constant.
    let mut handles=Vec::new();
    let mut listed=Vec::new();
    for d in declarations {
        let (vis,name,ty)=(d.vis,d.name,d.ty);
        let kind=match &ty{
            Type::Path(p)=>ga_ffi::ga_decl_kind(p.path.segments.last().unwrap().ident.to_string().as_bytes()).unwrap(),
            _=>0,
        };
        let ident=name.to_string();
        let file=name.span().unwrap().file();
        let path=d.path.value();
        let facts=d.facts.iter().map(ToString::to_string).collect::<Vec<_>>().join("\0");
        let mut pool=vec![0;ident.len()+path.len()+file.len()+facts.len()];
        let mut ends=[0;4];
        let mut row=[0;6];
        assert_eq!(ga_ffi::ga_decl_text(ident.as_bytes(),path.as_bytes(),file.as_bytes(),facts.as_bytes(),&mut pool,&mut ends).unwrap(),0);
        let text=|i:usize|std::str::from_utf8(&pool[if i==0{0}else{ends[i-1] as usize}..ends[i] as usize]).unwrap();
        let (ident,path,file,facts)=(text(0),text(1),text(2),text(3));
        let facts=facts.split_terminator('\0').collect::<Vec<_>>();
        // Aliases are resolved by Rust's type checker at constant evaluation.
        let status=ga_ffi::ga_declare(kind.max(1),d.code as _,u32::try_from(d.line).expect("source line exceeds u32"),ident.as_bytes(),path.as_bytes(),file.as_bytes(),u32::try_from(facts.len()).expect("fact count exceeds u32"),&mut row).unwrap();
        if status!=0{return Err(syn::Error::new(name.span(),"a rectangle is written `<picture path>#<name>`"));}
        let (id,key,tag,code,line)=(row[0],row[1] as u32,row[2] as u8,row[3]!=0,row[5] as u32);
        let facts=&facts[..row[4] as usize];
        let (value,kind)=match kind{
            0=>(quote!(<#ty>::named(#path)),quote!(<#ty as ::exact_game_asset::Asset>::KIND as u8)),
            3=>(quote!(::exact_game_asset::Rectangle{picture: ::exact_game_asset::Picture(#id),key:#key}),quote!(#tag)),
            _=>(quote!(#ty(#id)),quote!(#tag)),
        };
        handles.push(quote!(#vis const #name:#ty=#value;));
        listed.push(quote!(::exact_game_core::authoring::Declared{
            name:#ident,kind:#kind,code:#code,path:#path,facts:&[#(#facts),*],file:#file,line:#line,
        }));
    }
    Ok(quote!{
        #(#handles)*
        pub const ASSETS:&[::exact_game_core::authoring::Declared]=&[#(#listed),*];
    })
}
extern crate proc_macro;
#[proc_macro]
pub fn assets(input:proc_macro::TokenStream)->proc_macro::TokenStream {
    expand(input.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
