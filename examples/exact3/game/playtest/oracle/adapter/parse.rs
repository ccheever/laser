pub(super) struct Parser;
impl Parser {
    pub(super) fn parse(line:&str)->Result<Json,PlaytestError>{
        let mut tape=vec![0;1+2*line.len()];
        let mut text=vec![0;line.len()];
        let code=pt::pt_parse(line.as_bytes(),&mut tape,&mut text).unwrap();
        let start=tape[0] as u32 as usize;
        let end=(tape[0]>>32) as usize;
        let message=match code{
            0=>return Ok(value(&tape,&text,&mut 1)),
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
fn value(t:&[u64],s:&[u8],p:&mut usize)->Json{
    let tag=t[*p];
    let x=t[*p+1];
    *p+=2;
    match tag {
        0=>Json::Null,
        1=>Json::Bool(x!=0),
        2=>Json::Int(x as i64),
        3=>Json::Float(f64::from_bits(x)),
        4=>Json::Str(String::from_utf8(s[x as u32 as usize..(x>>32) as usize].to_vec()).unwrap()),
        5=>{
            let mut a=Vec::new();
            while *p<x as usize { a.push(value(t,s,p)); }
            Json::Arr(a)
        }
        6=>{
            let mut m=OrderedMap::new();
            while *p<x as usize {
                let Json::Str(key)=value(t,s,p) else {unreachable!()};
                m.insert(key,value(t,s,p));
            }
            Json::Obj(m)
        }
        _=>unreachable!()
    }
}
