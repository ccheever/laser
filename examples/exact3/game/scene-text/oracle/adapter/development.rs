#[derive(Default)]
struct Labels {
    bytes: Vec<u8>,
    ends: Vec<u32>,
    tags: Vec<u32>,
}
impl Labels {
    fn push(&mut self, name: &str, tag: u32) {
        self.bytes.extend_from_slice(name.as_bytes());
        self.ends.push(self.bytes.len().try_into().unwrap());
        self.tags.push(tag);
    }
    fn tools(desc: &Desc) -> Self {
        let mut rows = Labels::default();
        for tool in &desc.description.tools {
            rows.push(&tool.path, tool.role as u32);
        }
        rows
    }
    fn variants(desc: &Desc, node: u32) -> (Self, &[exact_game_core::authoring::Member]) {
        let mut rows = Labels::default();
        let Node::Enum(_, _, members) = desc.node(node) else {
            return (rows, &[]);
        };
        for member in members {
            rows.push(
                &member.name,
                match desc.node(member.node) {
                    Node::Record(_, _, form, _) => *form as u32,
                    _ => 3,
                },
            );
        }
        (rows, members)
    }
    fn select(&self, from: usize, tool: bool, key: Option<&str>) -> Option<usize> {
        let i = st_k::st_dev_select(
            &self.bytes,
            &self.ends,
            &self.tags,
            from.try_into().unwrap(),
            tool,
            key.is_some(),
            key.unwrap_or_default().as_bytes(),
        )
        .unwrap();
        (i != u32::MAX).then_some(i as usize)
    }
}
pub(crate) fn describe(desc: &Desc) -> String {
    let tools = Labels::tools(desc);
    let mut out = vec![];
    let mut append = |tool: &str, name: &str, fields: &str, form: u32, done: bool| {
        let mut buf = vec![0; 96 + 6 * tool.len() + 12 * name.len() + fields.len()];
        let n = st_k::st_catalog(
            tool.as_bytes(),
            name.as_bytes(),
            fields.as_bytes(),
            form,
            out.is_empty(),
            done,
            &mut buf,
        )
        .unwrap();
        out.extend_from_slice(&buf[..usize::try_from(n).unwrap()]);
    };
    let mut from = 0;
    while let Some(i) = tools.select(from, true, None) {
        let tool = &desc.description.tools[i];
        let (labels, members) = Labels::variants(desc, tool.node);
        let mut at = 0;
        while let Some(j) = labels.select(at, false, None) {
            let member = &members[j];
            append(
                &tool.path,
                &member.name,
                &command_fields(desc, member.node),
                labels.tags[j],
                false,
            );
            at = j + 1;
        }
        from = i + 1;
    }
    append("", "", "", 0, true);
    String::from_utf8(out).unwrap()
}

pub(crate) fn command(desc: &Desc, path: &str, value: &str) -> String {
    let resolve = || {
        let split = st_k::st_command_split(path.as_bytes()).unwrap() as usize;
        let name = path.get(..split.checked_sub(1)?)?;
        let command = &path[split..];
        let i = Labels::tools(desc).select(0, true, Some(name))?;
        let (labels, members) = Labels::variants(desc, desc.description.tools[i].node);
        Some((
            name,
            command,
            &members[labels.select(0, false, Some(command))?],
        ))
    };
    let found = resolve();
    let mut ok = found.is_some();
    let mut stage = 0;
    let mut parsed = None;
    let mut checked = Checked::default();
    let mut diagnostics = Vec::new();
    let mut detail = String::new();
    loop {
        let mut buf = vec![0; detail.len() + 128];
        let action = st_k::st_admit(stage, ok, detail.as_bytes(), &mut buf).unwrap();
        match action {
            -1 => {
                parsed = crate::parse::parsed_value(value);
                ok = parsed.is_some();
                stage = 1;
            }
            -2 => {
                let (_, command, variant) = found.unwrap();
                let near = Near::new(0, Seeds::default());
                let mut ctx =
                    crate::value::Ctx::new(desc, Err("commands have no parameters"), &near);
                ctx.tables = true;
                ctx.value(
                    variant.node,
                    "",
                    parsed.as_ref().unwrap(),
                    &mut command.into(),
                    &mut checked,
                );
                diagnostics = ctx
                    .faults
                    .into_iter()
                    .map(|(pos, fault)| Diagnostic {
                        file: path.into(),
                        pos,
                        fault,
                    })
                    .collect();
                ok = diagnostics.is_empty();
                detail = diagnostics
                    .first()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                stage = 2;
            }
            -3 => {
                let (_, _, variant) = found.unwrap();
                let result = crate::desc::Commands(&desc.description)
                    .check_command_value(variant.node, &checked.bytes);
                ok = result.is_ok();
                detail = result.err().unwrap_or_default();
                stage = 3;
            }
            -4 => {
                let (name, _, variant) = found.unwrap();
                let mut topic = vec![0; 10 + name.len()];
                let n = st_k::st_topic(name.as_bytes(), &mut topic).unwrap();
                topic.truncate(usize::try_from(n).unwrap());
                let mut reply = vec![0; 64 + 6 * topic.len() + 2 * checked.bytes.len()];
                let n = st_k::st_command_reply(
                    &topic,
                    variant.tag,
                    &checked.bytes,
                    &mut reply,
                )
                .unwrap();
                reply.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(reply).unwrap();
            }
            n => {
                let packet = std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
                let (code, msg) = packet.split_once('\0').unwrap();
                return no(code, msg, &diagnostics);
            }
        }
    }
}
