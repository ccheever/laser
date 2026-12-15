"""Add observation points in the scratch harvester only.

The before/after applications compile without them. Keep the original
return expressions intact. Record which handler the Rust function
actually entered and which argument policy it used.
"""
def instrument(src):
    path=src/"calls.rs"
    code=path.read_text()
    i=code.index("pub(super) fn infer_call")
    j=code.index("pub(crate) const CAPTURE")
    body=code[i:j]
    def put(key,text):
        nonlocal body
        assert body.count(key)==1,key
        body=body.replace(key,text+key)
    for key,k in [
        ("for arg in args {",1),("return ids::infer_format_id",2),
        ("routes::expand_path",3),("return strings::check_call",4),
        ("return t;",5),("return records::infer_record",6),
        ("for (i, (arg, want))",7),('return err(\n                "type-arity",\n                checks::call_arity(name',8),
        ("component::action_call",9),("lists::infer_call",10),
        ("crate::account::other",13)]:
        put(key,f"crate::harvest::inv::handler({k},name,args,scope,shapes);\n")
    put('routes::not_the_router',"""crate::harvest::inv::handler(if (f.min_arity()..=f.params().len()).contains(&args.len()){11}else{12},name,args,scope,shapes);
""")
    put('format!("{}{optional}", checks::roster_spelling(f, spec))',
        """crate::harvest::record("return",&[0,i as u32,f.min_arity()as u32],name,checks::roster_spelling(f,spec),"","",0,format!("{}{optional}",checks::roster_spelling(f,spec)).as_bytes());
""")
    def arg(k,data):
        return f"crate::harvest::inv::parameter({k},name,args,i,arg,spec,{data});\n"
    put('if let Expr::Str(..) = arg {',arg('if matches!(arg,Expr::Str(..)){3}else{2}',"Some(range)"))
    put('literals::currency_code(args, span)?;\n                    given.push',arg(4,"None"))
    put('if matches!(arg, Expr::Number(..)) {','')
    body=body.replace('if matches!(arg, Expr::Number(..)) {','if matches!(arg, Expr::Number(..)) {'+arg(2,"Some(range)"))
    body=body.replace('if let Some(range) = spec.split_once("..=") {','if let Some(range) = spec.split_once("..=") {'+arg(2,"Some(range)"))
    put('let spec = spec\n', 'let raw_spec=spec;\n')
    put('literals::literal_argument', '''crate::harvest::record("spec",&crate::harvest::input::spec_arg(i,arg),name,raw_spec,crate::harvest::input::style(args),"",1,spec.as_bytes());
''')
    put('let t = infer(arg, scope, shapes)?;\n            given.push',arg(0,"None"))
    put('if f == Stdlib::FormatNumber {', '''crate::harvest::inv::result(name,f,&given);
''')
    path.write_text(code[:i]+body+code[j:])

def refinement(src):
    path=src/"calls.rs"
    s=path.read_text()
    lo=s.index("fn each_call")
    hi=s.index("pub(super) fn refine")
    part=s[lo:hi]
    def mark(op,arm=0):
        return f'crate::harvest::flows::mark({op},stmt,{arm});'
    part=part.replace("let ty = infer(expr",mark(1)+"let ty = infer(expr")
    part=part.replace("=> out.push((stmt, scope.clone())),","=> {"+mark(2)+"out.push((stmt,scope.clone()))},")
    part=part.replace("scope.push_write_id",mark(3)+"scope.push_write_id")
    part=part.replace("let kind = crate::match_arms",mark(6)+"let kind = crate::match_arms")
    part=part.replace("for arm in arms {","for (slot,arm) in arms.iter().enumerate() {")
    for key,op,j in [("then",4,0),("otherwise",4,1),("&some.1",5,0),("none",4,1),("&arm.body",7,"slot")]:
        line=next(l.strip() for l in part.splitlines() if l.strip().startswith(f"each_call({key},"))
        part=part.replace(line,mark(op,j)+line+mark(8,j))
    s=s[:lo]+part+s[hi:]
    rename="crate::harvest::flows::"
    def put(key,text):
        nonlocal s
        assert s.count(key)==1,key
        s=s.replace(key,text+key)
    s=s.replace("if !has_call(&c.actions[ai].body) {","if !has_call(&c.actions[ai].body) {"+rename+"flow(&c.actions[ai].body,shapes,false);")
    put("let mut refined = Vec::new();",rename+"flow(&c.actions[ai].body,shapes,true);\n")
    put("for (i, arg) in given.iter().enumerate()",rename+"window(args.len(),ct.actions[ci].len(),*authored,captures,*curried,given.len(),from);\n")
    put("if contains_action(&t)", "let mut q=crate::harvest::input::eligibility(&t,&ct.actions[ci][at],contains_action(&t),c.actions[ci].params[at].ty.is_some());\n")
    anchor="&& ct.actions[ci][at].contains_list_maximum())\n                    {"
    assert anchor in s
    s=s.replace(anchor,anchor+rename+"decision(&q,0);")
    put("if let Some(u) = ct.actions[ci][at].unify(&t)",rename+"decision(&q,2);\n")
    put("if ct.actions[ci][at] != u", "q[5]=(ct.actions[ci][at]!=u)as u32;"+rename+"decision(&q,q[5]);\n")
    put("refined.sort_unstable();","let before=refined.clone();\n")
    put("for ci in refined {",rename+"refresh(c.actions.len(),&before,&refined);\n")
    path.write_text(s)
