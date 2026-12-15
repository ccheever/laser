// Walk Oxc nodes without recursing or deciding which declarations move.
// Preserve array elisions, spreads, property modifiers and constructor scope.
fn initializer_rows(e:&ast::Expression, source:&str, bound:&BTreeSet<&str>) -> (String,Vec<u32>) {
    use ast::Expression as E;
    enum Item<'a,'b> { Expr(&'a ast::Expression<'b>), Tag(u32,u32,u32) }
    use Item::*;
    let mut stack=vec![Expr(e)];
    let mut store=String::new();
    let mut rows=vec![];
    while let Some(item)=stack.pop() {
        let (tag,n,flags,text)=match item {
            Tag(tag,n,f)=>(tag,n,f,""),
            Expr(E::FunctionExpression(_))=>(1,0,0,""),
            Expr(E::BooleanLiteral(_) | E::NullLiteral(_) | E::NumericLiteral(_) |
                 E::StringLiteral(_) | E::BigIntLiteral(_) | E::RegExpLiteral(_))=>(2,0,0,""),
            Expr(E::ArrowFunctionExpression(f))=>(3,0,0,&source[f.span.start as usize..f.span.end as usize]),
            Expr(E::TemplateLiteral(t))=>(4,0,(!t.expressions.is_empty()) as u32,""),
            Expr(E::UnaryExpression(u))=>{
                stack.push(Expr(&u.argument));
                (5,1,matches!(u.operator,ast::UnaryOperator::UnaryNegation) as u32,"")
            }
            Expr(E::NewExpression(c))=>{
                let name=match &c.callee {E::Identifier(id)=>id.name.as_str(),_=>""};
                (6,0,bound.contains(name) as u32 | ((!c.arguments.is_empty()) as u32)<<1,name)
            }
            Expr(E::ArrayExpression(a))=>{
                for x in a.elements.iter().rev() {
                    stack.push(match x {
                        ast::ArrayExpressionElement::Elision(_)=>Tag(9,0,0),
                        ast::ArrayExpressionElement::SpreadElement(_)=>Tag(10,0,0),
                        _=>x.as_expression().map_or(Tag(0,0,0),Expr)
                    });
                }
                (7,a.elements.len() as u32,0,"")
            }
            Expr(E::ObjectExpression(o))=>{
                for x in o.properties.iter().rev() {
                    match x {
                        ast::ObjectPropertyKind::ObjectProperty(p)=>{
                            stack.push(Expr(&p.value));
                            stack.push(Tag(11,1,p.computed as u32 | (p.shorthand as u32)<<1));
                        }
                        ast::ObjectPropertyKind::SpreadProperty(_)=>stack.push(Tag(10,0,0))
                    }
                }
                (8,o.properties.len() as u32,0,"")
            }
            Expr(_)=>(0,0,0,""),
        };
        rows.extend([tag,n,flags,u32::try_from(store.len()).unwrap(),u32::try_from(text.len()).unwrap()]);
        store.push_str(text);
    }
    (store,rows)
}
