use exact_game_core::{data::Shape, Data, Game, InputEvent, Registration, Sim};
use exact_game_web::k;

fn written(mut bytes: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= bytes.len());
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}

pub(crate) fn export(slot: u32, value: &str, number: u64) -> String {
    let mut dst = vec![0; value.len() + 64];
    let n = k::gw_export(&mut dst, slot, value.as_bytes(), number).unwrap();
    written(dst, n)
}

struct Reflection {
    caps: bool,
    text: String,
}
impl Reflection {
    fn emit(&mut self, tag: u32, arg: u32, index: usize, name: &str) {
        let mut bytes = vec![0; name.len() + 64];
        let n = k::gw_shape(
            &mut bytes,
            tag,
            arg,
            index as u32,
            self.caps,
            name.as_bytes(),
        )
        .unwrap();
        self.text.push_str(&written(bytes, n));
    }
    fn fields(&mut self, fields: &[exact_game_core::data::Field], parent: u32) -> Result<(), u32> {
        for (i, f) in fields.iter().enumerate() {
            self.admit(parent, 17, f.name)?;
            self.emit(17, f.tag, i, &format!("{:?}", f.name));
            self.visit(&f.shape, 17)?;
            self.emit(49, 0, 0, "");
        }
        Ok(())
    }
    fn admit(&self, parent: u32, kind: u32, name: &str) -> Result<(), u32> {
        if self.caps {
            let code = k::gw_payload(parent, kind, name.as_bytes()).unwrap();
            if code != 0 {
                return Err(code);
            }
        }
        Ok(())
    }
    fn visit(&mut self, s: &Shape, parent: u32) -> Result<(), u32> {
        use Shape::*;
        let (tag, arg) = match s {
            Bool => (0, 0),
            U8 => (1, 0),
            U16 => (2, 0),
            U32 => (3, 0),
            U64 => (4, 0),
            I8 => (5, 0),
            I16 => (6, 0),
            I32 => (7, 0),
            I64 => (8, 0),
            F32 => (9, 0),
            F64 => (10, 0),
            Str(n) => (11, n.0),
            Seq(_, n) => (12, n.0),
            Array(_, n) => (13, *n),
            Option(_) => (14, 0),
            Record(_) => (15, 0),
            Enum(_) => (16, 0),
        };
        self.admit(parent, tag, "")?;
        self.emit(tag, arg, 0, "");
        match s {
            Seq(v, _) | Array(v, _) | Option(v) => self.visit(v, tag)?,
            Record(r) => self.fields(&r.fields, tag)?,
            Enum(e) => {
                for (i, v) in e.variants.iter().enumerate() {
                    self.emit(18, v.tag, i, &format!("{:?}", v.name));
                    self.fields(&v.fields, 18)?;
                    self.emit(50, 0, 0, "");
                }
            }
            _ => return Ok(()),
        }
        self.emit(tag + 32, arg, 0, "");
        Ok(())
    }
}
pub(crate) fn reflect(s: &Shape, caps: bool) -> Result<String, u32> {
    let mut visitor = Reflection {
        caps,
        text: String::new(),
    };
    visitor.visit(s, 99)?;
    Ok(visitor.text)
}
pub(crate) fn shape(s: &Shape) -> String {
    reflect(s, false).unwrap()
}

include!("names.rs");
pub(crate) fn render_page<G: Game>(
    seed: u64,
    arguments: Shape,
    compact_maps: bool,
) -> Result<String, String> {
    let description = exact_game_core::authoring::describe::<G, ()>()
        .map_err(|e| format!("authoring description refused: {e:?}"))?;
    let mut commands = vec![exact_game_core::development::PREFIX.to_string()];
    for tool in &description.tools {
        if tool.role == exact_game_core::authoring::Role::Commands {
            if let exact_game_core::authoring::Node::Enum(_, _, variants) =
                &description.nodes[tool.node as usize]
            {
                commands.extend(variants.iter().map(|v| v.name.clone()));
            }
        }
    }
    let more = [arguments, InputEvent::shape()];
    let names = sidecar(&G::registration(), &more)?;
    let [arguments, input] = more;
    let maps = names
        .iter()
        .filter(|(id, (name, _))| {
            id.contains('/') && k::gw_scope(name.as_bytes(), false).unwrap() == 1
        })
        .count();
    let rows = names
        .iter()
        .filter(|(id, (name, shape))| {
            k::gw_include(
                compact_maps,
                maps as u32,
                id.contains('/'),
                matches!(shape, Some(Shape::Record(_))),
                name.as_bytes(),
            )
            .unwrap()
        })
        .map(|(id, (name, _))| format!("{id:?}:{name:?}"))
        .collect::<Vec<_>>()
        .join(",");
    Ok([
        export(5, &format!("{commands:?}"), 0),
        export(6, &shape(&input), 0),
        export(7, &shape(&arguments), 0),
        export(8, "", Sim::describe::<G>().tick_rate.into()),
        export(9, "", seed),
        export(10, &rows, 0),
    ]
    .concat())
}
