// Temporary representation of the normalized workspace. The K functions
// own allocation after this input prefix and may replace entire subtrees.
struct Doc(Vec<u64>);
impl Doc {
    fn new() -> Self { Self(vec![2, 0]) }
    fn row(&mut self, k:u64, t:u64, fields:&[u64]) -> u64 {
        let p=self.0.len() as u64;
        let n=fields.len() as u64;
        self.0.extend([k,t,n,n,p+5]);
        self.0.extend(fields);
        self.0[0]=self.0.len() as u64;
        p
    }
    fn fields(&self,id:u64) -> &[u64] {
        assert_ne!(id,0);
        let h=&self.0[id as usize..];
        &self.0[h[4] as usize..(h[4]+h[2]) as usize]
    }
    fn at(&self,id:u64,i:usize)->u64 {self.fields(id)[i]}
    fn put<T:Wire>(&mut self,x:&T)->u64 { x.put(self) }
    fn get<T:Wire>(&self,id:u64)->T { T::get(self,id) }
    fn list<T:Wire>(&mut self, items:&[T])->u64 {
        let fields: Vec<_>=items.iter().map(|x|x.put(self)).collect();
        self.row(1,0,&fields)
    }
    fn text(&mut self, s:&str)->u64 {
        self.row(7,0,&s.bytes().map(u64::from).collect::<Vec<_>>())
    }
}
trait Wire:Sized {
    fn put(&self,d:&mut Doc)->u64;
    fn get(d:&Doc,id:u64)->Self;
}
impl Wire for String {
    fn put(&self,d:&mut Doc)->u64 { d.text(self) }
    fn get(d:&Doc,id:u64)->Self {
        String::from_utf8(d.fields(id).iter().map(|&x|x.try_into().unwrap()).collect()).unwrap()
    }
}
impl<T:Wire> Wire for Vec<T> {
    fn put(&self,d:&mut Doc)->u64 { d.list(self) }
    fn get(d:&Doc,id:u64)->Self { d.fields(id).iter().map(|&x|d.get(x)).collect() }
}
impl<T:Wire> Wire for Box<T> {
    fn put(&self,d:&mut Doc)->u64 { (**self).put(d) }
    fn get(d:&Doc,id:u64)->Self { Box::new(d.get(id)) }
}
impl<T:Wire> Wire for Option<T> {
    fn put(&self,d:&mut Doc)->u64 { self.as_ref().map_or(0,|x|x.put(d)) }
    fn get(d:&Doc,id:u64)->Self { (id!=0).then(||d.get(id)) }
}
impl Wire for bool {
    fn put(&self,_:&mut Doc)->u64 { u64::from(*self) }
    fn get(_:&Doc,id:u64)->Self { assert!(id<=1); id==1 }
}
impl Wire for f64 {
    fn put(&self,_:&mut Doc)->u64 { self.to_bits() }
    fn get(_:&Doc,id:u64)->Self { f64::from_bits(id) }
}
impl Wire for std::num::NonZeroU32 {
    fn put(&self,_:&mut Doc)->u64 { self.get().into() }
    fn get(_:&Doc,id:u64)->Self { Self::new(id.try_into().unwrap()).unwrap() }
}
impl Wire for Span {
    fn put(&self,d:&mut Doc)->u64 {
        d.row(2,0,&[self.line,self.col,self.end_col,self.source_id,self.expression.map_or(0,|x|x.get())].map(u64::from))
    }
    fn get(d:&Doc,id:u64)->Self {
        let a=d.fields(id);
        let mut s=Span::at(a[0] as u32,a[1] as u32,a[2] as u32,a[3] as u32);
        s.expression=std::num::NonZeroU32::new(a[4] as u32);
        s
    }
}
impl Wire for SyntaxError {
    fn put(&self,d:&mut Doc)->u64 {
        let a=[d.text(self.id),d.text(&self.message),d.put(&self.span)];
        d.row(145,0,&a)
    }
    fn get(d:&Doc,id:u64)->Self {
        let a=d.fields(id);
        Self{id:static_id(&d.get::<String>(a[0])),message:d.get(a[1]),span:d.get(a[2])}
    }
}
impl Doc {
    fn variant(&self,id:u64)->u64 {self.0[id as usize+1]}
}
