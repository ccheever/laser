// Curate the singleton-child, region, dialog and arity branches independently
// of the K child index. Nonzero offsets expose adjacent-row reads.
fn shape_plan_case(i: u32, check: impl Fn(u32, &[u32], &[&str], &str)) {
    let none = u32::MAX;
    let mode = i % 24;
    let arm = if mode == 1 { none } else { 1 };
    let first = i.wrapping_mul(37);
    let count = (i / 24) % 9;
    let mut nodes = vec![
        [4, none, arm, 1, 0, 0, 0, 0],
        [5, 0, arm, 0, 0, 0, 1, 1],
        [6, 1, arm, 0, 0, 0, 0, 0],
    ];
    let mut parent = none;
    let mut baked = none;
    let mut event = 7;
    let mut params = count;
    match mode {
        2 => nodes[0][0] = 5,
        3 => nodes[1][1] = none,
        4 => nodes[2][1] = none,
        5..=7 => nodes.push([8, mode-5, arm, 0, 0, 0, 0, 0]),
        8..=10 => parent = mode-8,
        11 => baked = 0,
        12 => nodes[1][7] = 0,
        13 => nodes[1][7] = 2,
        14 => event = 6,
        15 => params += 1,
        16 => params = count.wrapping_sub(1),
        17 => nodes[2][2] = 0,
        18 => (), // a dialog handler
        19 => parent = 0, // component region
        20 => baked = 1,
        21 => nodes.push([5, 0, 0, 0, 0, 0, 0, 0]),
        22 => nodes.push([4, none, arm, 0, 0, 0, 0, 0]),
        _ => (),
    }
    let mut a = vec![0;9];
    a[7] = 4;
    a[8] = 7;
    for row in nodes { a.extend(row); }
    a[0] = a.len() as u32 - 9;
    a.extend([2, parent, arm, 0, 0, 0, 0, 0, 0, 2]);
    a[1] = a.len() as u32 - 9;
    a.extend([0,0]);
    a[2] = a.len() as u32 - 9;
    a[3] = a[2];
    a.extend([8,0,0,0, event,1,first,count, 7,0,0,0]);
    a[4] = a.len() as u32 - 9;
    a.extend([0,0,0,0,0, 1,0,params,0,0]);
    a[5] = a.len() as u32 - 9;
    a.push(baked);
    a[6] = a.len() as u32 - 9;
    a.extend([2, if mode == 18 {1} else {0}]);
    let answer = if (2..=18).contains(&mode) {
        String::new()
    } else {
        format!("0,1,2,1,{first},{count};")
    };
    check(66,&a,&[if mode==19 {"\x01"} else {"\0"}],&answer);
}

fn shape_values(i: u32, raw: &str, check: impl Fn(u32, &[u32], &[&str], &str)) {
    use serde_json::{json, Value};
    let parsed = serde_json::from_str::<Value>(raw);
    let literal = match &parsed {
        Ok(Value::String(_)) => format!("S{}",parsed.as_ref().unwrap()),
        Ok(value) => format!("V{value}"),
        Err(_) => "X".into()
    };
    check(67,&[],&[raw],&literal);
    let val = parsed.unwrap_or(Value::Null);
    let id = (i%2==0).then(||json!(format!("t{i}\n")));
    let mut row = vec![json!(i),json!(10),json!(22),json!(31),json!(id),json!(4)];
    let mut data = vec![id.as_ref().map(Value::to_string).unwrap_or_default()];
    for n in 0..i%3 {
        let arg = if n==0 {val.clone()} else {json!("</script>")};
        data.push(arg.to_string());
        row.push(arg);
    }
    let row = Value::Array(row);
    let record = row.to_string();
    check(68,&[i,10,22,31,4],&data.iter().map(String::as_str).collect::<Vec<_>>(),&record);
    check(69,&[2,1],&[&record,"[]","[1]"],&json!([[row,[]],[[1]]]).to_string());
    check(70,&[1,2,i,0,1,3],&["",&val.to_string()],&json!([[1,2,i,false,null],[0,1,3,true,val]]).to_string());
}
