use crate::{LowerError, Lowerer, err_one, pack::Pack};
use contract_syntax::File;
impl Lowerer<'_> {
    pub(crate) fn tools(&mut self, file: &File) -> Result<(), Vec<LowerError>> {
        let root = self.root;
        let mut p = Pack::default();
        let types = &self.types.components[0].derives;
        let [x, y, z, end] = p.tools(file, root, types).map(|v| v as usize);
        let r = &p.rows;
        let tools = &r[end..];
        let mut dst = vec![0; 4 * (tools.len() / 6)];
        let mut work = vec![0; root.actions.len() * 3];
        let status = cl_ffi::cl_tools(
            &p.data,
            &r[..x],
            &r[x..y],
            &r[y..z],
            &r[z..end],
            tools,
            &mut work,
            &mut dst,
        )
        .unwrap();
        crate::pack::reached("tools");
        if status != 0 {
            let i = dst[0] as usize;
            let c = tools[i * 6 + 5] as usize;
            let t = if c == 0 {
                &root.tools[i]
            } else {
                &file.components[c].tools[0]
            };
            let d = dst[1] as usize;
            let text = |i: usize, n: usize| std::str::from_utf8(&p.data[i..i + n]).unwrap();
            let command = || text(r[z + d * 5 + 1] as usize, r[z + d * 5 + 2] as usize);
            let (id, span, extra) = match status {
                1 => ("tool-root", t.span, file.components[c].name.clone()),
                2 => ("tool-duplicate", t.span, String::new()),
                3 => ("tool-action", t.action.1, t.action.0.clone()),
                4 => ("tool-condition-type", t.span, format!("{:?}", types[d])),
                5 => ("tool-reads-command", p.spans[d], command().into()),
                6 => ("tool-command", p.spans[d], command().into()),
                _ => unreachable!(),
            };
            let mut msg = vec![0; 512 + p.data.len() + extra.len() + 2 * root.actions.len()];
            let n = cl_ffi::cl_sources_tool_message(
                &p.data,
                &r[..x],
                status,
                t.name.as_bytes(),
                extra.as_bytes(),
                dst[2],
                &mut msg,
            )
            .unwrap();
            return Err(err_one(
                id,
                std::str::from_utf8(&msg[..n as usize]).unwrap(),
                span,
            ));
        }
        for (t, row) in root.tools.iter().zip(dst.chunks_exact(4)) {
            let at = |i: usize| self.derives.get(row[i] as usize).copied();
            self.b.tool(
                &t.name,
                t.consequence.word(),
                [t.additive, t.idempotent, t.closed],
                &t.description,
                self.actions[row[0] as usize],
                [at(1), at(2), at(3)],
            );
        }
        Ok(())
    }
}
