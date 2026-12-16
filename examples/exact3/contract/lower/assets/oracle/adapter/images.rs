use crate::{LowerError, err};
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::PropId;

// All hint and tag spellings have at most 23 bytes. Cutting the
// final UTF-8 scalar leaves at least 29 bytes on a longer spelling.
fn prefix(s: &str) -> &str {
    &s[..s.floor_char_boundary(32)]
}

pub(crate) fn hint(name: &str) -> Option<PropId> {
    let v = asset_ffi::cl_images_hint(prefix(name).as_bytes()).unwrap();
    #[cfg(test)]
    tests::record(|w| {
        w.lookups += 1;
        w.comparisons += (v >> 32) as usize
    });
    let wire = u16::try_from(v & u64::from(u32::MAX)).expect("K property id");
    PropId::from_wire(wire).filter(|_| wire != 0)
}

pub(crate) fn check_tag(tag: &str, attrs: &[Attr]) -> Result<(), LowerError> {
    let mut remaining = attrs;
    loop {
        let (page, rest) = remaining.split_at(remaining.len().min(128));
        let mut d = crate::asset_document::Document::default();
        d.attributes(page, None);
        let mut text = vec![0; d.text.len()];
        let mut fields = vec![0; page.len() * 3];
        let mut sites = vec![0; page.len() * 2];
        let count = asset_ffi::cl_assets_syntax_attrs(
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.kinds,
            &d.edges,
            &d.text,
            7,
            &mut text,
            &mut fields,
            &mut sites,
        )
        .unwrap();
        let ends: Vec<_> = fields[..count as usize * 3]
            .chunks_exact(3)
            .map(|f| f[0])
            .collect();
        text.truncate(ends.last().copied().unwrap_or(0) as usize);
        let mut w = [0; 3];
        let mut dst = vec![0; text.len() + 128];
        let n =
            asset_ffi::cl_images_check_tag(prefix(tag).as_bytes(), &text, &ends, &mut w, &mut dst)
                .unwrap();
        #[cfg(test)]
        {
            let observer = tests::lookup(tests::Caller::CheckTag, hint);
            if std::ptr::fn_addr_eq(observer, hint as fn(&str) -> Option<PropId>) {
                tests::record(|work| {
                    work.lookups += w[0] as usize;
                    work.comparisons += w[1] as usize
                });
            } else {
                for a in &page[..w[0] as usize] {
                    let _ = observer(&a.name);
                }
            }
        }
        if n == 0 {
            if rest.is_empty() || w[0] == 0 {
                return Ok(());
            }
            remaining = rest;
            continue;
        }
        dst.truncate(w[2] as usize);
        return err(
            "lower-attr-tag",
            String::from_utf8(dst).unwrap(),
            d.site(sites[n as usize * 2 - 2], sites[n as usize * 2 - 1]),
        );
    }
}

pub(crate) fn check_value(
    prop: PropId,
    allowed: &[&str],
    value: &Expr,
    span: Span,
) -> Result<(), LowerError> {
    let mut text = String::new();
    let ends: Vec<_> = allowed
        .iter()
        .map(|x| {
            text.push_str(x);
            u32::try_from(text.len()).expect("asset offset exceeds u32")
        })
        .collect();
    // allowed is the static ImageHint schema. No case-insensitive
    // comparison can match a string longer than its entire vocabulary.
    let window = text.len() + 4;
    let mut cursor = [1, 0];
    let mut stack = vec![value];
    loop {
        let root = stack.pop().unwrap();
        let mut d = crate::asset_document::Document::default();
        let mut owners = vec![];
        let mut deferred = vec![];
        let body = d.expr_page(root, &mut owners, Some(window), &mut deferred);
        d.function(body);
        let mut more = vec![0; owners.len()];
        let mut expr = vec![0; d.text.len() + 5 * owners.len()];
        let rc = asset_ffi::cl_assets_image_page(
            &d.rows, &d.cells, &d.ranges, &d.kinds, &d.edges, &d.text, &deferred, &mut expr,
            &mut more,
        )
        .unwrap();
        assert_ne!(rc, u64::MAX);
        expr.truncate(rc as u32 as usize);
        stack.extend(
            more[..(rc >> 32) as usize]
                .iter()
                .rev()
                .map(|&id| owners[id as usize].unwrap()),
        );
        let mut dst = vec![0; prop.name().len() + text.len() + 2 * ends.len() + 128];
        let n = asset_ffi::cl_images_check_value(
            prop.name().as_bytes(),
            text.as_bytes(),
            &ends,
            &expr,
            stack.is_empty(),
            &mut cursor,
            &mut dst,
        )
        .unwrap();
        if n == 0 {
            if stack.is_empty() {
                return Ok(());
            }
            continue;
        }
        dst.truncate(n as usize);
        return err("lower-attr-value", String::from_utf8(dst).unwrap(), span);
    }
}
