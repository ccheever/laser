fn resolver_inputs(){
    for raw in [
        r##"{"resolutionOrder":[{"name":"mode","contexts":{"Dark":[],"Light":[],"other":[]}}]}"##,
        r##"{"resolutionOrder":[{"sources":[{"sources":[{"$ref":"#/sets/x"},{"$ref":"#/sets/x"}]}]}],"sets":{"x":{"sources":[{"value":true}]}}}"##,
        r##"{"resolutionOrder":[]}"##,
        r##"{"resolutionOrder":null}"##,
        r##"{"resolutionOrder":[{}]}"##,
        r##"{"resolutionOrder":[{"sources":[]}]}"##,
        r##"{"resolutionOrder":[{"name":"Named","sources":true}]}"##,
        r##"{"resolutionOrder":[{"contexts":{}}]}"##,
        r##"{"resolutionOrder":[{"name":"length","contexts":null}]}"##,
        r##"{"resolutionOrder":[{"contexts":{"abc":[]},"default":false}]}"##,
        r##"{"resolutionOrder":[{"contexts":{"abc":[]},"default":"missing"}]}"##,
        r##"{"resolutionOrder":[{"contexts":{"red":{}}}]}"##,
        r##"{"resolutionOrder":[{"name":"palette","contexts":{"c":[],"b":[],"a":[]},"default":"c"}]}"##,
        r##"{"resolutionOrder":[{"name":"scheme","contexts":{"LIGHT":[{"x":{"value":"light"}}],"dark":[{"x":{"value":"dark"}}]},"default":"dark"}]}"##,
        r##"{"resolutionOrder":[{"$ref":"#/sets/a"}],"sets":{"a":{"sources":[{"z":{"value":0}},{"$ref":"#/sets/b"}]},"b":{"sources":[{"y":{"$value":"two"}}]},"c":{"x":{"value":1}}}}"##,
        r##"{"resolutionOrder":[{"sources":[{"$ref":"#/sets/a~1b"}]}],"sets":{"a/b":{"sources":[{"$value":"read"}]},"a":{"value":1}}}"##,
        r##"{"resolutionOrder":[{"sources":[{"$ref":"#/sets/a"}]}],"sets":{"a":{"sources":[{"$ref":"#/sets/a"}]}}}"##,
        r##"{"resolutionOrder":[{"$ref":"#/sets/a"}],"sets":{"a":{"sources":[{"$ref":"#/sets/b"}]},"b":{"sources":[{"$ref":"#/sets/a"}]}}}"##,
        r##"{"resolutionOrder":[{"sources":[{"$extends":"{missing}"}]}]}"##,
        r##"{"resolutionOrder":[{"sources":[{"$ref":"../a.json#/missing"}]}]}"##,
        r##"{"resolutionOrder":[{"$ref":"../a.json#/mode"}]}"##,
        r##"{"resolutionOrder":[{"$ref":"../a.json#/mode","sources":[{"$ref":"local.json"}]}]}"##,
        r##"{"resolutionOrder":[{"$ref":"../a.json#/mode","contexts":{"b":[{"$ref":"other.json"}]}}]}"##,
        r##"{"resolutionOrder":[{"$ref":"../absent"}]}"##,
        r##"{"resolutionOrder":[{"$ref":"../a.json#/empty"}]}"##,
        r##"{"resolutionOrder":[],"sets":{"a":{"$ref":"absent"},"b":{"$ref":"../../bad"},"c":{"sources":[{"value":1},{"$extends":"{missing}"}]},"d":{"value":4}}}"##,
        r##"{"resolutionOrder":[],"sets":{"a":{"sources":[{"$ref":"#/sets/b"}]},"b":{"value":2},"q":{"sources":[{"$ref":"#/sets/q"}]}}}"##,
        r##"{"resolutionOrder":[{"name":"A","contexts":{"x":[{"value":1}],"y":[{"value":2}]}}],"sets":{"unused":{"value":1}}}"##,
        r##"{"resolutionOrder":[{"$ref":"#/modifiers/Alt","default":"B"}],"modifiers":{"Alt":{"name":"Ignored","contexts":{"A":[],"B":[{"$ref":"local.json"}]}}}}"##,
    ] {
        readings(&[("package/root.json",raw),("a.json",r##"{"mode":{"sources":[{"$ref":"other.json"}]},"empty":{}}"##),
                   ("other.json",r##"{"x":{"$value":1}}"##),("package/local.json",r##"{"y":{"value":true}}"##)]);
    }
    for n in [16,17] {
        let mut leaf=serde_json::json!({"x":{"value":5}});
        for _ in 0..n {leaf=serde_json::json!({"sources":[leaf]});}
        let doc=serde_json::json!({"resolutionOrder":[{"sources":[leaf]}]}).to_string();
        readings(&[("deep",&doc)]);
    }
}
