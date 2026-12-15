fn static_validator<'de,D:serde::Deserializer<'de>>(d:D)->Result<&'static str,D::Error>{
    let s=<String as serde::Deserialize>::deserialize(d)?;
    [Validation::termination(),Validation::frame(),Validation::linear_cert(),Validation::vm_lowering()]
        .into_iter().map(|v|v.validator()).find(|&v|v==s)
        .ok_or_else(||serde::de::Error::custom("validator"))
}
// Convert a previously checked Replayed back to the K constructor's wire form.
fn marshal(v:&mut Json) {
    if let Some(cp)=v.get_mut("counterexample") {
        cp["recorded"]=cp["inputs"].clone();
        cp["walk"]=json!(0);
        cp["session"]=json!(0);
        if let Some(source)=cp.get("test_contract").cloned(){
            cp["test"]=json!({"source":source,"inputs":cp["inputs"],"checkpoint":cp["checkpoint"]});
        }
    }
}
fn send(mut v:Json)->String {
    for k in ["claims","properties"]{
        if let Some(rows)=v.get_mut(k).and_then(|a|a.as_array_mut()){
            rows.iter_mut().for_each(marshal);
        }
    }
    if let Some(value)=v.get_mut("value"){marshal(value);}
    forward(v)
}
fn decode<T:serde::de::DeserializeOwned>(v:Json)->Result<T,String>{
    let result=send(v);
    serde_json::from_str(&result).map_err(|_|result)
}
impl Display for Walked {
    fn fmt(&self,f:&mut Formatter)->fmt::Result{
        f.write_str(&send(json!({"op":"walk","value":self,"display":true})))
    }
}
impl Display for Fact {
    fn fmt(&self,f:&mut Formatter)->fmt::Result{f.write_str(self.name())}
}
impl<F:Display> Display for Claim<F> {
    fn fmt(&self,f:&mut Formatter)->fmt::Result{
        let mut v=json!(self.outcome);
        v["fact"]=json!(self.fact.to_string());
        v["detail"]=json!(self.detail);
        v["assumes"]=json!(self.assumes);
        f.write_str(&send(json!({"op":"claim","value":v,"display":true})))
    }
}
impl Display for Receipt {
    fn fmt(&self,f:&mut Formatter)->fmt::Result{
        let mut v=json!(self);
        v["display"]=json!(true);
        f.write_str(&send(v))
    }
}
type StaticName=&'static str;
