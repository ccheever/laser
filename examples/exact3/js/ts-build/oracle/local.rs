use exact_module_schema::{EnumDecl, FieldDecl, ShapeDecl, TypeRef};
use std::fmt::Write;
struct ModuleSchema {
    shapes: Vec<ShapeDecl>,
    enums: Vec<EnumDecl>,
    operations: Vec<Op>,
}
struct Op {
    name: String,
    args: Vec<FieldDecl>,
    result: TypeRef,
}
fn field(name: &str, ty: TypeRef) -> FieldDecl {
    FieldDecl {
        name: name.into(),
        ty,
        optional: name == "payload",
        doc: String::new(),
    }
}
fn shape(name: &str, fields: Vec<FieldDecl>) -> ShapeDecl {
    ShapeDecl {
        name: name.into(),
        fields,
        doc: String::new(),
    }
}
fn named(name: &str) -> TypeRef {
    TypeRef::Named { name: name.into() }
}
fn list(t: TypeRef) -> TypeRef {
    TypeRef::List {
        item: Box::new(t),
        max_len: None,
    }
}
fn optional(t: TypeRef) -> TypeRef {
    TypeRef::Option { inner: Box::new(t) }
}
fn bytes_ty() -> TypeRef {
    TypeRef::Bytes { max_bytes: None }
}

fn main() {
    println!("from \"local.lsrk\" import ts_generate, ts_bridge, ts_local, ts_stage_local");
    for (i, body) in [BRIDGE_TS, BROWSER_TS].iter().enumerate() {
        println!("fn test_bridge{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()",body.len());
        println!("  if ts_bridge(browser:{},edit dst:dst.as_mut_slice().take_mut({}))!= -1: return false",i==1,body.len()-1);
        println!(
            "  if ts_bridge(browser:{},edit dst:dst.as_mut_slice())!={}: return false",
            i == 1,
            body.len()
        );
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(body.as_bytes())
        );
    }
    let mut schema = ModuleSchema {
        shapes: vec![
            shape(
                "Outer",
                vec![
                    field("inner", optional(list(named("Inner")))),
                    field("other", TypeRef::Bool),
                ],
            ),
            shape(
                "Inner",
                vec![
                    field("parent", named("Outer")),
                    field("payload", bytes_ty()),
                ],
            ),
            shape(
                "Plain",
                vec![
                    field("loop", named("Plain")),
                    field(
                        "num",
                        TypeRef::Int {
                            min: None,
                            max: None,
                        },
                    ),
                ],
            ),
        ],
        enums: vec![EnumDecl {
            name: "Color".into(),
            members: vec![
                "red".into(),
                "green".into(),
                "a\n\"\\\0💡\u{301}\u{7f}".into(),
            ],
            doc: String::new(),
        }],
        operations: vec![
            Op {
                name: "ping".into(),
                args: vec![],
                result: TypeRef::Unit,
            },
            Op {
                name: "plain".into(),
                args: vec![
                    field("a", named("Plain")),
                    field(
                        "b",
                        TypeRef::Float {
                            min: None,
                            max: None,
                        },
                    ),
                    field(
                        "c",
                        TypeRef::Handle {
                            handle_kind: "t".into(),
                            borrowed: false,
                        },
                    ),
                ],
                result: TypeRef::String { max_bytes: None },
            },
        ],
    };
    for i in 0..6 {
        if i == 2 {
            schema.operations.push(Op {
                name: "load".into(),
                args: vec![
                    field("item", named("Outer")),
                    field("payload", list(optional(bytes_ty()))),
                ],
                result: optional(list(list(named("Outer")))),
            })
        }
        if i == 3 {
            schema.operations.push(Op {
                name: "bytes".into(),
                args: vec![],
                result: bytes_ty(),
            })
        }
        if i == 4 {
            schema.shapes.clear();
            schema.operations.drain(..3);
        }
        if i == 5 {
            schema.operations = vec![Op {
                name: "write".into(),
                args: vec![field("value", bytes_ty())],
                result: TypeRef::Unit,
            }];
        }
        let runtime = i != 0;
        let expected = stage(&schema, "local/one", runtime);
        let input = SchemaLoan::pack(&schema);
        println!("fn test_generate{i}()->bool:\n  facets no_gc, fuel");
        println!("  var dst:FixedArray[u8,{}]=fixed_new()", expected.len());
        println!(
            "  var flags:FixedArray[u8,{}]=fixed_new()",
            input.declarations.len() / 5
        );
        for (name, words) in [("decl", input.declarations), ("fields", input.fields)] {
            println!("  var {name}:FixedArray[u32,{}]=fixed_new()", words.len());
            for (j, w) in words.iter().enumerate() {
                if *w != 0 {
                    println!("  {name}[{j}]={w}")
                }
            }
        }
        println!("  let n=ts_generate(id:b\"local/one\",text:{},decl:decl.as_slice(),fields:fields.as_slice(),runtime:{runtime},edit flags:flags.as_mut_slice(),edit dst:dst.as_mut_slice())",literal(&input.bytes));
        println!(
            "  return n=={} and dst.as_slice().eq_at(0,{})",
            expected.len(),
            literal(expected.as_bytes())
        );
    }
}
