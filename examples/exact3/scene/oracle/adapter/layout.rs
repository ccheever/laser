fn put(b:&mut Vec<u8>,n:usize){b.extend(u32::try_from(n).unwrap().to_le_bytes())}
fn span(b:&mut Vec<u8>,s:&str){put(b,s.len());b.extend(s.as_bytes())}

impl<'a> Layout<'a>{
    fn new(row:&'a Value,native:bool,prior:&[Self])->Self{
        let name=s(row);
        let mut data=Vec::new();
        span(&mut data,name);
        let extra=row["native_fields"].as_array().filter(|_|native);
        let decl:Vec<_>=list(&row["fields"]).iter().chain(extra.into_iter().flatten()).flat_map(stored).collect();
        put(&mut data,decl.len());
        for (field,ty,count) in &decl{
            span(&mut data,field);span(&mut data,ty);put(&mut data,*count);
            let kind=match *ty{
                "u32"|"f32"|"ColourRole"=>0,"u64"|"i64"=>1,
                _=>2+prior.iter().position(|v|v.name==*ty).unwrap_or(prior.len())
            };
            put(&mut data,kind);
        }
        let sizes=prior.iter().flat_map(|x|[x.size as u64,x.align as u64]).collect::<Vec<_>>();
        let mut v=Self{name,size:0,align:0,extent:0,fields:vec![],padding:vec![],data,sizes};
        let (words,_,_)=v.render("ROWS","crate",true,true);
        for (j,(field,ty,count)) in decl.into_iter().enumerate(){
            let (pad,offset,width)=(words[3*j],words[3*j+1],words[3*j+2]);
            if pad!=0 {v.padding.push((format!("before_{field}"),offset-pad,pad))}
            v.fields.push(Field{name:field,ty,count,offset,width});
        }
        let k=v.fields.len()*3;
        v.extent=words[k];v.size=words[k+1];v.align=words[k+2];
        if v.extent!=v.size {v.padding.push(("tail".into(),v.extent,v.size-v.extent))}
        v
    }
    fn render(&self,constant:&str,module:&str,first:bool,last:bool)->(Vec<usize>,String,String){
        let mut b=Vec::new();
        span(&mut b,constant);span(&mut b,module);b.extend(&self.data);
        let mut slots=vec![0;b.len()];
        let mut layout=vec![0;3*b.len()];
        let mut dst=vec![0;1024];
        let mut meta=[0;3];
        let size=loop{
            let value=scene_k::ffi::scene_emit_layout(&b,&self.sizes,first,last,&mut slots,&mut layout,&mut dst,&mut meta).unwrap();
            if value== -3 {panic!("{}",std::str::from_utf8(&dst[..meta[2] as usize]).unwrap())}
            if value!=-1 {break usize::try_from(value).unwrap()}
            dst.resize(scene_growth(dst.len()),0);
        };
        dst.truncate(size);
        let cat=dst.split_off(meta[2] as usize);
        (layout.into_iter().map(|x|x as usize).collect(),String::from_utf8(dst).unwrap(),String::from_utf8(cat).unwrap())
    }
    pub fn rust(&self,rust:&mut String){rust.push_str(&self.render("ROWS","crate",true,true).1)}
}
pub(super) fn records<'a>(rows:impl IntoIterator<Item=&'a Value>,native:bool)->Vec<Layout<'a>>{
    let mut layouts=Vec::new();
    for row in rows {layouts.push(Layout::new(row,native,&layouts));}
    layouts
}
pub(super) fn rust_catalogue<'a>(rust:&mut String,constant:&str,module:&str,rows:impl IntoIterator<Item=&'a Value>,native:bool){
    let layouts=records(rows,native);
    for (i,row) in layouts.iter().enumerate(){
        rust.push_str(&row.render(constant,module,i==0,i+1==layouts.len()).2)
    }
}
