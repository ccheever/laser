fn state_edits(a:&[(Key,Lit)],b:&[(Key,Lit)])->Vec<StateEdit>{
    use crate::fe_packet::{Reader,write};
    let (data,rows)=history_rows(a,b);
    let bytes=write(data.len(),|dst|crate::fe::cli_history_compare(&data,&rows,a.len().try_into().unwrap(),dst));
    let mut r=Reader(&bytes);
    let mut out=Vec::new();
    let item=|i:u32|if (i as usize)<a.len(){&a[i as usize]}else{&b[i as usize-a.len()]};
    while !r.0.is_empty(){
        let order=r.byte()!=0;
        let left=r.word();
        if order{
            let (style,state,_)=&item(left).0;
            out.push(StateEdit{key:(style.clone(),state.clone(),"border-*-color order".into()),
                before:Some(Lit::Other(r.string())),after:Some(Lit::Other(r.string())),order});
        }else{
            let right=r.word();
            let key=item(left.min(right)).0.clone();
            let lit=|n:u32|(n!=u32::MAX).then(||item(n).1.clone());
            out.push(StateEdit{key,before:lit(left),after:lit(right),order});
        }
    }
    out
}
