impl Packet {
    pub fn call(&mut self, op: u32) -> Result<Vec<u8>, LowerError> {
        self.close(0);
        let mut dst = vec![0; self.data.len().min(1 << 20) * 3 + 2048];
        let n = loop {
            let n = cl_ffi::ffi::cl_controls_run(op, &self.data, &mut dst).unwrap();
            if n != u32::MAX {
                break n;
            }
            let new = reply_capacity(dst.len());
            assert!(new > dst.len(), "control reply exceeds ABI");
            dst.resize(new, 0);
        };
        assert!(n as usize <= dst.len(), "control packet {op} refused");
        dst.truncate(n as usize);
        if !matches!(op, 19 | 23 | 30) && !(op == 9 && dst.len() == 4) && dst.first() == Some(&255)
        {
            let at = u(&dst[1..]);
            let (id, msg) = dst[5..].split_at(dst[5..].iter().position(|&b| b == 0).unwrap());
            return Err(LowerError {
                id: static_word(id),
                message: text(&msg[1..]),
                span: self.spans.iter().find(|(i, _)| *i == at).unwrap().1,
            });
        }
        Ok(dst)
    }
}
pub fn canonical(e: &mut Expr, b: &mut &[u8]) {
    let k = b[0];
    *b = &b[1..];
    match (k, e) {
        (1, Expr::Str(s, _)) => {
            let n = u(b);
            *s = text(&b[4..4 + n]);
            *b = &b[4 + n..]
        }
        (4, Expr::Ternary(_, a, c, _)) => {
            canonical(a, b);
            canonical(c, b)
        }
        (5, Expr::Let { body, .. }) => canonical(body, b),
        _ => unreachable!(),
    }
}
// Rust's Tag borrows static arrays. Match the fixed ABI descriptors.
pub fn descriptor(b: &[u8]) -> crate::tags::Tag {
    use exact_kernel_style::{NodeType, PropId as P, StyleId as S};
    assert_eq!(b[..3], [NodeType::Control as u8, 255, 255]);
    let (fixed_styles,fixed_props):(&'static [(S,&'static str)],&'static [(P,&'static str)])=match &b[3..]{
        [0,0]=>(&[],&[]),
        [0,1,21,0,8,v @ ..] if v==b"checkbox"=>(&[],&[(P::AccessibilityRole,"checkbox")]),
        [0,1,21,0,5,v @ ..] if v==b"radio"=>(&[],&[(P::AccessibilityRole,"radio")]),
        [1,1,0,4,b'1',b'0',b'0',b'%',21,0,6,v @ ..] if v==b"slider"=>(crate::controls::FULL_WIDTH,&[(P::AccessibilityRole,"slider")]),
        [3,2,v @ ..] if v==b"\x92\x04auto\x1f\x04flex\x20\x0aborder-box\x15\x00\x06button\x0f\x00\x06button"=>
           (&[(S::Appearance,"auto"),(S::Display,"flex"),(S::BoxSizing,"border-box")],&[(P::AccessibilityRole,"button"),(P::Type,"button")]),
        _=>unreachable!()
    };
    crate::tags::Tag {
        node_type: NodeType::Control,
        fixed_styles,
        fixed_props,
        positional: None,
    }
}
