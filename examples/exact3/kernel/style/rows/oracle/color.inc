impl ColorValue {
    fn k_lanes(self) -> laser_style::KsColorValue {
        use ColorValue::*;
        let (tag,a,b,c,d)=match self {
            Fixed(x)=>(0,x.0,0,0,0),
            LightDark(x,y)=>(1,x.0,y.0,0,0),
            Role(id)=>(2,id.into(),0,0,0),
            Platform(id)=>(3,id.into(),0,0,0),
            Wide(id)=>(4,id.into(),0,0,0),
            Moving([x,y,z],a)=>(5,x as u16 as u32,y as u16 as u32,z as u16 as u32,a.into()),
            Profiled(id)=>(6,id.into(),0,0,0)
        };
        laser_style::KsColorValue{tag,a,b,c,d}
    }

    pub fn resolve(self,dark:bool)->Color{
        let mut current=self;
        let mut phase=0;
        loop {
            let action=laser_style::ks_rows_session(&current.k_lanes(),dark,phase).unwrap();
            phase=(action>>32) as u32;
            match phase {
                0=>return Color(action as u32),
                1=>if let Some(c)=roles::painted_accent(current,dark){return c},
                2=>if let Some(o)=roles::painted_override(current){current=o;phase=0},
                3=>if let Some(c)=roles::reported(current,dark){return c},
                4=>current=current.fallback(),
                _=>unreachable!()
            }
        }
    }

    pub fn is_scheme_aware(self)->bool{
        let value=self.k_lanes();
        match laser_style::ks_rows_aware(value.tag).unwrap(){
            0=>false,1=>true,
            2=>wide::wide(value.a as u16).is_some_and(|w|w.dark.is_some()),
            _=>unreachable!()
        }
    }
    pub fn moving([r,g,b]:[f64;3],alpha:f64)->Self{
        let bits=laser_style::ks_rows_moving(r,g,b,alpha).unwrap();
        Self::Moving([bits as i16,(bits>>16) as i16,(bits>>32) as i16],(bits>>48) as u8)
    }
    pub fn moving_linear(self)->Option<([f64;3],f64)>{
        let mut v=[0.;4];
        laser_style::ks_rows_linear(&self.k_lanes(),&mut v).unwrap().then_some(([v[0],v[1],v[2]],v[3]))
    }
    pub fn parse_light_dark(text:&str)->Option<Self>{
        let mut phase=0;
        loop {
            phase=laser_style::ks_rows_paint(text.as_bytes(),phase).unwrap();
            match phase {
                0=>return None,
                1=>if let Some(result)=theme::resolved(text,|t|Self::parse_light_dark(t).or_else(||Color::parse(t).map(Self::Fixed))){return result},
                2=>if let Ok(id)=u8::try_from(laser_style::ks_rows_named(text.as_bytes(),&mut vec![0;text.len()]).unwrap()){return Some(Self::Role(id))},
                3=>return roles::parse_platform(text),
                4=>return profiled::parse_profiled(text),
                5=>if let Some(pair)=Self::parse_pair(text){return Some(pair)},
                6=>return wide::parse_wide(text),
                _=>unreachable!()
            }
        }
    }
    pub(crate) fn parse_pair(text:&str)->Option<Self>{
        let p=laser_style::ks_rows_pair(text.as_bytes()).unwrap();
        (p.tag==1).then_some(Self::LightDark(Color(p.bits as u32),Color((p.bits>>32) as u32)))
    }
}
