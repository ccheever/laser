"""Construct every owned Rust layout for the stock and adapted drivers."""
from adapter.rows import variant
from schema import definitions
from routes import scalar

samples = {
    "ParamValue": "ParamValue::Number(1.25)",
    "Expr": "Expr::None(Span::default())",
    "SyntaxError": 'SyntaxError {id:"test", message:"error".into(), span:Span::default()}',
    "usize": "usize::try_from(u32::MAX).unwrap()",
    "u32": "u32::MAX", "u16": "u16::MAX", "i32": "i32::MIN",
    "bool": "true", "f64": "-1.25", "String": '"x".into()',
}

print('fn layouts() { use contract_syntax::members::*;')
n = steps = 0
for t, name, variants in definitions():
    for tag, (v, style, fields) in enumerate(variants):
        args = []
        for key, ty in fields:
            value = samples.get(ty.removeprefix("crate::"), "Default::default()")
            args.append(value if style == "tuple" else f"{key}: {value}")
        sample = variant(name, v, style, args)
        samples.setdefault(name, sample)
        print(f"let item = {sample};")
        key = f"cs_member_put/{t}/{tag}"
        call = "contract_syntax::transfer::through(item.clone())"
        if scalar(fields) is not None:
            print(f'#[cfg(adapted)] assert_eq!(checked("{key}", || {call}), item);')
        else:
            print(f"#[cfg(adapted)] assert_eq!({call}, item);")
            reason = "invalid K handle" if fields else "invalid K row"
            print(f'#[cfg(all(adapted,trace))] rejected("{key}", "{reason}", || {{ {call}; }});')
        if name == "Step":
            print(f'let kind = checked("cs_step_kind/{tag}", || item.kind());')
            print(f'assert_eq!(kind, Step::KINDS[{tag}]);')
            print(r'println!("kind\t' + str(tag) + r'\t{}", hex(kind));')
            steps += 1
        else:
            print("let _ = item;")
        n += 1
print(f'assert_eq!(Step::KINDS.len(), {steps});')
print(f'eprintln!("{n} layouts, {steps} step kinds"); }}')
