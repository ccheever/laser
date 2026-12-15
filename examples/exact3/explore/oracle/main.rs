use exact_model::{*,fixtures::Fixture};
#[path="adapter/pack.rs"] mod pack;
fn encoded(v:&[u64])->String{
 let mut out=String::new();
 for &n in v{
 let mut x=n;
 while x>=128{out+=&format!("\\x{:02x}",(x as u8)|128);x>>=7;}
 out+=&format!("\\x{x:02x}");
 }
 out
}
fn main(){
 let mut seed=11u64;
 for app in Fixture::ALL{
 let mut m=app.model();
 for c in app.setup(){m.step(c);}
 for i in 0..3{
 let mut o=m.observe();
 seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
 if i==1{o.session=u64::MAX;o.owners.reverse();}
 if i==2{o.owners.push(Owner{id:seed,parent:Some(2),kind:OwnerKind::Argument,key:99,life:Life::Active});}
 let words:Vec<_>=exact_explore::alphabet(&o,app).iter().flat_map(pack::pack).collect();
 println!("pub fn test_explore_alpha_{}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn explore_vector(app: {}, data: b\"{}\", expected: b\"{}\")",app as u16,app as u16,encoded(&pack::observation(&o)),encoded(&words));
 }
 }
}
