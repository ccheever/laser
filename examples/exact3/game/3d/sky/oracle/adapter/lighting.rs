use g3_native as k;
fn preset(index:u32)->Lighting{
    let mut w=[0;50];
    let p=k::g3_lighting_preset(index,&mut w).unwrap();
    assert_ne!(p.sun,u32::MAX);
    let s=&w[p.sun as usize..];
    let f=&w[p.fill as usize..];
    let e=&w[p.environment as usize..];
    let a=&w[p.atmosphere as usize..];
    let v=f32::from_bits;
    let rgb=|x:&[u32]| [v(x[0]),v(x[1]),v(x[2])];
    let four=|x:&[u32]| [v(x[0]),v(x[1]),v(x[2]),v(x[3])];
    Lighting{
        sun:Sun{direction:Vec3::new(v(s[0]),v(s[1]),v(s[2])),colour:rgb(&s[3..]),illuminance:v(s[6]),shadows:s[7]!=0},
        fill:Fill{direction:Vec3::new(v(f[0]),v(f[1]),v(f[2])),colour:rgb(&f[3..]),illuminance:v(f[6])},
        environment:Environment{zenith:rgb(e),horizon:rgb(&e[3..]),ground:rgb(&e[6..]),sun_disc:v(e[9]),ambient:v(e[10]),
            fog:Fog{density:v(e[11]),falloff:v(e[12]),base:v(e[13])}},
        atmosphere:Atmosphere{wind:four(a),dusk_colour:rgb(&a[4..]),dusk_strength:v(a[7]),linear_fog:rgb(&a[8..]),
            tick_hz:v(a[11]),rim_colour:rgb(&a[12..]),rim_strength:v(a[15]),clouds:four(&a[16..])},
        exposure:v(p.exposure)
    }
}
impl Environment{
    pub fn golden_hour()->Self{preset(1).environment}
    pub fn overcast()->Self{preset(2).environment}
    pub fn twilight()->Self{preset(3).environment}
    pub fn night()->Self{preset(4).environment}
}
impl Lighting{
    pub fn day()->Self{preset(0)}
    pub fn golden_hour()->Self{preset(1)}
    pub fn overcast()->Self{preset(2)}
    pub fn twilight()->Self{preset(3)}
    pub fn night()->Self{preset(4)}
    pub fn shadows(mut self,enabled:bool)->Self{
        self.sun.shadows=k::g3_lighting_shadows(enabled).unwrap()!=0;
        self
    }
    fn publish(&self,out:&mut GlobalOut<'_>,atmosphere:bool){
        let mut buf=[0;16];
        for step in 0.. {
            let n=k::g3_lighting_present(atmosphere,step,&mut buf).unwrap();
            if n==0 {break}
            let label=std::str::from_utf8(&buf[..n as usize]).unwrap();
            match label{
                "sun"=>{out.instance(label).look(self.sun.clone());}
                "fill"=>{out.instance(label).look(self.fill.clone());}
                "sky"=>{out.instance(label).look(self.environment.clone());}
                "atmosphere"=>{out.instance(label).look(self.atmosphere);}
                _=>unreachable!()
            }
        }
    }
    pub fn present(&self,out:&mut GlobalOut<'_>){self.publish(out,false)}
    pub fn present_with_atmosphere(&self,out:&mut GlobalOut<'_>){self.publish(out,true)}
}
