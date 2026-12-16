use crate::rc_native as k;

fn triple(words:&[u32])->Vec3{
    Vec3::new(f32::from_bits(words[0]),f32::from_bits(words[1]),f32::from_bits(words[2]))
}
fn camera(mut c:Camera,words:[u32;15])->Camera{
    let v=words.map(f32::from_bits);
    let mut lens=match words[10] {
        0=>Lens::orthographic(v[11]),
        1=>Lens::perspective(v[11],v[12]),
        _=>unreachable!()
    };
    match &mut lens {
        Lens::Orthographic{shift,..}|Lens::Perspective{shift,..}=>*shift=RawVec2::new(v[13],v[14]),
        _=>unreachable!()
    }
    c.pose=RawPose{translation:triple(&words),rotation:RawQuat{x:v[3],y:v[4],z:v[5],w:v[6]},scale:triple(&words[7..])};c.lens=lens;c
}

fn lens_failure(code:u32, c:&[u32])->! {
    let (field,i,repair)=match (code,c[10]) {
        (2,0)=>("height",11,"a finite height > 0"),
        (2,_)=>("fov_y",11,"a finite fov_y in (0, pi)"),
        (3,_)=>("near",12,"a finite near > 0"),
        (4,_)=>("shift.x",13,"a finite shift.x offset"),
        (5,_)=>("shift.y",14,"a finite shift.y offset"),
        _=>unreachable!(),
    };
    if cfg!(all(target_arch="wasm32",not(debug_assertions))) { panic!("E0001") }
    panic!("lens {field}={}: use {repair}",f32::from_bits(c[i]))
}

pub(crate) fn camera_at(now:&Camera,before:Option<&Camera>,phase:f32)->Camera{
    let mut dst=[0;15];
    let code=k::rc_camera_at(&request(now,before,[0;2],phase,false,None,0),&mut dst).unwrap();
    if code!=0{lens_failure(code,&dst)}
    camera(*now,dst)
}

impl ViewMath{
    fn build<const FAULT:u8,const PIXEL:bool>(now:&Camera,before:Option<&Camera>,surface:[u32;2],phase:f32,pixel:Option<PixelView>)->ViewMath{
        let fault=if cfg!(all(test,debug_assertions)){FAULT}else{0};
        let req=request(now,before,surface,phase,PIXEL,pixel,fault);
        let mut m=[0;26];
        match k::rc_view_build(&req,&mut m).unwrap(){
            0=>(),
            272=>crate::refusal::raise_pixel_fit(crate::refusal::pixel_fit(req[34],req[35],req[31],req[32])),
            273=>crate::refusal::pixel_perspective(),
            274=>panic!("attempt to divide by zero"),
            code @ 2..=5=>lens_failure(code,&req),
            code @ 12..=15=>lens_failure(code-10,&req[15..]),
            22..=25=>{camera_at(now,before,phase);unreachable!()},
            _=>unreachable!(),
        }
        ViewMath{matrix:std::array::from_fn(|i|f32::from_bits(m[i])),pixels:surface,phase,
            pixel:PIXEL.then_some(PixelMath{virtual_size:[m[20],m[21]],viewport:m[16..20].try_into().unwrap(),
                camera:triple(&m[22..]),snapping:m[25]!=0})}
    }

    fn projected(&self,q:[u32;9])->Option<([f32;3],[f32;3])>{
        let mut result=[0;6];
        match k::rc_view_project(&view_words(self),&q,&mut result).unwrap(){
            0=>{let f=result.map(f32::from_bits); Some(([f[0],f[1],f[2]],[f[3],f[4],f[5]]))},
            1=>None,
            _=>unreachable!()
        }
    }
    #[inline(never)]
    pub fn project(&self,world:Vec3)->Option<[f32;3]>{
        self.projected(query(world,Vec3::ZERO,1.,false,false)).map(|v|v.0)
    }
    pub fn project_2d(&self,world:Vec3,anchor:Vec3,factor:f32,snap:bool,virtual_pixels:bool)->Option<[f32;3]>{
        let mut q=query(world,anchor,factor,snap,true);
        q[8]=if virtual_pixels {3} else {2};
        self.projected(q).map(|v|v.0)
    }
    pub fn project_2d_pair(&self,world:Vec3,anchor:Vec3,factor:f32,snap:bool)->Option<([f32;3],[f32;3])>{
        self.projected(query(world,anchor,factor,snap,true))
    }
}

impl ViewMath {
    pub(crate) fn mirrored(mut self,mirrored:bool)->Self{
        let mut words=self.matrix.map(f32::to_bits);
        assert!(k::rc_mirrored(&mut words,mirrored).unwrap());
        self.matrix=words.map(f32::from_bits);
        self
    }
}
