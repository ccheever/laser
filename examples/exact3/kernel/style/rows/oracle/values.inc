impl StyleValue<'_> {
    fn k_input(&self) -> laser_style::KsStyleValue {
        let (tag,n,_)=k_value(self);
        let (x,y)=if let Self::Vec2(x,y)=self{(*x,*y)}else{(0.,0.)};
        laser_style::KsStyleValue{tag,bits:n.to_bits(),xBits:x.to_bits(),yBits:y.to_bits(),text:0}
    }

    pub(crate) fn css_text(&self,style:StyleId)->Result<Cow<'_,str>,StyleValueError>{
        let mut buf=[0;768];
        let n=laser_style::ks_rows_text(&self.k_input(),true,&mut buf).unwrap();
        match n {
            0|u64::MAX=>self.text(style).map(Cow::Borrowed),
            0xfffffffffffffffe=>Ok("auto".into()),
            _=>Ok(String::from_utf8(buf[..n as usize].to_vec()).unwrap().into())
        }
    }
    pub(crate) fn text(&self,style:StyleId)->Result<&str,StyleValueError>{
        match (laser_style::ks_rows_text(&self.k_input(),false,&mut []).unwrap(),self){
            (0,Self::Text(t))=>Ok(t),
            _=>Err(StyleValueError::WrongKind{style,expected:"text"})
        }
    }

    pub(crate) fn f32(&self,style:StyleId)->Result<f32,StyleValueError>{
        if let Some(value)=space::f32_row(self,style){return value}
        let n=laser_style::ks_rows_float(style.bit(),&self.k_input(),k_value(self).2).unwrap();
        let expected=match n>>32 {
            0=>return Ok(f32::from_bits(n as u32)),
            1=>"nonnegative finite length in points/px (percentage shape-margin is not implemented in exact2 v1)",
            2=>"nonnegative number",3=>"number",_=>unreachable!()
        };
        Err(StyleValueError::WrongKind{style,expected})
    }

    pub(crate) fn vec2(&self,style:StyleId)->Result<Vec2,StyleValueError>{
        let mut result=laser_style::KsVec2::default();
        match laser_style::ks_rows_vec(style.bit(),&self.k_input(),&mut result).unwrap(){
            0=>Err(StyleValueError::WrongKind{style,expected:"vec2"}),
            1=>Ok(Vec2{x:f32::from_bits(result.xBits),y:f32::from_bits(result.yBits)}),
            2=>space::velocity(self.text(style)?),
            which @ (3|4)=>space::translate(self.text(style)?).map(|(px,pct)|if which==3{px}else{pct})
                .ok_or(StyleValueError::WrongKind{style,expected:"one or two lengths in px or percentages of the box (unitless zero allowed)"}),
            _=>unreachable!()
        }
    }

    pub(crate) fn dimension(&self,style:StyleId,admits_auto:bool)->Result<Dimension,StyleValueError>{
        let ask=|step|laser_style::ks_rows_length(style.bit(),&self.k_input(),k_value(self).2,admits_auto,step).unwrap();
        let refusal=|r|match r{
            calc::Refused::Env(refusal)=>StyleValueError::BadEnv{style,refusal},
            calc::Refused::Comparison(reason)=>StyleValueError::BadComparison{style,reason}
        };
        let mut d=ask(0);
        let mut parsed=None;
        if d.tag==12{
            let t=self.text(style)?;
            if calc::substitutes(t).map_err(refusal)?{
                d=ask(1);
            }else{
                parsed=match calc::parse(t).map_err(refusal)?{
                    Some(value)=>Some(value),
                    None=>env::parse(t).map_err(|refusal|StyleValueError::BadEnv{style,refusal})?
                };
                if parsed.is_none(){d=ask(2)}
            }
        }
        let value=match d.tag{
            0=>Dimension::Auto,
            1=>Dimension::Intrinsic(IntrinsicSize::ALL[d.kind as usize]),
            2=>Dimension::Points(f32::from_bits(d.aBits)),
            3=>Dimension::Percent(f32::from_bits(d.aBits)),
            8=>Dimension::Viewport(ViewportUnit::ALL[d.kind as usize],f32::from_bits(d.aBits)),
            10=>return Err(StyleValueError::WrongKind{style,expected:"number, percent, auto, env(safe-area-inset-*), env(viewport-segment-* x y), a calc() of these (+ and - between lengths, * and / by a number), or min()/max()/clamp()"}),
            11=>return Err(StyleValueError::AutoNotAdmitted{style}),
            12=>parsed.unwrap(),
            13=>return Err(StyleValueError::WrongKind{style,expected:"number, px, rem or em length, viewport length (vw/vh/vmin/vmax/svw/svh/lvw/lvh/dvw/dvh), container length (cqw/cqh/cqi/cqb/cqmin/cqmax), percent, auto, env(safe-area-inset-*), env(viewport-segment-* x y), a calc() of these (+ and - between lengths, * and / by a number), or min()/max()/clamp() of these"}),
            14=>return Ok(Dimension::Compare(Comparison::substitution(&self.text(style)?[d.x as usize..d.y as usize],style))),
            15=>return Err(StyleValueError::BadComparison{style,reason:calc::refusal::TOO_LONG}),
            _=>unreachable!()
        };
        let (math,env)=if let Self::Text(t)=self{(calc::names_math(t),calc::is_env(t))}else{(false,false)};
        let check=laser_style::ks_rows_range(style.refuses_percent(),value.has_percent(),math,env).unwrap();
        if check==0{return Err(StyleValueError::WrongKind{style,expected:"a length or auto: CSS takes no percentage here, nor one inside calc(), min(), max() or clamp()"})}
        calc::signed(style,value,check==2)
    }
}

impl Dimension {
    pub fn resolve(&self,env:&Env)->Self{
        let mut current=self.clone();
        let mut phase=0;
        let mut basis=0;
        loop {
            let (tag,[a,_,_,_],_)=crate::row_json::dim(&current);
            let request=laser_style::ks_rows_resolve(tag,a as u32,basis,phase).unwrap();
            match (request>>32,&current){
                (0,_)=>return Self::Points(f32::from_bits(request as u32)),
                (1,_)=>return env::resolve_inset(current,env),
                (2,Self::Segment(v,x,y,n))=>return env::resolve(*v,*x,*y,*n,env),
                (3,Self::Viewport(unit,_))=>{basis=unit.basis(env).to_bits();phase=1},
                (4,Self::Compare(c))=>{if c.undefined(env){return Self::Auto}phase=1},
                (5,Self::Compare(c))=>match c.substituted(env){
                    Some(Self::Compare(t)) if &t==c=>phase=2,
                    Some(d)=>{current=d;phase=0},
                    None=>return Self::Auto
                },
                (6,Self::Compare(c))=>{if let Some(v)=c.value(env,None){return Self::Points(v)}phase=3},
                (7,Self::Compare(c))=>match c.localized(env){
                    Some(d)=>{current=d;phase=0},None=>return current
                },
                (8,_)=>return current,
                _=>unreachable!()
            }
        }
    }
    pub fn undefined_segment(&self,env:&Env)->bool{
        match (laser_style::ks_rows_undefined(crate::row_json::dim(self).0).unwrap(),self){
            (1,Self::Segment(_,x,y,_))=>env.segment(*x,*y).is_none(),
            (2,Self::Compare(c))=>c.undefined(env),
            (0,_)=>false,_=>unreachable!()
        }
    }
}
