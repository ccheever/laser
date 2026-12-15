// Include the two original test functions. Each shadowing free function
// below records arguments and forwards to exact_layout unchanged.
use exact_layout::*;

fn main() {
    authored_lengths_resolve_with_one_rounding_rule();
    calculated_edges_without_basis_keep_fixed_lengths_at_zero_basis();
}

fn code(x: Result<Option<LayoutUnit>,UnitDiagnostic>) -> i64 {
    match x {
        Ok(Some(n))=>n.raw() as i64,
        Ok(None)=>1<<32,
        Err(UnitDiagnostic::NanInput)=>(1<<32)+1,
        other=>panic!("{other:?}"),
    }
}

fn resolve_length(v:LengthValue,b:Option<LayoutUnit>,c:&CalcTable)->Result<Option<LayoutUnit>,UnitDiagnostic>{
    let out=exact_layout::resolve_length(v,b,c);
    let mut e=CalcExpression::default();
    let (tag,word)=match v {
        LengthValue::Auto=>(0,0),
        LengthValue::Px(x)=>(1,x.to_bits()),
        LengthValue::Percent(x)=>(2,x.to_bits()),
        LengthValue::AuthoredPercent(p)=>{e.percent=p;(3,0)},
        LengthValue::Calc(id)=>{e=*c.get(id);(4,0)},
        _=>unreachable!(),
    };
    let p=format!("{:?}",e.percent).split(|ch:char| !ch.is_ascii_digit() && ch!='-')
        .filter(|s|!s.is_empty()).collect::<Vec<_>>().join(" ");
    println!("length {tag} {word} {} {} {} {} {p} {}", b.is_some() as u32,
             b.map_or(0,LayoutUnit::raw), e.px.to_bits(),e.fraction.to_bits(),code(out));
    out
}

fn edges(mode:u32,x:Result<[LayoutUnit;4],UnitDiagnostic>)->Result<[LayoutUnit;4],UnitDiagnostic>{
    print!("edges {mode}");
    match x {
        Ok(a)=>for n in a {print!(" {}",n.raw())},
        Err(UnitDiagnostic::NanInput)=>print!(" nan"),
        _=>unreachable!(),
    }
    println!();
    x
}

fn resolve_nonneg_edges(v:&[LengthValue;4],b:Option<LayoutUnit>,c:&CalcTable)->Result<[LayoutUnit;4],UnitDiagnostic>{
    edges(0,exact_layout::resolve_nonneg_edges(v,b,c))
}
fn resolve_signed_edges(v:&[LengthValue;4],b:Option<LayoutUnit>,c:&CalcTable)->Result<[LayoutUnit;4],UnitDiagnostic>{
    edges(1,exact_layout::resolve_signed_edges(v,b,c))
}
