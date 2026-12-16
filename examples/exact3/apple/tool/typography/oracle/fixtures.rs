fn capture(source: &str) -> Result<exact_plan::Plan, contract::CompileError> {
    let result=contract::compile(source);
    match &result {
        Ok(plan) => {
            let view=views::project(plan);
            println!("{}",json!(["plan",source,hex(&view.nodes),hex(&view.bindings),
                                 selection::typography(plan)]));
        }
        Err(error) => println!("{}",json!(["frontend",source,format!("{error:?}")])),
    }
    result
}

fn emit(family: usize, stage: usize, index: usize, id:&str, value:Value, lines:usize) {
    println!("{}",json!(["reference",family,stage,index,id,value,lines]));
}

fn presented(family: usize, _name: &str, _source: String, cases: impl Fn(usize)->Vec<(String,Value)>,
             seeds:&[(&str,&str)], check:impl Fn(&Value)->Vec<String>, count:usize) {
    for stage in 0..3 {
        for (index,(id,v)) in cases(stage).into_iter().enumerate() {
            emit(family,stage,index,&id,v,0);
        }
    }
    schedule(family,cases(0).len(),seeds,count);
    if family==2 {
        let good=json!({"kern":0,"expectedKern":0,"labelTrackingDelta":0,
                         "kernelTrackingDelta":0,"expectedTrackingDelta":0});
        for key in ["kern","expectedKern","labelTrackingDelta","kernelTrackingDelta","expectedTrackingDelta"] {
            for v in [Some(0.),Some(1e-6),Some(-1e-6),Some(1e-6_f64.next_down()),
                      Some(WIDTH_TOLERANCE),Some(-WIDTH_TOLERANCE),Some(WIDTH_TOLERANCE.next_up()),None] {
                let mut row=good.clone();
                row[key]=json!(v);
                let bytes=doubles(&row,&["kern","expectedKern","labelTrackingDelta","kernelTrackingDelta","expectedTrackingDelta"]);
                println!("{}",json!(["spacing",hex(&bytes),mask(&check(&row),
                    &["kerning","browser-tracking labelTrackingDelta","browser-tracking kernelTrackingDelta"])]));
            }
        }
    } else {
        let good=json!({"italic":false,"expectedItalic":false,"numeric":true,"expectedNumeric":true,
            "underline":true,"expectedUnderline":true,"strike":false,"expectedStrike":false,
            "dynamic":true,"fontSize":0,"expectedFontSize":0,"digitAdvances":vec![1.;10]});
        let fields=["italic","expectedItalic","numeric","expectedNumeric","underline","expectedUnderline","strike","expectedStrike"];
        let mut rows=vec![good.clone(),Value::Null];
        for key in fields {
            for value in [Value::Null,json!(true),json!(false)] {
                let mut row=good.clone();
                row[key]=value;
                rows.push(row);
            }
        }
        for size in [1e-6,-1e-6,1e-6_f64.next_down(),17.,33.,0.] {
            let mut row=good.clone();
            row["fontSize"]=json!(size);
            rows.push(row);
        }
        for digits in [json!([]),json!(vec![0.;10]),json!(vec![-1.;10]),json!(vec![1.;9]),json!(vec![1.;11]),Value::Null] {
            let mut row=good.clone();
            row["digitAdvances"]=digits;
            rows.push(row);
        }
        for i in 0..10 {
            let mut row=good.clone();
            row["digitAdvances"][i]=if i==3 {Value::Null} else {json!(2.)};
            rows.push(row);
        }
        for row in rows {
            let flags:Vec<u8>=fields.iter().map(|k|match row[*k].as_bool(){None=>0,Some(false)=>1,Some(true)=>2}).collect();
            let advance:Vec<u8>=row["digitAdvances"].as_array().into_iter().flatten()
                .flat_map(|x|x.as_f64().unwrap_or(f64::NAN).to_le_bytes()).collect();
            println!("{}",json!(["ink",hex(&flags),hex(&doubles(&row,&["fontSize","expectedFontSize"])),
                hex(&advance),mask(&check(&row),&["italic","numeric","underline","strike","font-size","numeric-advances"])]));
        }
    }
}

fn paragraph_inputs(lines:usize)->Vec<Value>{
    let row=json!({"inkLineCount":lines,"numberOfLines":2,"expectedNumberOfLines":2,
                   "lineBreakMode":4,"expectedLineBreakMode":4});
    let mut rows=vec![row.clone(),Value::Null];
    for key in ["inkLineCount","numberOfLines","expectedNumberOfLines","lineBreakMode","expectedLineBreakMode"] {
        for v in [Value::Null,json!(7)] {
            let mut r=row.clone();
            r[key]=v;
            rows.push(r);
        }
    }
    rows
}

fn paragraph_record(lines:usize,row:&Value, errors:&[String]){
    println!("{}",json!(["paragraph",lines,row["inkLineCount"].as_u64().unwrap_or(u64::MAX),
        hex(&exact(&row["numberOfLines"])),hex(&exact(&row["expectedNumberOfLines"])),
        hex(&exact(&row["lineBreakMode"])),hex(&exact(&row["expectedLineBreakMode"])),
        mask(errors,&["inkLineCount","numberOfLines","lineBreakMode"])]));
}
