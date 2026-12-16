fn kind_value(ty:&str,raw:&str){
    let value:Value=serde_json::from_str(raw).unwrap();
    let (answer,requests)=crate::import::dtcg::kinds::sample(ty,&value);
    let mut b=Vec::new();
    field(&mut b,ty);
    for (candidate,reply) in requests {
        field(&mut b,&candidate);
        if let Some(s)=reply{u(&mut b,1+s.len() as u32);b.extend(s.as_bytes());}
        else{u(&mut b,0);}
    }
    let mut result=Vec::new();
    match answer{
        Some(Ok(v))=>{u(&mut result,0);result.extend(v.as_bytes());}
        Some(Err(m))=>{u(&mut result,1);result.extend(m.as_bytes());}
        None=>u(&mut result,3),
    }
    bytes(17,raw,&b,&result);
}

fn kind_inputs(){
    for ty in ["dimension","borderRadius","spacing","letterSpacing","number","lineHeights","fontWeight","fontWeights",
               "fontFamily","fontFamilies","duration","cubicBezier","shadow","boxShadow","typography","color","nonsense"]{
        for raw in ["null","true","{}","[]","12","-1","-0.0","1.25",r#"" 12 ""#,r#"" ""#,r#"" red ""#,
                    r#"{"unit":"px","value":12}"#,r#"{"a":[1,2.0,true,null,{"q":"\t"}],"x":"A\"B"}"#]{
            kind_value(ty,raw);
        }
    }
    for ty in ["dimension","number","lineHeights","fontWeight"] {
        for raw in ["18446744073709551615","-9223372036854775808","1.2e30","1.234567891","0.000000001",
                    r#"{"value":0,"unit":"%"}"#,r#"{"value":125,"unit":"%"}"#,r#"{"value":"125","unit":"%"}"#,r#"{"value":100,"unit":"%px"}"#,r#"{"value":"7","unit":"px"}"#,
                    r#"{"value":-2.25,"unit":"REM"}"#,r#"{"value":0,"unit":null}"#]{
            kind_value(ty,raw);
        }
        for v in ["1e3"," +0.5 ","1e9px","1.","%"," 25 % ","0.000000012","1 2","4.3.2","NaN","+inf","-inf",
                  "Medium","Bold","uLtRa_black","  X A Y  ","normal","light","0","0.0","1.2e-9"]{
            kind_value(ty,&serde_json::json!(v).to_string());
        }
    }
    for name in ["thin","hairline","Extra Light","ultra-light","light","regular","book","normal","medium",
                 "semi bold","demi.bold","BOLD","extra-bold","ultra bold","black","heavy","extra_black","ultraBLACK",
                 "SemiBold9","ExtraordinarilyBlack","élève", "x-Y"]{
        kind_value("fontWeights",&serde_json::json!(name).to_string());
    }
    for ty in ["fontFamilies","fontFamily"] {
        for s in ["", " ", "System UI"," Fira   Sans  ","Fira 2","Foo, bar","Times_New","1Sans","0e","9lives","Times Nº ๑","棠 心",
                  "a\u{2007}b","a\tb","a\u{0081}","a\\b","\"a\"","🙃","a+b","a.2","ß","-1"]{
            kind_value(ty,&serde_json::json!(s).to_string());
        }
        for raw in [r#"["A","X, Y","Ω Σ"]"#,r#"["", "u"]"#,r#"["x",0]"#,r#"[0,"\n"]"#,r#"["\"X\""]"#]{
            kind_value(ty,raw);
        }
    }
    for raw in [r#"{"unit":"s"}"#,r#"{"value":"long","unit":"ms"}"#,r#"{"value":0.25}"#,r#"{"value":0.25,"unit":"s"}"#,r#"{"value":4,"unit":"ms"}"#,r#"{"value":-2,"unit":"MS"}"#,r#"" 12ms ""#]{
        kind_value("duration",raw);
    }
    for raw in ["85899345929","[0,1,-1,0.8]","[0,0,1]","[0,0,1,1,0]",r#"[true,1,2,3]"#,r#"" ease-in ""#]{
        kind_value("cubicBezier",raw);
    }
    for space in ["oklch","oklab","lab","lch","hsl","hwb","srgb","srgb-linear","display-p3","a98-rgb","prophoto-rgb",
                  "rec2020","xyz-d50","xyz-d65","unknown",""]{
        for parts in [serde_json::json!([0.5,0.1,0]),serde_json::json!([1,"none",-1.0]),serde_json::json!([]),
                      serde_json::json!([true,null,"None"]),serde_json::json!([0.01,0.4,0.85,1])]{
            let c=serde_json::json!({"colorSpace":space,"components":parts,"alpha":0.5,"hex":"#abcdff"});
            kind_value("color",&c.to_string());
        }
    }
    for space in ["OKLCH","Display-P3","srgb","lab"]{
        for parts in [serde_json::json!([1,0,0]),serde_json::json!([true,0,0]),serde_json::json!(["None",0,0])]{
            kind_value("color",&serde_json::json!({"colorSpace":space,"components":parts}).to_string());
        }
    }
    for hex in ["#abc","#aabbcc","#12345678","rgb(0 0 0)","blue","bad"]{
        for alpha in [0.0,0.1,0.3,0.5,0.99,1.0,3.0,-5.0]{
            kind_value("color",&serde_json::json!({"hex":hex,"alpha":alpha}).to_string());
        }
        kind_value("color",&serde_json::json!(hex).to_string());
    }
    for raw in [r##"{"x":0}"##,r##"{"offsetX":1,"offsetY":0}"##,r##"{"x":2,"y":0,"blur":0}"##,
                r##"{"x":2,"offsetX":3,"offsetY":4,"blur":"4px","spread":-1,"inset":true,"color":"#123"}"##,
                r##"{"x":null,"y":"a","blur":1,"color":"#bbb"}"##,
                r##"{"type":"innerShadow","x":0,"y":1,"blur":2,"color":"bad"}"##,
                r##"[{"x":0,"y":1,"blur":2,"color":"#123"},{"x":3,"y":1,"blur":2,"color":{"hex":"#abcdef","alpha":0.5}}]"##]{
        kind_value("shadow",raw);
    }
    for raw in [r#"{"fontSize":12}"#,r#"{"fontSize":1,"letterSpacing":"1e-50px"}"#,
                r#"{"fontSize":13,"lineHeight":"1.25","textDecoration":[]}"#,
                r#"{"fontSize":18,"lineHeight":"1.25","fontStyle":"italic"}"#]{
        kind_value("typography",raw);
    }
    for field in ["letterSpacing","paragraphSpacing","paragraphIndent","textCase","textDecoration","fontStyle",
                  "fontWeight","fontSize","lineHeight","fontFamily"]{
        for raw in ["0","-1","true","null",r#"" 0.0abc ""#,r#""none""#,r#""italic""#,r#""normal""#,r#""bold""#,
                    r#""125%""#,r#"{"unit":"%","value":125}"#,r#"{"unit":"px","value":0}"#,r#"["Open Sans","serif"]"#]{
            let mut obj=serde_json::json!({"fontSize":12,"fontFamily":"A, B","fontWeight":400,"fontStyle":"italic"});
            obj[field]=serde_json::from_str(raw).unwrap();
            kind_value("typography",&obj.to_string());
        }
    }
}
