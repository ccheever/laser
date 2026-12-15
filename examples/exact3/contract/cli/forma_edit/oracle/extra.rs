#[test]
fn fe_boundary_inputs(){
    for v in [
        json!(null),json!([]),json!([null]),json!([{}]),json!([{"op":"restore"}]),
        json!([{"op":"set-dial","file":false}]),json!([{"op":"set-dial","name":42}]),
        json!([{"op":"set-dial","name":null}]),json!([{"op":"set-token","name":"n","when":4}]),
        json!([{"op":"set-param","name":"n","when":[null]}]),
        json!([{"op":"set-param","name":"n","when":[{"axis":"a"}]}]),
        json!([{"op":"add-axis","name":"n","under":"no"}]),
        json!([{"op":"add-axis","name":"n","values":[false]}]),
        json!([{"op":"add-token","name":"n","value":"a","meta":[2]}]),
        json!([{"op":"add-token","name":"n","value":"a","whens":true}]),
        json!([{"op":"add-token","name":"n","value":"a","whens":[{"value":"z","comment":9}]}]),
        json!([{"op":"set-token","name":"n","value":"a","comment":42}]),
        json!([{"op":"set-dial","name":"x","value":"y"},{"op":"remove-token"}]),
        json!([{"op":"set-dial","name":"x","value":"y","file":"a"},
               {"op":"set-token","name":"n","value":"v","comment":"// hi","when":[{"axis":"a","value":"z"}]},
               {"op":"unset-token-when","name":"n"},
               {"op":"add-token","name":"a","value":"b","kind":"color","meta":["a=b","c=d"],
                "whens":[{"when":[{"axis":"a","value":"b"}],"value":"v","comment":"hey"},{"value":"v2"}],"before":"x"},
               {"op":"rename-token","from":"a","to":"b"},{"op":"remove-token","name":"n"},
               {"op":"add-axis-value","axis":"a","value":"b","before":"c"},
               {"op":"add-axis","name":"n","values":["a","b"],"under":"scheme=dark"},
               {"op":"add-axis","name":"a"},{"op":"set-param","name":"n","value":"v"},
               {"op":"unset-param","name":"p"},{"op":"remove-axis-value","axis":"a","value":"b"}]),
        json!([{"op":"x".repeat(1011)}]),json!([{"op":"é".repeat(506)}]),
    ] {let _=parse_ops(&v,"default.forma");}
}
