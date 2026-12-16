// Execute the original setup and query closures against sinks that compare
// each argument with the corresponding K request before the service call.
mod bench_inputs {
    use exact_game_core::math::{Pose,Vec3};
    use exact_game_collide::{Cast,Filter,Ray,Shape};
    use laser_k as k;
    struct Transform(Pose);
    struct Character;
    struct Collider;
    enum Spawn { Tile(Shape), Walker(f32,f32) }
    impl Character { fn new(r:f32,h:f32)->Spawn{Spawn::Walker(r,h)} }
    impl Collider { fn new(shape:Shape)->Spawn{Spawn::Tile(shape)} }
    fn vector(a:Vec3,b:k::GMV3) {
        assert_eq!([a.x,a.y,a.z].map(f32::to_bits),[b.x,b.y,b.z].map(f32::to_bits));
    }
    struct World(u32);
    impl World {
        fn spawn(&mut self,(Transform(p),what):(Transform,Spawn)) {
            let r=k::kin_bench_setup(self.0).unwrap();
            self.0+=1;
            vector(p.translation,r.origin);
            match what {
                Spawn::Tile(Shape::Box{half})=>{assert_eq!(r.action,1);vector(half,r.vector);}
                Spawn::Walker(radius,height)=>{
                    assert_eq!(r.action,2);
                    assert_eq!([radius,height].map(f32::to_bits),[r.size,r.height].map(f32::to_bits));
                }
                _=>panic!("unexpected benchmark shape")
            }
        }
        fn raycast(&self,ray:&Ray){
            let r=k::kin_bench_query(0,self.0).unwrap();
            assert_eq!(r.action,3);
            vector(ray.origin,r.origin);
            vector(ray.direction,r.vector);
            assert_eq!(ray.max.to_bits(),r.size.to_bits());
        }
        fn sweep(&self,cast:&Cast){
            let r=k::kin_bench_query(1,self.0).unwrap();
            assert_eq!(r.action,4);
            vector(cast.pose.translation,r.origin);
            vector(cast.motion,r.vector);
            let Shape::Sphere{radius}=cast.shape else {unreachable!()};
            assert_eq!(radius.to_bits(),r.size.to_bits());
        }
    }
    mod collide {pub(super) fn of(w:&mut super::World)->&mut super::World {w}}
    fn walk(w:&mut World,_e:(),motion:Vec3) {
        let r=k::kin_bench_query(2,w.0).unwrap();
        assert_eq!(r.action,5);
        vector(motion,r.vector);
    }
    fn median(sim:&mut u32,_label:&str,mut query:impl FnMut(&mut World,u32)) {
        for i in 0..100 {query(&mut World(i),i); *sim+=1;}
    }
    #[test]
    fn all_requests() {
        let w=&mut World(0);
        // SETUP
        assert_eq!(w.0,64001);
        let e=();
        let mut sim=0;
        // QUERIES
        assert_eq!(sim,300);
    }
}
