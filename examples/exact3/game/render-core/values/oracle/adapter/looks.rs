impl PartialEq for Place {
    fn eq(&self,other:&Self)->bool{
        fn words(p:Pose)->[u32;10]{
            let Pose{translation:t,rotation:q,scale:s}=p;
            [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits)
        }
        crate::rc_native::rc_place_equal(&words(self.0),&words(other.0)).unwrap()
    }
}
