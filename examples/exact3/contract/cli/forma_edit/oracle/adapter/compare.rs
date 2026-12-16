// Retain the byte loan. Decode just the edit being serialized or reverted.
struct EditStream<'a> {
    a: &'a SyntaxLoan,
    b: &'a SyntaxLoan,
    bytes: Vec<u8>,
    pos: usize,
}
impl Iterator for EditStream<'_> {
    type Item=(usize,StateEdit);
    fn next(&mut self)->Option<Self::Item>{
        let mut r=crate::fe_packet::Reader(&self.bytes[self.pos..]);
        if r.0.is_empty(){return None}
        let a=&self.a.rows;
        let b=&self.b.rows;
        let item=|i:u32|if (i as usize)<a.len(){&a[i as usize]}else{&b[i as usize-a.len()]};
        let order=r.byte()!=0;
        let left=r.word();
        let mut source=left;
        let edit=if order{
            let (style,state,_)=&item(left).0;
            StateEdit{key:(style.clone(),state.clone(),"border-*-color order".into()),
                before:Some(Lit::Other(r.string())),after:Some(Lit::Other(r.string())),order}
        }else{
            let right=r.word();
            source=left.min(right);
            let key=item(source).0.clone();
            let lit=|n:u32|(n!=u32::MAX).then(||item(n).1.clone());
            StateEdit{key,before:lit(left),after:lit(right),order}
        };
        self.pos=self.bytes.len()-r.0.len();
        Some((source as usize,edit))
    }
}
fn state_edits<'a>(a:&'a SyntaxLoan,b:&'a SyntaxLoan)->(bool,EditStream<'a>){
    let (data,rows)=history_pack(a.rows.iter().chain(&b.rows).map(|(key,value,multi)|(key,value,*multi)));
    let mut code=[0];
    let bytes=crate::fe_packet::write(data.len(),|dst|crate::fe::cli_history_compare(
        &data,&rows,a.rows.len().try_into().unwrap(),a.rest.as_bytes(),b.rest.as_bytes(),&mut code,dst));
    (code[0]!=0,EditStream{a,b,bytes,pos:0})
}

fn history_end(lines:&[String],at:usize)->Result<usize,String>{
    let mut depth=[0i64];
    for (i,line) in lines.iter().enumerate().skip(at){
        match crate::fe::cli_fe_history_line(line.as_bytes(),&mut depth).map_err(|e|format!("history continuation: {e:?}"))?{
            1=>return Ok(i), 2=>{}, other=>return Err(format!("invalid K continuation {other}")),
        }
    }
    Ok(lines.len()-1)
}
