use exact_game_core::{data::Shape, Data, Game, InputEvent, Registration, Sim};
use exact_game_web::k;

fn written(mut bytes: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= bytes.len());
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}

pub(crate) const TOO_LARGE: &str = "web schema exceeds 32-bit storage";

pub(crate) fn extent(n: usize, extra: usize) -> Result<u32, String> {
    u32::try_from(k::gw_extent(n as u64, extra as u64).unwrap()).map_err(|_| TOO_LARGE.to_owned())
}
pub(crate) fn expanded(pattern: &[u8], fields: &[(&str, u32)]) -> String {
    let mut dst = vec![];
    exact_game_web::wide::expand(&mut dst, pattern, fields);
    String::from_utf8(dst).unwrap()
}
pub(crate) fn export(slot: u32, value: &str, number: u64) -> Result<String, String> {
    let mut dst = [0; 96];
    let n = k::gw_export(&mut dst, slot, b"@", number).unwrap();
    Ok(expanded(&dst[..n as usize], &[(value, 0)]))
}
pub(crate) fn part(mode: u32, first: bool, key: &str, value: &str) -> Result<String, String> {
    let mut dst = [0; 96];
    let n = k::gw_part(&mut dst, mode, first, b"@", b"%").unwrap();
    Ok(expanded(
        &dst[..n as usize],
        &[(key, 1), (value, if mode == 4 { 1 } else { 0 })],
    ))
}
// Exact-name predicates in the shape protocol inspect at most eight bytes.
fn prefix(name: &str) -> &[u8] {
    &name.as_bytes()[..name.len().min(9)]
}
struct Reflection {
    caps: Option<(u32, u32)>,
    check: bool,
    text: String,
}
impl Reflection {
    fn visit(&mut self, node: Loan, parent: u32, index: u32) -> Result<(), u32> {
        let (tag, arg, _, name, count) = node.info().map_err(|_| 8u32)?;
        for cursor in 0.. {
            let req = k::gw_visit(tag, count, cursor).unwrap();
            let op = match req as u32 {
                0 => break,
                1 => {
                    if self.check {
                        let code = k::gw_payload(parent, tag, prefix(name)).unwrap();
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
            let label = part(0, true, name, "").map_err(|_| 8u32)?;
            let mut dst = [0; 64];
            let (seq, string) = self.caps.unwrap_or_default();
            let n = k::gw_shape(
                &mut dst,
                op,
                arg,
                index,
                self.caps.is_some(),
                seq,
                string,
                b"@",
            )
            .unwrap();
            self.text
                .push_str(&expanded(&dst[..n as usize], &[(&label, 0)]));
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
pub(crate) fn shape(s: &Shape) -> Result<String, String> {
    reflect(s, false).map_err(|_| TOO_LARGE.to_owned())
}

include!("names.rs");

pub(crate) fn render_page<G: Game>(
    seed: u64,
    arguments: Shape,
    compact_maps: bool,
) -> Result<String, String> {
    use exact_game_core::authoring::{describe, Node, Role};
    let description = match describe::<G, ()>() {
        Ok(d) => d,
        Err(e) => return Err(part(6, true, "", &format!("{e:?}"))?),
    };
    let mut commands = part(1, true, "", "")?;
    commands.push_str(&part(2, true, exact_game_core::development::PREFIX, "")?);
    extent(description.tools.len(), 0)?;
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
                commands.push_str(&part(2, false, &v.name, "")?);
            }
        }
    }
    commands.push_str(&part(3, true, "", "")?);
    let more = [arguments, InputEvent::shape()];
    let names = sidecar(&G::registration(), &more)?;
    extent(names.len(), 0)?;
    // The first component is a hex id (18 bytes), input or arguments.
    // Any scope separator occurs within the first 32 bytes.
    let maps = names
        .iter()
        .map(|(id, (name, _))| {
            k::gw_maps(&id.as_bytes()[..id.len().min(32)], prefix(name)).unwrap()
        })
        .sum();
    let mut rows = String::new();
    for (id, (name, s)) in names {
        if k::gw_include(
            compact_maps,
            maps,
            k::gw_scoped(&id.as_bytes()[..id.len().min(32)]).unwrap(),
            matches!(s, Some(Shape::Record(_))),
            prefix(name),
        )
        .unwrap()
        {
            rows.push_str(&part(4, rows.is_empty(), &id, name)?);
        }
    }
    let mut out = String::new();
    for cursor in 0.. {
        let slot = k::gw_page(cursor).unwrap();
        let line = match slot {
            0 => break,
            5 => export(slot, &commands, 0)?,
            6 => export(slot, &shape(&more[1])?, 0)?,
            7 => export(slot, &shape(&more[0])?, 0)?,
            8 => export(slot, "", Sim::describe::<G>().tick_rate.into())?,
            9 => export(slot, "", seed)?,
            10 => export(slot, &rows, 0)?,
            _ => unreachable!(),
        };
        out.push_str(&line);
    }
    Ok(out)
}
