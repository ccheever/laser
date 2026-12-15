use super::*;
use crate::{RegionLinks, StyleColumn};
use core::any::Any;
use exact_core::keyed::tree::Node;
use exact_core::scene_delta::Field;
use exact_core::style_ir::{StyleOperand, StylePropId as P, StyleRule, StyleValue};
use exact_core_eval::Trap;
pub(crate) fn pads_rows(p: &Plan, parent: NodesId) -> bool {
    basic(p).query(4, parent.0, 0)[0] != 0
}
pub(crate) fn rules(p: &Plan, id: NodesId, column: StyleColumn, out: &mut Vec<StyleRule>) {
    let a = Facts::new::<0>(p, None, Some(column), false).query(6, id.0, out.len() as u32);
    for item in a[1..].chunks_exact(4) {
        let value = match item[1] {
            1 => StyleValue::Factor(item[2]),
            2 => StyleValue::Length(item[2] as i32),
            3 => StyleValue::Keyword(item[2] as u16),
            _ => unreachable!(),
        };
        out.push(StyleRule {
            selector: Default::default(),
            specificity: 0,
            order: item[3],
            property: P(item[0] as u16),
            operand: StyleOperand::Implied(value),
        });
    }
}
type Program = Box<dyn Any>;
struct Cells {
    program: Program,
    links: RegionLinks,
    fields: Vec<u32>,
}
impl Cells {
    fn get(program: &dyn Any, op: u32) -> Result<(&Self, bool), Trap> {
        let c = program.downcast_ref::<Cells>();
        let action = k::cp_cells_dispatch(c.map_or(&[][..], |c| &c.fields), op).unwrap();
        c.filter(|_| action != 0)
            .map(|p| (p, action == 2))
            .ok_or(Trap::Malformed { pc: 0 })
    }
    fn apply(&self, nodes: &mut [Node<Value>]) {
        // Lend a preorder view of the host's nested Vec records for one call.
        let mut stack: Vec<_> = nodes.iter_mut().rev().collect();
        let mut declarations = vec![];
        let mut destinations = vec![];
        while let Some(node) = stack.pop() {
            declarations.push(node.declaration);
            destinations.push(&mut node.fields);
            stack.extend(node.children.iter_mut().rev());
        }
        let mut buf = vec![0; 16 * declarations.len()];
        assert_eq!(
            k::cp_cells_apply(&self.fields, &declarations, &mut buf),
            Ok(0)
        );
        for (fields, record) in destinations.into_iter().zip(buf.chunks_exact(16)) {
            for item in record.chunks_exact(4) {
                let prop = item[0];
                let value = match item[1] {
                    0 => continue,
                    1 => Value::Number(f64::from_bits(wide(&item[2..]))),
                    2 => Value::str("border-box"),
                    _ => unreachable!(),
                };
                fields.push((Field::Style(P(prop as u16), false), Some(value)));
            }
        }
    }
}
pub(crate) fn authored(program: &dyn Any) -> &dyn Any {
    let c = program.downcast_ref::<Cells>();
    if k::cp_cells_authored(c.map_or(&[][..], |c| &c.fields)).unwrap() {
        &*c.unwrap().program
    } else {
        program
    }
}
pub(crate) fn select(
    p: &Plan,
    column: StyleColumn,
    mut links: RegionLinks,
    program: Program,
) -> (RegionLinks, Program) {
    let fields =
        Facts::new::<0>(p, None, Some(column), false).query(10, links.kept.is_some() as u32, 0);
    if fields[0] == 0 {
        return (links, program);
    }
    let cells = Box::new(Cells {
        program,
        links,
        fields,
    });
    links.render = |erased, p, scope, previous, writes, hook| {
        let (cells, apply) = Cells::get(erased, 0)?;
        let (mut nodes, live) =
            (cells.links.render)(&*cells.program, p, scope, previous, writes, hook)?;
        if apply {
            cells.apply(&mut nodes);
        }
        Ok((nodes, live))
    };
    if let Some(k) = links.kept.as_mut() {
        k.rows = |erased| {
            let (c, _) = Cells::get(erased, 1).ok()?;
            (c.links.kept?.rows)(&*c.program)
        };
        k.occurrences = |erased, p, region, scope, kept| {
            let (c, _) = Cells::get(erased, 2)?;
            (c.links.kept.expect("keyed cell").occurrences)(&*c.program, p, region, scope, kept)
        };
        k.occurrence = |erased,
                        p,
                        region,
                        path,
                        context,
                        scope,
                        previous,
                        writes,
                        live,
                        keyed,
                        index,
                        hook| {
            let (c, apply) = Cells::get(erased, 3)?;
            let mut row = (c.links.kept.expect("keyed cell").occurrence)(
                &*c.program,
                p,
                region,
                path,
                context,
                scope,
                previous,
                writes,
                live,
                keyed,
                index,
                hook,
            )?;
            if apply {
                c.apply(&mut row.nodes);
            }
            Ok(row)
        };
    }
    (links, cells)
}
