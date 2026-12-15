# Keep the pin's type declarations, view accessors and tests. The derived
# decoders marshal K's output back into the Rust return types.
text=text.replace('Serialize)]','Serialize, serde::Deserialize)]')
text=text.replace('#[serde(skip_serializing_if', '#[serde(default, skip_serializing_if')
text=text.replace("validator: &'static str,",'''#[serde(deserialize_with = "static_validator")]
    validator: StaticName,''')
text=replace(text,'of(','''decode(json!({"op":"evidence","value":{"kind":"of","walk":walked}})).unwrap()''')
text=replace(text,'with_test_contract(','''decode(json!({"op":"replay","inputs":self.inputs,"recorded":self.inputs,"checkpoint":self.checkpoint,
            "walk":0,"session":0,"test":{"source":source,"inputs":inputs,"checkpoint":checkpoint}}))''')
text=replace(text,'observed<','''decode(json!({"op":"replay","inputs":first.0,"recorded":again.0,"first":true,"again":first.1==&again.1,"checkpoint":checkpoint}))''')
text=replace(text,'replayed(','''decode(json!({"op":"replay","inputs":self.inputs,"walk":walk,"session":session,"checkpoint":checkpoint,"recorded":recorded}))''')
text=replace(text,'with_scope(','''decode(json!({"op":"receipt","app":app,"world":world,"scope":scope,"claims":claims,"properties":properties,"deferred_obligations":deferred_obligations}))''')
text=replace(text,'host_unavailable(','''decode(json!({"op":"unavailable","app":app,"scope":scope,"reason":reason.into()})).unwrap()''')
text=replace(text,'for_game_lane(','''decode(json!({"op":"game","app":game,"pin":pinned_digest,"legs":legs,"deferred_obligations":deferred_obligations})).unwrap()''')
text=replace(text,'exit_ok(','''let mut v=json!(self);
        v["exit"]=json!(true);
        send(v)=="true"''')
text=replace(text,'assuming(','''let v=json!({"op":"claim","value":{"fact":"","verdict":"unknown","detail":"","obligation":"",
            "assumes":self.assumes,"assuming":assumptions}});
        self.assumes=decode::<Claim<String>>(v).unwrap().assumes;
        self''')
# Keep the generic Display bound; format its fact as the wire name.
a=text.index('impl Display for Walked')
b=text.index('#[cfg(test)]',a)
text=text[:a]+(here/'display.rs').read_text()+'\n'+text[b:]
