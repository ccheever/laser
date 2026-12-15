use super::{Description, Form, Node, Role};
use crate::content_k as k;
#[path = "pack.rs"]
mod pack;
use pack::Packed;

impl Description {
    pub fn numeric_kind(&self, node: u32) -> Option<u8> {
        let p = Packed::from_description(self);
        let kind = k::gc_authoring_description_numeric_kind(&p.nodes, &p.members, node).unwrap();
        (kind != 0).then_some(kind as u8)
    }
    fn path_member(&self, path: &mut String, node: u32, index: u32) {
        if let Node::Record(_, _, _, fields) | Node::Enum(_, _, fields) = &self.nodes[node as usize]
        {
            path.push('.');
            path.push_str(&fields[index as usize].name);
        }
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
            assert!(r.code < 8 && text.len() < (1 << 31));
            text.resize(text.len() * 2, 0);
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
        for t in self.tools.iter().filter(|t| t.role == Role::Commands) {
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
            match r.code {
                0=>{},
                1=>return Err("export a valid command description".into()),
                2=>return Err(format!("{}: an extent needs a number or transparent numeric wrapper and finite ordered bounds; change the field or remove its extent",t.path)),
                3=>{
                    let mut path=t.path.clone();
                    for f in trace[self.nodes.len()..].chunks_exact(2).take(r.depth as usize) {
                        self.path_member(&mut path,f[0],f[1]);
                    }
                    self.path_member(&mut path,r.node,r.member);
                    return self.render(r.failure,&stack).map_err(|e|format!("{path} default: {e}"));
                }
                _=>panic!("insufficient extent scratch"),
            }
        }
        Ok(())
    }
}
