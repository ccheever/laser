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
}
