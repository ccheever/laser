"""Tap fixture inputs in scratch, leaving Rust and its assertions intact."""
import os
import re
from pathlib import Path

s = Path(os.environ["S"])
r = Path(os.environ["R"])
dst = s / "checks"
dst.mkdir(exist_ok=True)


def agent_call(match):
    name, nonce, body = match.groups()
    args = [x.strip() for x in body.rstrip().rstrip(",").split(",")]
    ev = args.pop()
    epoch = args.pop() if nonce else "None"
    if name == "dry_run":
        func = "preview"
    elif name == "verify_receipt":
        func = "verify"
    elif name == "probe_affordances":
        func = "probe"
        args.insert(-1 if not nonce else len(args), epoch)
        return "crate::compare::probe(" + ",".join(args + [ev]) + ")"
    else:
        func = "authorize"
        if name == "dry_run_authorized":
            args.append("None")
        epoch += ", " + str(name == "authorize_and_evaluate").lower()
    return "crate::compare::" + func + "(" + ",".join(args + [epoch, ev]) + ")"


for path in (r / "tests/checks").glob("*.rs"):
    text = path.read_text().replace("Form::decode(", "crate::compare::decode(")
    text = text.replace('include_str!("../../Cargo.toml")',
                        'include_str!(concat!(env!("R"), "/Cargo.toml"))')
    if path.name == "main.rs":
        text = text.replace("use exact_operation::{evaluate,",
                            "use compare::evaluate; use exact_operation::{")
        text += '\n#[path="' + str(Path("oracle/compare.rs").resolve()) + '"] mod compare;\n'
    if path.name == "agent.rs":
        text = re.sub(r"(dry_run_authorized|dry_run|verify_receipt|authorize_and_evaluate|probe_affordances)(_with_nonce)?\((.*?)\)(?=\s*\.unwrap\(\))",
                      agent_call, text, flags=re.S)
        text = re.sub(r'([rwm])\.footprint\(\)', r'crate::compare::footprint(&\1)', text)
        text = text.replace('crate::compare::decode(&alt_bytes).unwrap().footprint()',
                            'crate::compare::footprint(&crate::compare::decode(&alt_bytes).unwrap())')
    (dst / path.name).write_text(text)

# Additional seeded byte and UTF-8 boundaries beyond the original generator.
with (dst / "main.rs").open("a") as out:
    out.write("""
#[test]
fn extra_boundaries() {
    let mut rng=Number(0x451302);
    for length in [0,1,55,56,63,64,65,255,256] {
        let text="z".repeat(length);
        let data=build(&[],1,&[Instruction::Text(&text),key(65535,1,0,0)]);
        for i in 0..=data.len(){let _=compare::decode(&data[..i]);}
        for _ in 0..33{
            let mut d=data.clone();
            d[rng.pick(data.len())]=rng.next() as u8;
            let _=compare::decode(&d);
        }
    }
    for bad in [vec![0xc0,0x80],vec![0xed,0xa0,0x80],vec![0xf4,0x90,0x80,0x80],vec![0xe0,0x80,0x80],vec![0xf0,0x8f,0xbf,0xbf]] {
        let mut d=build(&[],1,&[Instruction::Text(&"a".repeat(bad.len())),key(0,1,0,0)]);
        d[19..19+bad.len()].copy_from_slice(&bad);
        assert!(compare::decode(&d).is_err());
    }
}
""")

with (dst / "main.rs").open("a") as out:
    out.write("""
#[test]
fn signed_boundaries() {
    struct Empty;
    impl<'a> Reads<'a> for Empty {
        type Row=();
        type Error=Infallible;
        fn key(&self,_:u16,_:&[Value<'a>])->Result<Held<Option<()>>,Infallible>{unreachable!()}
        fn field(&self,_:(),_:u32)->Option<Value<'a>>{unreachable!()}
    }
    for relation in [Compare::Lt,Compare::Le,Compare::Gt,Compare::Ge,Compare::Eq,Compare::Ne]{
        for (a,b) in [(i64::MIN,i64::MAX),(i64::MAX,-1),(0,0)] {
            let bytes=build(&[],1,&[Instruction::Int(a),Instruction::Int(b),Instruction::Compare(relation),Instruction::Require{code:0}]);
            let f=compare::decode(&bytes).unwrap();
            evaluate(&f,&[],&Empty,&mut Evaluation::new()).unwrap();
        }
    }
}
""")

with (dst / "main.rs").open("a") as out:
    out.write(f'\n#[path="{Path("oracle/audit.rs").resolve()}"] mod audit;\n')
