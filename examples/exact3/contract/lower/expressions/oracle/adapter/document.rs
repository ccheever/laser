// Use contract-syntax's own field-order conversions. Output ranges refer
// to the original loan's byte and list buffers throughout a call.
use contract_syntax::*;
include!("tree_codec.rs");
impl Wire for Span {
    fn write(&self,w:&mut Input)->u64{
        w.row(2,0,&[self.line,self.col,self.end_col,self.source_id,0].map(u64::from))
    }
    fn read(d:&Output,id:u64)->Self{
        let (_,a)=d.row(id,2);
        Span::at(a[0] as u32,a[1] as u32,a[2] as u32,a[3] as u32)
    }
}

impl Input {
    fn buffers(&self)->(Vec<u32>,Vec<u32>,Vec<u8>){
        let mut rows=Vec::new();
        let mut ranges=Vec::new();
        let mut kinds=Vec::new();
        let mut ends=[0u32;3];
        for op in self.ops.chunks_exact(3){
            let [kind,tag,n]=[op[0],op[1],op[2]];
            let cursor=&mut ends[kind.min(2) as usize];
            let start=*cursor;
            *cursor=cursor.checked_add(n).unwrap();
            if kind<2 {
                ranges.extend([start,*cursor]);
                kinds.push(kind as u8);
            }else{
                rows.extend([kind,tag,start,*cursor]);
            }
        }
        (rows,ranges,kinds)
    }
}

pub(super) fn functions(decls:&[FnDecl])->(Vec<u8>,Vec<u32>){
    let mut w=Input::default();
    let empty=w.range(1,0);
    let mut ids=Vec::new();
    let mut bodies=Vec::new();
    for f in decls {
        let name=f.name.write(&mut w);
        let mut params=Vec::new();
        for p in &f.params {
            let fields=[p.name.write(&mut w),p.ty.write(&mut w),p.span.write(&mut w)];
            params.push(w.row(48,0,&fields) as u32);
        }
        let list=w.range(1,params.len());
        w.items.extend(params);
        let fields=[name,list,f.ret.write(&mut w),f.body.write(&mut w),f.span.write(&mut w)];
        bodies.push(fields[3] as u32);
        ids.push(w.row(24,0,&fields) as u32);
    }
    // Only the fns list is borrowed. Other File lists and span maps
    // have no entries in this projection.
    let absent=u64::from(u32::MAX);
    let exprs=w.row(17,0,&[empty]);
    let mut file=[empty;29];
    file[0]=w.row(16,0,&[empty,empty,empty,empty,exprs,absent,absent]);
    for i in [1,15,16,27]{file[i]=absent;}
    file[20]=w.range(1,ids.len());
    w.items.extend(ids);
    w.row(20,0,&file);
    let (rows,ranges,kinds)=w.buffers();
    let mut functions=vec![0;2*decls.len()];
    assert!(cl_ffi::cl_expr_document(&rows,&w.words,&ranges,&kinds,&w.items,&w.bytes,&mut functions).unwrap());
    let mut names=Vec::new();
    let mut ends=Vec::new();
    for (row,original) in functions.chunks_exact(2).zip(bodies) {
        assert_eq!(row[1],original);
        let i=2*row[0] as usize;
        names.extend(&w.bytes[ranges[i] as usize..ranges[i+1] as usize]);
        ends.push(u32::try_from(names.len()).unwrap());
    }
    (names,ends)
}

pub(crate) fn project(root:&Expr)->Option<(Vec<u32>,Vec<u32>,Vec<(usize,String)>)>{
    let mut w=Input::default();
    root.write(&mut w);
    let (rows,ranges,kinds)=w.buffers();
    let n=w.nr as usize;
    let mut code=vec![0;5*n];
    let mut operands=vec![0;n];
    let size=cl_ffi::cl_expr_project(&rows,&w.words,&ranges,&kinds,&w.items,&w.bytes,
        &mut vec![0;n],&mut code,&mut operands).unwrap().checked_sub(1).expect("invalid syntax loan");
    if size==0 {return None}
    code.truncate(5*size as usize);
    operands.truncate(size as usize-1);
    let mut strings=Vec::new();
    for (i,row) in code.chunks_exact(5).enumerate(){
        if row[0]==1 {
            let at=2*row[3] as usize;
            let bytes=&w.bytes[ranges[at] as usize..ranges[at+1] as usize];
            strings.push((5*i+3,std::str::from_utf8(bytes).unwrap().to_owned()));
        }
    }
    Some((code,operands,strings))
}
