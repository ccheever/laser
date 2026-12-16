use super::{Description, Form, Node};
use crate::content_k as k;
#[path = "pack.rs"]
mod pack;
use pack::Packed;

fn grow(text: &mut Vec<u8>) {
    let n = text.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(n > text.len(), "diagnostic exceeds the K slice limit");
    text.resize(n, 0);
}

impl Description {
    pub fn numeric_kind(&self, node: u32) -> Option<u8> {
        let p = Packed::from_description(self);
        let kind = k::gc_authoring_description_numeric_kind(&p.nodes, &p.members, node).unwrap();
        (kind != 0).then_some(kind as u8)
    }
    fn render(&self, r: k::GcContentCommand, stack: &[u32]) -> Result<(), String> {
        if r.code == 0 {
            return Ok(());
        }
        let p = Packed::from_description(self);
        let mut text = vec![0; 2048];
        loop {
            let n = k::gc_content_command_text(&r, &p.nodes, &p.spans, &p.names, stack, &mut text)
                .unwrap();
            if n != u32::MAX {
                text.truncate(n as usize);
                return Err(String::from_utf8(text).unwrap());
            }
            assert!(r.code < 8);
            grow(&mut text);
        }
    }
    pub fn check_command_value(&self, node: u32, bytes: &[u8]) -> Result<(), String> {
        let p = Packed::from_description(self);
        let mut stack = vec![0; p.nodes.len()];
        let r = k::gc_authoring_description_check_command_value(
            &p.nodes, &p.members, node, bytes, &mut stack,
        )
        .unwrap();
        self.render(r, &stack)
    }
    pub fn check_command_extents(&self) -> Result<(), String> {
        let roles = self.tools.iter().map(|t| t.role as u32).collect::<Vec<_>>();
        let mut start = 0;
        loop {
            let at = k::gc_content_command_tool(&roles, start).unwrap();
            if at == u32::MAX {
                return Ok(());
            }
            assert!(at >= start, "command cursor moved backwards");
            start = at + 1;
            let t = &self.tools[at as usize];
            let p = Packed::from_description(self);
            let mut trace = vec![0; 3 * self.nodes.len()];
            let mut stack = vec![0; p.nodes.len()];
            let r = k::gc_authoring_description_check_command_extents(
                &p.nodes,
                &p.members,
                &p.defaults,
                &p.data,
                t.node,
                &mut trace,
                &mut stack,
            )
            .unwrap();
            if r.code == 0 {
                continue;
            }
            assert!(r.code < 8, "insufficient extent scratch");
            let mut text = vec![0; 2048];
            loop {
                let n = k::gc_content_extent_text(
                    &r,
                    t.path.as_bytes(),
                    &p.nodes,
                    &p.spans,
                    &p.names,
                    &trace,
                    &stack,
                    &mut text,
                )
                .unwrap();
                if n != u32::MAX {
                    text.truncate(n as usize);
                    return Err(String::from_utf8(text).unwrap());
                }
                grow(&mut text);
            }
        }
    }
}
