// The recorder and the paired adapter driver perform the same public calls.
// Keep the first two clones and the crossed empty position in this order.
macro_rules! audit_cases {
    ($m:ident) => {{
        use $m::{Items as Input, ItemKind::*};
        let mut cases = Vec::new();
        for s in ["a\nb", "a\r\n\u{b}\u{c}\u{85}\u{2028}\u{2029}b"] {
            let mut original = Input::default();
            original.push_text(s, 0, 0);
            cases.push(original.clone());
        }
        for span in [5..2, 5..5, 5..6] {
            let mut v = Input::plain("a");
            v.push(EmptyInline {decorated:true},span,0);
            v.push_text(" b",1,0);
            cases.push(v);
        }
        let z = LayoutUnit::ZERO;
        let key = |index| NodeKey {index,generation:9};
        let open = |index,paint_only| InlineBoxStart {node:key(index),direction:Direction::Ltr,
            continuation:false,padding_start:z,border_start:z,margin_start:z,
            vertical_align:Default::default(),paint_only};
        let close = |index| InlineBoxEnd {node:key(index),padding_end:z,border_end:z,margin_end:z};
        // A8, A9 and the fuzzer's backwards leaf boundary.
        for (prefix,end) in [("a ",3..9),("a",3..3),("a ",0..0)] {
            let mut v = Input::plain(prefix);
            v.push(open(0,true),2..2,0);
            v.push_text(" ",2,0);
            v.push(close(0),end,0);
            v.push_text("b",9,0);
            cases.push(v);
        }
        // A10. Decoration ends with its own root.
        let mut v=Input::default();
        for i in 0..2 {
            v.push(open(i,i!=0),0..0,0);
            v.push_text(" ",i as usize,0);
            v.push(close(i),1..1,0);
        }
        v.push_text("z",2,0);
        cases.push(v);
        // A12. The empty inline is the first cell.
        let mut v=Input::default();
        v.push(EmptyInline {decorated:true},0..2,0);
        v.push_text(" b",2,0);
        cases.push(v);
        // A5 and A7. Non-blank or preserved first scalar inside the box.
        for (s,style) in [("x ",0),("\n ",1)] {
            let mut v=Input::default();
            v.push(open(0,true),0..0,0);
            v.push_text(s,0,style);
            v.push(close(0),2..2,0);
            cases.push(v);
        }
        let mut v=Input::plain("a ");
        v.push(open(1,true),9..9,0);
        v.push_text(" ",9,0);
        v.push(close(1),0..0,0);
        v.push_text(" b",10,0);
        cases.push(v);
        cases
    }}
}
