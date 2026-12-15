"""Construct every owned Rust layout for the stock and adapted drivers."""
from adapter.rows import variant
from schema import definitions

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
for _, name, variants in definitions():
    for tag, (v, style, fields) in enumerate(variants):
        args = []
        for key, ty in fields:
            value = samples.get(ty.removeprefix("crate::"), "Default::default()")
            args.append(value if style == "tuple" else f"{key}: {value}")
        sample = variant(name, v, style, args)
        samples.setdefault(name, sample)
        print(f"let item = {sample};")
        print("#[cfg(adapted)] assert_eq!(contract_syntax::transfer::through(item.clone()), item);")
        if name == "Step":
            print(f'assert_eq!(item.kind(), Step::KINDS[{tag}]);')
            print(r'println!("kind\t' + str(tag) + r'\t{}", hex(item.kind()));')
            steps += 1
        else:
            print("let _ = item;")
        n += 1
print(f'assert_eq!(Step::KINDS.len(), {steps});')
print(f'eprintln!("{n} layouts, {steps} step kinds"); }}')
