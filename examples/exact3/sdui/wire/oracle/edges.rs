use super::*;

pub fn deep() {
    use FormulaExpr::*;
    for (long, count) in [(true,0),(false,5),(false,0)] {
        let mut expr=Lit(ScalarValue::Number(1.));
        for _ in 0..5000 { expr=Unary(UnaryOp::Neg, Box::new(expr)); }
        let name=if long { "x".repeat(65) } else { "x".into() };
        let f=Frame::Skeleton{
            skeleton_id:1,version:1,
            cells:vec![CellDef{name,init:ScalarValue::Bool(false)}],
            tables:vec![],calcs:vec![CalcDef{name:"c".into(),expr}],
            series:vec![SeriesDef{name:"s".into(),from:Cell(0),to:Cell(0),max_points:1,x_expr:LoopVar,y_expr:LoopVar};count],
            nodes:vec![],style_ir:vec![]
        };
        let mut t=Tape::default();
        t.frame(&f);
        for p in [Profile::Sandboxed,Profile::FirstParty] {
            let ans=r::try_encode_frame(p,&f);
            record(28,p as u64,&t.data,&t.words,status(&ans),&[],&[]);
        }
    }
}
