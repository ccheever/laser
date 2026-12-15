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

pub(crate) fn part(mode: u32, first: bool, key: &str, value: &str) -> String {
    let mut dst = vec![0; 64 + 6 * (key.len() + value.len())];
    let n = k::gw_part(&mut dst, mode, first, key.as_bytes(), value.as_bytes()).unwrap();
    written(dst, n)
}
struct Reflection {
    caps: Option<(u32, u32)>,
    check: bool,
    text: String,
}
impl Reflection {
    fn visit(&mut self, node: Loan, parent: u32, index: u32) -> Result<(), u32> {
        let (tag, arg, _, name, count) = node.info();
        for cursor in 0.. {
            let req = k::gw_visit(tag, count, cursor).unwrap();
            let op = match req as u32 {
                0 => break,
                1 => {
                    if self.check {
                        let code = k::gw_payload(parent, tag, name.as_bytes()).unwrap();
                        if code != 0 {
                            return Err(code);
                        }
                    }
                    tag
                }
                2 => {
                    let i = (req >> 32) as u32;
                    self.visit(node.child(i as usize), tag, i)?;
                    continue;
                }
                close => close,
            };
            let label = part(0, true, name, "");
            let mut dst = vec![0; 64 + label.len()];
            let (seq, string) = self.caps.unwrap_or_default();
            let n = k::gw_shape(
                &mut dst,
                op,
                arg,
                index,
                self.caps.is_some(),
                seq,
                string,
                label.as_bytes(),
            )
            .unwrap();
            self.text.push_str(&written(dst, n));
        }
        Ok(())
    }
}
pub(crate) fn reflect(s: &Shape, check: bool) -> Result<String, u32> {
    let caps = check.then(|| (k::gw_limit(false).unwrap(), k::gw_limit(true).unwrap()));
    let mut visitor = Reflection {
        caps,
        check,
        text: String::new(),
    };
    visitor.visit(Loan::S(s), 99, 0)?;
    Ok(visitor.text)
}
pub(crate) fn shape_with_caps(s: &Shape, caps: Option<(u32, u32)>) -> String {
    let mut visitor = Reflection {
        caps,
        check: false,
        text: String::new(),
    };
    visitor.visit(Loan::S(s), 99, 0).unwrap();
    visitor.text
}
pub(crate) fn shape(s: &Shape) -> String {
    shape_with_caps(s, None)
}

include!("names.rs");

pub(crate) fn render_page<G: Game>(
    seed: u64,
    arguments: Shape,
    compact_maps: bool,
) -> Result<String, String> {
    use exact_game_core::authoring::{describe, Node, Role};
    let description = describe::<G, ()>().map_err(|e| part(6, true, "", &format!("{e:?}")))?;
    let mut commands = part(1, true, "", "");
    commands.push_str(&part(2, true, exact_game_core::development::PREFIX, ""));
    for tool in &description.tools {
        let role = tool.role == Role::Commands;
        if !k::gw_commands(role, true).unwrap() {
            continue;
        }
        let variants = match &description.nodes[tool.node as usize] {
            Node::Enum(_, _, v) => Some(v),
            _ => None,
        };
        if k::gw_commands(role, variants.is_some()).unwrap() {
            for v in variants.unwrap() {
                commands.push_str(&part(2, false, &v.name, ""));
            }
        }
    }
    commands.push_str(&part(3, true, "", ""));
    let more = [arguments, InputEvent::shape()];
    let names = sidecar(&G::registration(), &more)?;
    let maps = names
        .iter()
        .map(|(id, (name, _))| k::gw_maps(id.as_bytes(), name.as_bytes()).unwrap())
        .sum();
    let mut rows = String::new();
    for (id, (name, s)) in names {
        if k::gw_include(
            compact_maps,
            maps,
            k::gw_scoped(id.as_bytes()).unwrap(),
            matches!(s, Some(Shape::Record(_))),
            name.as_bytes(),
        )
        .unwrap()
        {
            rows.push_str(&part(4, rows.is_empty(), &id, name));
        }
    }
    let mut out = String::new();
    for cursor in 0.. {
        let slot = k::gw_page(cursor).unwrap();
        let line = match slot {
            0 => break,
            5 => export(slot, &commands, 0),
            6 => export(slot, &shape(&more[1]), 0),
            7 => export(slot, &shape(&more[0]), 0),
            8 => export(slot, "", Sim::describe::<G>().tick_rate.into()),
            9 => export(slot, "", seed),
            10 => export(slot, &rows, 0),
            _ => unreachable!(),
        };
        out.push_str(&line);
    }
    Ok(out)
}
