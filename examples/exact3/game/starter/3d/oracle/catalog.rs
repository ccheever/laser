struct Model(u32,Vec<f32>);
impl Model {
    fn heightfield(x:u32,z:u32,w:f32,h:f32,_:impl Fn(f32,f32)->f32)->Self{Self(1,vec![x as f32,z as f32,w,h])}
    fn beveled_cuboid(a:Vec3,b:f32)->Self{Self(2,vec![a.x,a.y,a.z,b])}
    fn arch(a:f32,b:f32,c:f32,d:f32,e:u32)->Self{Self(3,vec![a,b,c,d,e as f32])}
    fn gable_roof(a:f32,b:f32,c:f32,d:f32)->Self{Self(4,vec![a,b,c,d])}
    fn plane(a:f32,b:f32)->Self{Self(5,vec![a,b])}
    fn cylinder(a:f32,b:f32,c:u32)->Self{Self(6,vec![a,b,c as f32])}
    fn cone(a:f32,b:f32,c:u32)->Self{Self(7,vec![a,b,c as f32])}
    fn lathe(profile:&[[f32;2]],n:u32)->Self{
        let mut a=vec![n as f32];a.extend(profile.as_flattened());Self(8,a)
    }
    fn torus(a:f32,b:f32,c:u32,d:u32)->Self{Self(9,vec![a,b,c as f32,d as f32])}
    fn sphere(a:f32,b:u32)->Self{Self(10,vec![a,b as f32])}
    fn capsule(a:f32,b:f32,c:u32)->Self{Self(11,vec![a,b,c as f32])}
    fn grass_tuft(a:u32,b:f32,c:f32)->Self{Self(12,vec![a as f32,b,c])}
    fn wedge(a:Vec3)->Self{Self(13,vec![a.x,a.y,a.z])}
}
#[derive(Default)]
struct Catalog{shapes:Vec<Model>,materials:Vec<Model>}
impl Catalog {
    fn shape(&mut self,s:Model)->ShapeId{
        let id=self.shapes.len();self.shapes.push(s);ShapeId(id as u32)
    }
    fn material(&mut self,m:Material)->MaterialId{
        use SurfacePattern::*;
        let id=self.materials.len();
        let mut args=m.base[..3].to_vec();
        args.push(m.roughness);
        let tag=if let Some(index)=[Grass,Stone,Cobble,Stucco,Shingles,Brick,Planks,Water].iter().position(|p|*p==m.pattern){
            args.extend([m.pattern_scale,m.pattern_strength,m.clearcoat]);index as u32+1
        }else if m.sway>0.{args.extend([m.sway,m.translucency]);9}
        else if m.metallic>0.{args.push(m.metallic);10}
        else if m.clearcoat>0.{args.push(m.clearcoat);11}
        else{assert!(!m.casts);12};
        self.materials.push(Model(tag,args));
        MaterialId(id as u32)
    }
}
fn catalog(v:&mut String){
    let mut c=Catalog::default();
    register(&mut c);
    for (name,rows) in [("shape",c.shapes),("material",c.materials)]{
        for (i,Model(op,values)) in rows.into_iter().enumerate(){
            writeln!(v,"pub fn test_{name}_{i}() -> bool:\n\tvar a:FixedArray[f32,13]=fixed_new()\n\tif ct_{name}(id:{i},edit args:a.as_mut_slice())!={op}: return false").unwrap();
            for (j,f) in values.iter().enumerate(){
                writeln!(v,"\tif f32_to_bits(a[{j}])!={}: return false",f.to_bits()).unwrap();
            }
            writeln!(v,"\treturn true").unwrap();
        }
    }
}
