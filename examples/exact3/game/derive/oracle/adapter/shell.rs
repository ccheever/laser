// Typed fields are opaque until rustc resolves them. K drives the calls,
// the Rust arms only borrow the corresponding member or construct Self.
fn actions(fields:&[Field], planned:bool, variant:bool) -> (TokenStream,TokenStream) {
    let flags:Vec<u8>=fields.iter().map(|f|u8::from(f.explicit_tag)+2*u8::from(f.default)).collect();
    let mut puts=Vec::new();
    let mut gets=Vec::new();
    let mut locals=Vec::new();
    let mut members=Vec::new();
    for (i,f) in fields.iter().enumerate() {
        let idx=i as u32;
        let member=&f.member;
        let binding=&f.binding;
        let ty=&f.ty;
        let arg=if variant {quote!(#binding)}else{quote!(&self.#member)};
        puts.push(quote!(#idx => __d::Data::encode(#arg,w)));
        locals.push(quote!(let mut #binding:Option<#ty>=None;));
        members.push(quote!(#member:#binding.expect("K selected every field")));
        let default=if f.default {quote!(3=>c.or_default(r)?,)}else{quote!()};
        gets.push(quote!(#idx=>#binding=Some(match op {
            1=>__d::Data::decode(r)?,2=>c.field(r)?,#default _=>unreachable!()
        })));
    }
    let pairs=quote!(&[#(#flags),*]);
    let encode=quote!{
        for (i,_) in ::gdr::order(#pairs,false) {
            match i { #(#puts,)* _=>unreachable!() }
        }
    };
    let decode=quote!{
        #(#locals)*
        for (i,op) in ::gdr::order(#pairs,#planned) {
            match i { #(#gets,)* _=>unreachable!() }
        }
    };
    (encode,decode)
}
