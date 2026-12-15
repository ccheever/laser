// Added after all stock tests. The same source and scope were compiled
// through the pinned Rust lowerer to obtain the property rows and JSON.
#[test]
fn lower_adapter_decorations_probe() {
    let source = r#"decoration mark color="red" text-decoration="underline"
component App:
  view:
    textarea aria-label="Comment" decorations=TextDecorations(value="abc", spans=[])
"#;
    let mut file = contract_syntax::parse(source).unwrap();
    file.decoration_scopes
        .insert(0, vec![("alias".to_owned(), "mark".to_owned())]);
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 277 || b.id == 278))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(277, true), (278, false)]);
    let expected = r#"{"alias":[[75,"red"],[71,"underline"]]}"#;
    assert!(plan.strings.iter().any(|entry| entry == expected));
}

// Obtain the binding flags and both JSON strings from the stock lowerer.
#[test]
fn lower_adapter_atom_form_probe() {
    let source = r#"atom mention prefix="@" role="button"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention"
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 286 || b.id == 287))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false)]);
    let expected = r#"[{"link":"t3-citation:","name":"citation","role":"link"},{"name":"mention","prefix":"@","role":"button"}]"#;
    assert!(plan.strings.iter().any(|entry| entry == expected));
    assert!(plan.strings.iter().any(|entry| entry == r#"{"citation":[],"mention":[]}"#));
}

#[test]
fn lower_adapter_atom_style_probe() {
    let source = r#"atom mention prefix="@" role="button" padding-inline="2px" color="red" border="1px solid red"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention"
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 286 || b.id == 287))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false)]);
    assert!(plan.strings.iter().any(|entry| entry == r#"[{"link":"t3-citation:","name":"citation","role":"link"},{"border":1.0,"name":"mention","padding":"2px","prefix":"@","role":"button"}]"#));
    assert!(plan.strings.iter().any(|entry| entry == r#"{"citation":[],"mention":[[75,"red"],[53,"red"],[54,"red"],[55,"red"],[56,"red"]]}"#));
}

#[test]
fn lower_adapter_atom_faces_probe() {
    let source = r#"atom mention prefix="@" role="button" padding-inline="2px" color="red" border="1px solid red"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention" atomFaces=[AtomFace(source="@A",label="A",icon="",title="",color="",backgroundColor="",direction="",ariaLabel="")]
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (286..=288).contains(&b.id))
        .map(|b| (b.id,b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false), (288, true)]);
    assert!(plan.strings.iter().any(|entry| entry == "@A"));
}

#[test]
fn lower_adapter_states_probe() {
    use sha2::{Digest, Sha256};
    let source = r#"style Tint
  color="gray"
  :disabled
    color="red"
  :checked
    color="blue"
  :hover
    color="green"

component App
  state pressed = "mixed"
  state muted = true
  view
    div class=Tint aria-pressed=pressed aria-selected="true" disabled=muted
      :checked
        color="orange"
        background-color="yellow"
      :focus-visible
        outline="1px solid red"
      :hover
        color="purple"
      :active
        opacity=0.8
      :disabled
        background-color="gray"
"#;
    let file = contract_syntax::parse(source).unwrap();
    for mapped in [false, true] {
        let checked = contract_types::check_all(&file, mapped, crate::tags::style, None).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let (plan, _) =
            crate::lower_all(&checked, &analysis, None, mapped, crate::Profile::Web, None).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(plan.encode())),
            "eeb638a84c822eee09455ea08036a5813364ee1241d81f722313e6880d527d86"
        );
    }
}

#[test]
fn lower_adapter_style_values_probe() {
    use contract_syntax::{Expr,Span};
    use exact_kernel_style::StyleId::*;
    let at = Span::point(34, 9);
    let border = Expr::Str("3pt SoLiD red".into(),at);
    let rows = crate::style_values("border",&border).unwrap();
    let ids = [BorderWidthTop,BorderStyleTop,BorderColorTop,BorderWidthRight,
               BorderStyleRight,BorderColorRight,BorderWidthBottom,BorderStyleBottom,
               BorderColorBottom,BorderWidthLeft,BorderStyleLeft,BorderColorLeft];
    let components = [Expr::Number(4.0,at),Expr::Str("solid".into(),at),Expr::Str("red".into(),at)];
    assert_eq!(rows.len(),ids.len());
    for (i,(id,value)) in rows.into_iter().enumerate() {
        assert_eq!((id,value),(ids[i],components[i%3].clone()));
    }
    let failure = crate::style_values("column-count",&Expr::Number(0.0,at)).unwrap_err();
    assert_eq!(failure.id,"lower-attr-value");
    assert_eq!(failure.span,at);
    assert_eq!(failure.message,"`column-count` is a positive integer or `auto`");
    let values = crate::style_values("padding",&Expr::Str("1px 2px".into(),at)).unwrap();
    assert_eq!(values.len(),4);
    assert_eq!(values[0].1,values[2].1);
    assert_eq!(values[1].1,values[3].1);
    assert_ne!(values[0].1,values[1].1);
}
