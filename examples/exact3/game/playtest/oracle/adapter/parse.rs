pub(super) struct Parser {t:Vec<u64>,text:Vec<u8>}
impl Parser {
    pub(super) fn parse(line:&str)->Result<Parser,PlaytestError>{
        let mut tape=vec![0;1+2*line.len()];
        let mut text=vec![0;line.len()];
        let code=pt::pt_parse(line.as_bytes(),&mut tape,&mut text).unwrap();
        let start=tape[0] as u32 as usize;
        let end=(tape[0]>>32) as usize;
        let message=match code{
            0=>return Ok(Parser{t:tape,text}),
            1=>"trailing characters after JSON".into(),
            2=>format!("JSON nesting exceeds MAX_JSON_DEPTH ({MAX_JSON_DEPTH})"),
            3=>format!("unexpected byte at offset {start}"),
            4=>format!("invalid literal at offset {start}"),
            5=>"expected string object key".into(),
            6=>"expected ':' after key".into(),
            7=>"expected ',' or '}'".into(),
            8=>"expected ',' or ']'".into(),
            9=>"unescaped control character".into(),
            10=>"unterminated escape".into(),
            11=>"missing low surrogate".into(),
            12=>"invalid low surrogate".into(),
            13=>"unpaired low surrogate".into(),
            14=>"unknown escape sequence".into(),
            15=>"unterminated string".into(),
            16=>r"truncated \u escape".into(),
            17=>r"invalid \u escape".into(),
            18=>r"invalid hex in \u escape".into(),
            19=>format!("bad float '{}'",&line[start..end]),
            20=>"non-finite JSON number".into(),
            21=>format!("bad integer '{}'",&line[start..end]),
            22=>"invalid UTF-8".into(),
            _=>unreachable!("bad parse status {code}")
        };
        Err(PlaytestError::InvalidJson(message))
    }
}
impl Parser{
    pub fn root(&self)->Json<'_>{Json{t:&self.t,s:&self.text,p:1}}
}
use PlaytestError::InvalidJson as Bad;
type Read<T>=Result<T,PlaytestError>;
#[derive(Clone,Copy)]
pub(super) struct Json<'a>{pub t:&'a [u64],pub s:&'a [u8],pub p:u32}
impl<'a> Json<'a>{
    fn at(self,p:u32)->Self{Self{p,..self}}
    pub fn get(self,key:&str)->Option<Self>{
        let p=pt::pt_find(self.t,self.s,self.p,key.as_bytes()).unwrap();
        (p!=0).then(||self.at(p))
    }
    pub fn text(self,x:u64)->&'a str{
        std::str::from_utf8(&self.s[x as u32 as usize..(x>>32) as usize]).unwrap()
    }
    fn read(self,kind:u32)->Option<u64>{
        let mut v=[0];
        pt::pt_read(self.t,self.p,kind,&mut v).unwrap().then_some(v[0])
    }
    pub fn is_null(self)->bool{self.read(0).is_some()}
    pub fn as_obj(self)->Read<Self>{
        self.read(6).map(|_|self).ok_or_else(||Bad("expected JSON object".into()))
    }
    pub fn as_str(self,k:&str)->Read<&'a str>{
        self.read(4).map(|x|self.text(x)).ok_or_else(||Bad(format!("{k} must be a string")))
    }
    pub fn as_u64(self,k:&str)->Read<u64>{
        self.read(7).ok_or_else(||Bad(format!("{k} must be a non-negative integer")))
    }
    pub fn as_f32(self,k:&str)->Read<f32>{
        self.read(3).map(|n|f32::from_bits(n as u32)).ok_or_else(||Bad(format!("{k} must be a finite number")))
    }
    pub fn as_bool(self,k:&str)->Read<bool>{
        self.read(1).map(|n|n!=0).ok_or_else(||Bad(format!("{k} must be a bool")))
    }
    pub fn as_arr(self,k:&str)->Read<Vec<Self>>{
        let n=pt::pt_children(self.t,self.p,&mut []).unwrap();
        if n==u32::MAX{return Err(Bad(format!("{k} must be an array")));}
        let mut indices=vec![0;n as usize];
        pt::pt_children(self.t,self.p,&mut indices).unwrap();
        Ok(indices.into_iter().map(|p|self.at(p)).collect())
    }
    fn mask(self,x:u64)->Read<ObserveMask>{
        Err(Bad(match x as u32{
            128=>"mask must be an array".into(),
            129=>"mask[] must be a string".into(),
            130=>format!("unknown observe mask '{}'",self.at((x>>32) as u32).as_str("")?),
            n=>return Ok(ObserveMask(n))
        }))
    }
}
pub(super) fn req<'a>(obj:Json<'a>,k:&str)->Read<Json<'a>>{
    obj.get(k).ok_or_else(||Bad(format!("missing '{k}'")))
}
pub(super) fn opt_u64(obj:Json,k:&str,default:u64)->Read<u64>{
    obj.get(k).map(|v|v.as_u64(k)).transpose().map(|n|n.unwrap_or(default))
}
pub(super) fn parse_inline_observe_spec(v:Json)->Read<Option<(ObserveMask,ViewId)>>{
    let mut dst=[0;2];
    match pt::pt_inline(v.t,v.s,v.p,&mut dst).unwrap(){
        0=>Ok(None),
        1|2=>Ok(Some((v.mask(dst[0])?,ViewId(dst[1] as u32)))),
        _=>Err(Bad("view must be a non-negative integer".into()))
    }
}
pub(super) fn parse_mask(v:Json)->Read<ObserveMask>{
    let p=v.get("mask").map_or(0,|x|x.p);
    v.mask(pt::pt_mask(v.t,v.s,p).unwrap())
}
fn owner_err(n:u32)->PlaytestError{
    Bad(match n{
        1=>"entity must be an array".into(),
        2=>"entity must be [index, generation]".into(),
        _=>format!("entity[{}] must be a non-negative integer",n-3)
    })
}
pub(super) fn parse_filter(v:Json)->Read<LookFilter>{
    let mut d=[0;4];
    let p=v.get("filter").map_or(0,|x|x.p);
    Err(match pt::pt_filter_args(v.t,v.s,p,&mut d).unwrap(){
        0=>return Ok(LookFilter{
            owner:(d[0]&1!=0).then_some(Owner::Entity(Entity{index:d[1] as u32,generation:d[2] as u32})),
            overlay_only:d[0]&2!=0,max_entries:(d[0]&4!=0).then_some(d[3] as usize)
        }),
        5=>Bad("expected JSON object".into()),
        6=>Bad("overlay_only must be a bool".into()),
        7=>Bad("max_entries must be a non-negative integer".into()),
        n=>owner_err(n)
    })
}
pub(super) fn parse_point(v:Json,k:&str)->Read<[f32;2]>{
    let mut d=[0;2];
    Err(Bad(match pt::pt_pair(v.t,v.p,false,&mut d).unwrap(){
        0=>return Ok(d.map(|x|f32::from_bits(x as u32))),
        1=>format!("{k} must be an array"),
        2=>format!("{k} must be a 2-element array [x, y]"),
        _=>format!("{k} must be a finite number")
    }))
}
pub(super) fn parse_owner(v:Json)->Read<Owner>{
    let mut d=[0;2];
    let code=pt::pt_pair(v.t,v.p,true,&mut d).unwrap();
    if code!=0{return Err(owner_err(code));}
    Ok(Owner::Entity(Entity{index:d[0] as u32,generation:d[1] as u32}))
}
pub(super) fn parse_phase(s:&str)->Read<PointerPhase>{
    Err(match pt::pt_dispatch(3,s.as_bytes()).unwrap(){
        0=>Bad(format!("unknown phase '{s}'")),
        i=>return Ok([PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel][i as usize-1])
    })
}
pub(super) fn parse_stop(v:Json)->Read<StopOn>{
    let mut d=[0;5];
    let code=pt::pt_predicate(v.t,v.s,v.p,&mut d).unwrap();
    if code==10{return Err(Bad(format!("unknown cmp '{}'",v.text(d[2]))));}
    if code!=0{
        return Err(Bad(["","expected JSON object","ticks must be a non-negative integer","event must be a string",
            "paused_is must be a bool","fact_changed must be a string","missing 'key'","key must be a string",
            "missing 'cmp'","cmp must be a string","","missing 'int'","int must be an integer","milli must be an integer",
            "unrecognized stop predicate","any must be an array"][code as usize].into()));
    }
    let x=d[1];
    Ok(match d[0]{
        0=>StopOn::Ticks(x),
        1=>StopOn::Event(v.text(x).into()),
        2=>StopOn::PausedIs(x!=0),
        3=>StopOn::FactChanged(v.text(x).into()),
        4=>StopOn::FactThreshold{key:v.text(x).into(),cmp:[Cmp::Lt,Cmp::Le,Cmp::Eq,Cmp::Ne,Cmp::Ge,Cmp::Gt][d[2] as usize],
            value:if d[3]==1{FactValue::Int(d[4] as i64)}else{FactValue::Milli(d[4] as i64)}},
        _=>StopOn::Any(v.at(x as u32).as_arr("any")?.into_iter().map(parse_stop).collect::<Read<_>>()?)
    })
}

pub(super) fn hex_decode(s:&str)->Read<Vec<u8>>{
    let mut dst=vec![0;s.len()/2];
    let msg=match pt::pt_unhex(s.as_bytes(),&mut dst).unwrap(){
        -2=>"odd hex payload length",
        -3=>"invalid hex UTF-8",
        -4=>"invalid hex byte",
        n=>{assert_eq!(n as usize,dst.len());return Ok(dst);}
    };
    Err(Bad(msg.into()))
}
