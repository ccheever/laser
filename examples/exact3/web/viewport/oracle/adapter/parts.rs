// A collective of u32 slices can describe a larger host result. Saturate
// at the last representable capacity, including when doubling crosses it.
pub fn grow(n:usize)->Option<usize>{
    let next=n.saturating_mul(2).min(u32::MAX as usize);
    (next>n).then_some(next)
}

pub fn field(name:&str)->i32{
    // No member of the fixed vocabulary reaches 32 bytes. Preserve a
    // complete UTF-8 prefix longer than every candidate for larger names.
    let mut end=name.len().min(36);
    while !name.is_char_boundary(end){end-=1;}
    k::web_viewport_field(name[..end].as_bytes()).unwrap()
}

fn append_parts(out:&mut String,mut data:&str,quoted:bool,chunk:usize) {
    let mut state=[0;2];
    let cap=chunk.min(data.len());
    let mut scratch=vec![0;6*cap+2];
    let mut dst=vec![0;6*cap+2];
    while !data.is_empty() {
        let mut n=data.len().min(chunk);
        while !data.is_char_boundary(n){n-=1;}
        assert!(n>0);
        let len=k::web_viewport_part(&data.as_bytes()[..n],quoted,&mut state,&mut scratch,&mut dst).unwrap();
        out.push_str(std::str::from_utf8(&dst[..usize::try_from(len).unwrap()]).unwrap());
        data=&data[n..];
    }
}

fn expand(out:&mut String,mut pattern:&str,input:&str,value:&str,chunk:usize){
    while let Some(i)=pattern.find(['\0','\x01']){
        out.push_str(&pattern[..i]);
        let quoted=pattern.as_bytes()[i]==1;
        append_parts(out,if quoted {value}else{input},quoted,chunk);
        pattern=&pattern[i+1..];
    }
    out.push_str(pattern);
}

fn draft(capacity:usize,write:impl Fn(&mut [u8])->i64)->Result<String,String>{
    let mut storage=vec![0;capacity];
    loop {
        let n=write(&mut storage);
        if n==-1 {storage.resize(grow(storage.len()).expect("draft capacity"),0);continue}
        if n<=-4 {
            storage.truncate((-4-n) as usize);
            return Err(String::from_utf8(storage).unwrap())
        }
        storage.truncate(usize::try_from(n).expect("invalid draft"));
        return Ok(String::from_utf8(storage).unwrap())
    }
}

// Large fields are borrowed by index. K owns field order, inclusion,
// quoting, separators, media masks, braces and public errors.
fn segmented(op:u32,f:u32,id:u32,s:&str,x:&str,m:&[u32],ranges:&[(usize,usize)],chunk:usize)->Result<String,String>{
    let mut out=String::new();
    if op==14 {
        let mut state=[0;2];
        for block in m.chunks(6*256){
            assert_eq!(k::web_viewport_groups(block,&mut state).unwrap(),0);
        }
        let pattern=draft(8192,|dst|k::web_viewport_guard_draft(f,id,&state,dst).unwrap())?;
        let mut rest=pattern.as_str();
        while let Some(i)=rest.find('\x02'){
            out.push_str(&rest[..i]);
            let field=u32::from(rest.as_bytes()[i+1]-48);
            let index=u32::from(rest.as_bytes()[i+2]-48);
            let mut first=true;
            for (j,row) in m.chunks_exact(6).enumerate(){
                let term=draft(512,|dst|k::web_viewport_term(field,index,first,row,dst).unwrap())?;
                if term.is_empty(){continue}
                let value=if row[2]!=1 {""}else{
                    let &(start,len)=ranges.get(j).unwrap_or(&(row[3] as usize,row[4] as usize));
                    &s[start..start+len]
                };
                expand(&mut out,&term,"",value,chunk);
                first=false;
            }
            rest=&rest[i+3..];
        }
        out.push_str(rest);
    } else if op==13 {
        let pattern=draft(512,|dst|k::web_viewport_term(u32::MAX,0,true,m,dst).unwrap())?;
        expand(&mut out,&pattern,s,x,chunk);
    } else {
        let pattern=flat(op,f,id,"\0","",m)?;
        expand(&mut out,&pattern,s,"",chunk);
    }
    Ok(out)
}
