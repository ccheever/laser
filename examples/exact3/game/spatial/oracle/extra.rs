pub fn within(w:&mut World,p:Vec3,r:f32,f:Filter)->Vec<Entity>{
    let v=spatial::of(w);
    let all:Vec<_>=v.reader().query::<&Extent>().iter().map(|r|r.0).collect();
    snapshot(&v,&all);
    let hits=v.within(p,r,f);
    let m=Made{filter:f,every:f==Filter::ALL,layers:if f==Filter::layers(2){2}else{4},except:None};
    request(0,p,Vec3::ZERO,Some(r),0,&m,&hits);
    hits
}
pub struct Refusal<'a>(pub spatial::View<'a>);
fn invalid(kind:u32,a:Vec3,b:Vec3,d:Option<f32>,k:usize){
    emit(&[kind]);point(a);point(b);
    emit(&[d.map_or(u32::MAX,f32::to_bits),u32::try_from(k).unwrap(),1,u32::MAX,u32::MAX,u32::MAX]);
}
impl Refusal<'_> {
    pub fn within(&self,a:Vec3,r:f32,f:Filter)->Vec<Entity>{invalid(0,a,Vec3::ZERO,Some(r),0);self.0.within(a,r,f)}
    pub fn in_box(&self,a:Vec3,b:Vec3,f:Filter)->Vec<Entity>{invalid(1,a,b,None,0);self.0.in_box(a,b,f)}
    pub fn nearest(&self,a:Vec3,d:Option<f32>,k:usize,f:Filter)->Vec<Near>{invalid(2,a,Vec3::ZERO,d,k);self.0.nearest(a,d,k,f)}
    pub fn ray(&self,a:Vec3,b:Vec3,d:Option<f32>,f:Filter)->Vec<Hit>{invalid(3,a,b,d,0);self.0.ray(a,b,d,f)}
    pub fn ray_first(&self,a:Vec3,b:Vec3,d:Option<f32>,f:Filter)->Option<Hit>{invalid(4,a,b,d,0);self.0.ray_first(a,b,d,f)}
    pub fn candidates(&self,q:&spatial::Within)->Vec<Entity>{invalid(0,q.center,Vec3::ZERO,Some(q.radius),0);self.0.candidates(q)}
}
pub fn entity_error(t:Vec3,h:Vec3,reason:&str){
    point(t);point(h);emit(&[if reason.contains("extent"){12}else{13}]);
}

// Preserve both the original panic and the test's diagnostic checks.
struct NarrowCall;
impl Drop for NarrowCall {
    fn drop(&mut self) {
        if std::thread::panicking(){emit(&[u32::MAX]);}
    }
}
pub struct Narrow<'a>(pub spatial::View<'a>,pub f32);
impl Narrow<'_> {
    fn begin(&self,kind:u32,a:Vec3,b:Vec3,d:Option<f32>,k:usize)->NarrowCall {
        emit(&[self.1.to_bits()]);
        let all:Vec<_>=self.0.reader().query::<&Extent>().iter().map(|r|r.0).collect();
        snapshot(&self.0,&all);
        invalid(kind,a,b,d,k);
        NarrowCall
    }
    pub fn nearest(&self,a:Vec3,d:Option<f32>,k:usize,f:Filter)->Vec<Near>{
        let _call=self.begin(2,a,Vec3::ZERO,d,k);
        let out=self.0.nearest(a,d,k,f);
        emit(&[u32::try_from(out.len()).unwrap()]);for hit in &out{hit.save();}
        out
    }
    pub fn ray(&self,a:Vec3,b:Vec3,d:Option<f32>,f:Filter)->Vec<Hit>{
        let _call=self.begin(3,a,b,d,0);
        let out=self.0.ray(a,b,d,f);
        emit(&[u32::try_from(out.len()).unwrap()]);for hit in &out{hit.save();}
        out
    }
    pub fn ray_first(&self,a:Vec3,b:Vec3,d:Option<f32>,f:Filter)->Option<Hit>{
        let _call=self.begin(4,a,b,d,0);
        let out=self.0.ray_first(a,b,d,f);
        emit(&[out.is_some() as u32]);if let Some(hit)=&out{hit.save();}
        out
    }
}
