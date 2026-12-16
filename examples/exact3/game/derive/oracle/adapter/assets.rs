let type_name=match ty {
    syn::Type::Path(t)=>t.path.segments.last().map(|s|quote!(#s).to_string()),
    _=>None,
};
let k=gdr::gdr_asset_kind(type_name.as_deref().unwrap_or("").as_bytes()).unwrap();
let len=d.facts.len() as u32;
let row=gdr::gdr_asset(path.value().as_bytes(),k,code as u32,line,0,len,len).unwrap();
let id=row.handle;
let key=row.key;
let line=row.line;
let code=row.generated!=0;
let named=quote!(<#ty>::named(#path));
let handle=if k==0 { named } else {
    // A spelling is only a candidate. An inherent constant wins over
    // the fallback trait exactly when rustc resolves the actual type to
    // that builtin. No layout assumptions about a user's type.
    let builtin=match k {
        1=>quote!(::exact_game_asset::Picture),
        2=>quote!(::exact_game_asset::Sound),
        3=>quote!(::exact_game_asset::Rectangle),
        4=>quote!(::exact_game_asset::Texture),
        5=>quote!(::exact_game_asset::Model),
        _=>unreachable!(),
    };
    let value=match (k,row.code) {
        (3,2)=>quote!(::core::panic!("a rectangle is written `<picture path>#<name>`")),
        (3,0)=>quote!(#builtin { picture: ::exact_game_asset::Picture(#id), key:#key }),
        (_,0)=>quote!(#builtin(#id)),
        _=>unreachable!(),
    };
    quote!({
        struct __GdrHandle<T>(::core::marker::PhantomData<T>);
        trait __GdrNamed { const VALUE: #ty; }
        impl __GdrNamed for __GdrHandle<#ty> { const VALUE: #ty = #named; }
        impl __GdrHandle<#builtin> { const VALUE: #builtin = #value; }
        <__GdrHandle<#ty>>::VALUE
    })
};
consts.push(quote! { #vis const #name: #ty = #handle; });
