fn studio_inputs(){
    for raw in [
        r##"{"$themes":{"one":{"name":"A"}},"a":{"value":1}}"##,
        r##"{"$themes":[{"name":123,"group":false},{"name":"A"}]}"##,
        r##"{"$themes":[{"selectedTokenSets":["x","enabled"]}],"x":{"value":1}}"##,
        r##"{"$themes":[{"selectedTokenSets":{"x":"source"}},{"name":"A","selectedTokenSets":true}]}"##,
        r##"{"$themes":[],"$metadata":{"tokenSetOrder":{"z":"b"}},"a":{"value":1},"b":{"value":2}}"##,
        r##"{"$themes":[],"base":{"$type":"number","a":{"$value":2}},"extra":{"x":{"value":0}}}"##,
        r##"{"$themes":null,"a":{"$value":null},"b":{"$value":false},"$other":{"$value":1}}"##,
        r##"{"$themes":[null],"b":{"$value":2}}"##,
        r##"{"$themes":[{"name":"A","selectedTokenSets":{"b":"source","a":"disabled"}}],"a":{"x":{"value":1}},"b":{"$value":1},"c":{}}"##,
        r##"{"$themes":[{"name":"A"},{"name":"B"}],"base":{"value":1}}"##,
        r##"{"$themes":[{"name":"a"},{"name":"A"}],"a":{}}"##,
        r##"{"$themes":[{"group":"brand","name":"Primary","selectedTokenSets":{"base":"enabled","a":"source"}},{"group":"accent","name":"Accent","selectedTokenSets":{"base":"source","b":"on"}},{"group":"brand","name":"Other","selectedTokenSets":{"base":"enabled","b":"enabled"}}],"base":{"x":{"value":1}},"a":{"value":false},"b":{"value":"red"},"$metadata":{"tokenSetOrder":["a","base","b"]}}"##,
        r##"{"$themes":[{"name":"LIGHt","selectedTokenSets":{"b":"enabled"}},{"name":"Dark","selectedTokenSets":{"a":"enabled"}}],"a":{"value":1},"b":{"value":2}}"##,
        r##"{"$themes":[{"name":"One","group":"g1","selectedTokenSets":{"x":"enabled"}},{"name":"Two","group":"g2","selectedTokenSets":{"x":"source"}}],"x":{"value":1}}"##,
        r##"{"$themes":[{"name":"One"},{"name":"One"}]}"##,
        r##"{"$themes":[{"name":"A"},{"name":"A"},{}]}"##,
        r##"{"$themes":[{"name":"A","group":"X"},{"name":" ","group":"X"}]}"##,
        r##"{"$themes":[{"name":"A","group":"X"},{"name":"A","group":"X"}]}"##,
        r##"{"$themes":[],"$metadata":{"tokenSetOrder":[null,"b","a","b",2]},"a":{"value":"a"},"b":{"value":"b"}}"##,
        r##"{"$themes":[],"$metadata":{"tokenSetOrder":["b","a","p/b"]},"p/a":{"value":1},"p/b":{"value":2}}"##,
        r##"{"$themes":[],"broken":{"$extends":"#/gone"}}"##,
        r##"{"$themes":[{"selectedTokenSets":{"":{"enabled":true}}}],"":{"value":2}}"##,
        r##"{"$themes":[],"resolutionOrder":{},"x":{"value":true}}"##,
    ]{readings(&[("studio.json",raw)]);}
    let t=r##"[{"name":"Base","selectedTokenSets":{"a":"enabled","b":"source","dir/z":"enabled"}}]"##;
    let m=r##"{"tokenSetOrder":["z","b","a"]}"##;
    let a=r##"{"x":{"$value":1}}"##;
    let b=r##"{"y":{"$value":2}}"##;
    readings(&[("a.JSON",a),("b.json",b),("$themes.json",t),("dir/z.json",b),("$metadata.json",m),("p/$ignore.json",b)]);
    readings(&[("dir/a.JSON",a),("dir/b.json",b),("x/$themes.JSON","[]"),("other/a.json",b),("meta/$metadata.json",m)]);
    readings(&[("a.json",a),("dir/b.json",b),("$themes",t),("$other.json",a)]);
    readings(&[("ordinary",a),("$themes.json",t),("side",b),("set.json",r#"{"$themes":[]}"#)]);
    readings(&[("theme.json",r#"{"$themes":[]}"#),("resolver",r#"{"resolutionOrder":[]}"#),("$themes",t)]);
    for n in [64,65] {
        let v=serde_json::json!({"$themes":(0..n).map(|i|serde_json::json!({"name":i.to_string()})).collect::<Vec<_>>()});
        readings(&[("many",&v.to_string())]);
    }
}
