use cl_ffi as k;
use collection_document::words;
fn is_virtual_list(tag:&str,attrs:&[Attr])->bool{
    k::cl_col_virtual(tag=="list",&words(attrs)).unwrap()
}
pub(super) fn row_list(attrs:&[Attr])->bool{k::cl_row_list(&words(attrs)).unwrap()}
pub(super) fn collection_attribute<'a>(attrs: &'a [Attr], name: &str, last: bool) -> Option<&'a Attr> {
    let ids = super::origin::symbols(
        attrs.iter().map(|a| Some(a.name.as_str())).chain([Some(name)]),
    );
    let index = k::cl_col_attribute(&ids, last).unwrap();
    assert!(index > 0 && index as usize <= ids.len());
    attrs.get(index as usize - 1)
}
fn literal<'a>(attrs: &'a [Attr], name: &str) -> Option<&'a Attr> {
    collection_attribute(attrs, name, false)
}
pub(super) fn numeric_literal(value: &Expr) -> Option<f64> {
    let [kind, lo, hi] = collection_document::literal(1, value);
    (kind == 3).then(|| f64::from_bits(u64::from(lo) | (u64::from(hi) << 32)))
}
fn string(a:&Attr)->Option<&str>{if let Expr::Str(s,_)=&a.value{Some(s)}else{None}}

pub(super) fn check_reveal(view:&[Node],args:&[Option<&Expr>])->Result<(),LowerError>{
    let [Some(Expr::Str(target,span)),_,_,_,_,row,_]=args else{return Ok(())};
    let needs=matches!(row,Some(Expr::Number(..)|Expr::Bool(..)|Expr::Template(..)|Expr::Str(..)));
    let mut stack:Vec<_>=view.iter().map(|n|(n,0)).collect();
    let mut nodes=vec![];
    while let Some((n,depth))=stack.pop(){
        let flags=match n{
            Node::Slot{..}|Node::Children{..}=>1,
            Node::Each{..}|Node::Use{..}=>2,
            Node::Element{tag,attrs,..}=>{
                let mut f=u32::from(is_virtual_list(tag,attrs))*4;
                if let Some(id)=literal(attrs,"id"){
                    f|=8;
                    if crate::routes::matches_id(&id.value,target)!=Some(false){f|=16}
                }
                f
            }
            _=>0,
        };
        nodes.extend([depth,flags]);
        for children in n.child_lists(){stack.extend(children.iter().map(|c|(c,depth+1)))}
    }
    if k::cl_check_reveal(&nodes,needs).unwrap()==0{return Ok(())}
    let location=if needs{" inside a row (or remove `row=`)"}else{""};
    err("type-scroll-into-view", format!("a keyed reveal needs a `list virtualized=true` with `id={target:?}`{location}. To reveal an element, use `scrollIntoView({target:?})` without a key"), *span)
}

// The returned syntax handle indexes this exact loan. Recover the
// original Span, including any information not in the wire coordinates.
impl Lowerer<'_> {
    fn collection_report(
        &self, kind: u32, result: u64, row: bool, key: u32, keep: u32,
        attrs: &[Attr], span: Span, key_span: Span, tag: &str, ty: &str,
    ) -> Result<(), LowerError> {
        let sites: Vec<_> = [span, key_span].into_iter()
            .chain(attrs.iter().map(|a| a.span)).collect();
        let spans: Vec<_> = sites.iter().enumerate().flat_map(|(i, s)|
            [word(i), s.source_id, s.line, s.col, s.end_col, 0]).collect();
        let mut names = String::new();
        let ends: Vec<_> = attrs.iter().map(|a| {
            names.push_str(&a.name);
            word(names.len())
        }).collect();
        let mut scratch = vec![0; 1024 + names.len() + tag.len() + ty.len()];
        let mut bytes = vec![0; scratch.len() + 32];
        let mut detail = [0; 9];
        let site = k::cl_col_report(
            self.collection_generation.into(), kind, result, row, key, keep,
            &words(attrs), &spans, names.as_bytes(), &ends, tag.as_bytes(), ty.as_bytes(),
            &mut scratch, &mut detail, &mut bytes,
        ).unwrap();
        assert_ne!(site, 0, "collection report refused a valid syntax loan");
        let index = site as usize - 1;
        assert_eq!(detail[4..], spans[6*index+1..6*index+6]);
        // LowerError requires a static ID. The installer interns the
        // shared writer's literal vocabulary without assigning codes.
        let id = match std::str::from_utf8(&bytes[detail[0] as usize..detail[1] as usize]).unwrap() {
            /* collection IDs */
            other => panic!("unexpected diagnostic ID {other}"),
        };
        let message = String::from_utf8(bytes[detail[2] as usize..detail[3] as usize].to_vec()).unwrap();
        err(id, message, sites[index])
    }
}
