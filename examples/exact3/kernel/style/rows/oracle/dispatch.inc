impl StyleProps {
    fn k_segments(&self,env:&Env,mut dest:Option<&mut StyleProps>)->bool{
        let defaults=dest.as_ref().map(|_|StyleProps::default());
        let next=|phase,id,missing|laser_style::ks_rows_segments(&self.mask.words,phase,id,missing,defaults.is_some()).unwrap();
        let mut cmd=next(0,0,false);
        loop {
            match cmd{
                0=>return false,
                1=>return true,
                256..=511=>{
                    let id=StyleId::ALL[(cmd-256) as usize];
                    let missing=matches!(self.get(id),RowValue::Dimension(d) if d.undefined_segment(env));
                    cmd=next(1,id.bit(),missing)
                }
                512..=767=>{
                    let id=StyleId::ALL[(cmd-512) as usize];
                    if let RowValue::Dimension(initial)=defaults.as_ref().unwrap().get(id){
                        let (tag,[a,_,_,_],_)=crate::row_json::dim(&initial);
                        let v=laser_style::ks_rows_initial(tag,a as u32).unwrap();
                        let value=match v.tag{
                            0=>StyleValue::Number(f64::from_bits(v.bits)),2=>StyleValue::Percent(f64::from_bits(v.bits)),
                            3=>StyleValue::Auto,_=>unreachable!()
                        };
                        let _=dest.as_deref_mut().unwrap().set_dynamic(id,&value);
                    }
                    cmd=next(2,id.bit(),false)
                }
                _=>unreachable!()
            }
        }
    }
}
impl Dimension {
    fn k_parse(text:&str,with_env:bool)->Option<Dimension>{
        let mut result=None;
        let mut phase=0;
        loop {
            phase=laser_style::ks_rows_parse(with_env,phase,result.is_some()).unwrap();
            result=match phase{
                0=>return None,
                1=>env::parse(text).ok().flatten(),
                2=>calc::parse(text).ok().flatten(),
                3=>return result,
                _=>unreachable!()
            }
        }
    }
}
