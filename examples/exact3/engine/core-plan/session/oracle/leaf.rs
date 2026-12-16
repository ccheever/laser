{
    let p=contract::compile(r#"component App:
  state title = "-"
  state other = "!"
  state size = 0
  state yes = false
  state words: string[] = []
  state parsed = some(1)
  action clean(input: string):
    title = input.trim()
    other = input.toLowerCase()
  action upper(input: string):
    title = input.toUpperCase()
    other = escapeHtml(input)
  action pieces(input: string, key: string):
    words = input.split(key)
    title = input.replaceAll(key, "[$&]")
  action section(input: string, first: number, last: number):
    title = input.slice(first, last)
    other = encodeURIComponent(input)
  action parse(input: string):
    parsed = parseNumber(input)
  action collect(items: number[], key: number):
    yes = items.includes(key)
    size = items.indexOf(key)
  action total(items: number[]):
    size = sum(items)
    title = items.join("|")
  action names(items: string[], key: string):
    yes = items.includes(key)
    title = items.join(key)
  view:
    text title
"#).unwrap();
    for input in ["", "  \t\r\n", "École", "ΣΟΣ", "Kİß", "字😀a", "\u{feff} A \u{2003}", "<&>'\""] {
        for id in 0..=1 {run(&p,id,&[Value::str(input)]);}
        for key in ["","a","😀"] {run(&p,2,&[Value::str(input),Value::str(key)]);}
        for (a,b) in [(-2.,12.),(0.,2.),(2.,-1.)] {
            run(&p,3,&[Value::str(input),Value::Number(a),Value::Number(b)]);
        }
    }
    for input in ["", " -1.25 ","1e-320","1e-500","-0","3.14","NaN","x","1e307","1e309"] {
        run(&p,4,&[Value::str(input)]);
    }
    for items in [&[][..],&[0.],&[1.,2.,3.],&[-0.,1.25,-3.5,2.],&[1e-8,1e21]] {
        let v=Value::list(items.iter().copied().map(Value::Number).collect());
        for key in [0.,1.,2.,-3.5] {run(&p,5,&[v.clone(),Value::Number(key)]);}
        run(&p,6,&[v]);
    }
    for items in [&[][..], &[""], &["one","字","two"],&["a","a","b"]] {
        let v=Value::list(items.iter().map(|s|Value::str(s)).collect());
        for key in ["","字","a"] {run(&p,7,&[v.clone(),Value::str(key)]);}
    }

    // Observe the stored bits through the session, including sign
    // changes at zero and reductions across multiple quadrants.
    let p=contract::compile(r#"component App:
  state x = 123
  state y = 124
  state values: number[] = []
  action wave(input: number):
    x = sin(input)
    y = cos(input)
  action limit(a: number, b: number):
    x = min(a, b)
    y = max(a, b)
  action build(count: number):
    values = range(count)
  view:
    text "ok"
"#).unwrap();
    let half=std::f64::consts::FRAC_PI_2;
    for x in [-0.,0.,f64::from_bits(1),-1e-310,1e-8,0.5,-0.75,
              half.next_down(),half,half.next_up(),-half,2.*half,3.*half,
              1000.,-1e7,1e21,1e200,f64::MAX,-f64::MAX] {
        run(&p,0,&[Value::Number(x)]);
    }
    for (a,b) in [(-0.,0.),(0.,-0.),(-0.,-0.),(0.,0.),(1.,1.),(-5.,3.),
                  (5.,-3.),(-1e-300,1e-300),(f64::MAX,-f64::MAX)] {
        run(&p,1,&[Value::Number(a),Value::Number(b)]);
    }
    for n in [0.,1.,2.,11.,18.] { run(&p,2,&[Value::Number(n)]); }

    let p=contract::compile(r#"component App:
  state text1 = "-"
  state text2 = "!"
  action show(x: number):
    text1 = x.toString()
    text2 = x.toFixed(2)
  action money(x: number):
    text1 = formatDecimal(x, 2)
    text2 = formatDecimal(x, 0)
  action truth(x: bool):
    text1 = x.toString()
  action precise(x: number):
    text1 = x.toFixed(0)
    text2 = x.toFixed(20)
  view:
    text text1
"#).unwrap();
    for x in [-0.,0.,1.125,1.005,-1.125,0.5,-0.5,1.2345678901234567,
              1e-7,1e-6,f64::from_bits(1),1e20,1e21,1e200,f64::MAX] {
        for id in [0,3] {run(&p,id,&[Value::Number(x)]);}
    }
    for x in [-0.,0.,-50.,0.5,2345.,-1234567.,1e20,1e21] {
        run(&p,1,&[Value::Number(x)]);
    }
    for bit in [false,true] { run(&p,2,&[Value::Bool(bit)]); }
}
