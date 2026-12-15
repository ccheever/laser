use crate::{
    document::{Element, Node},
    lc as k,
    lc_store::host::Session,
    property::Property,
};
use exact_layout::{
    Budget, Direction, FrameAnswer, FrameStep, LayoutSides, LayoutUnit, Overflow, ScrollGeometry,
    SolverFrame, StepContext,
};
use std::{cell::RefCell, rc::Rc};

fn payload(size: [i32; 2], g: ScrollGeometry) -> [i32; 10] {
    let p = g.port;
    let o = g.overflow;
    [
        size[0],
        size[1],
        p.x.raw(),
        p.y.raw(),
        p.width.raw(),
        p.height.raw(),
        o.x.raw(),
        o.y.raw(),
        o.width.raw(),
        o.height.raw(),
    ]
}
#[derive(Clone)]
pub(crate) struct Measurements(Rc<RefCell<Session>>);
impl Default for Measurements {
    fn default() -> Self {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        Self(Rc::new(RefCell::new(s)))
    }
}
impl Measurements {
    pub fn observe(&self, frame: Box<dyn SolverFrame>) -> Box<dyn SolverFrame> {
        Box::new(ObserveMeasurement {
            frame,
            measured: self.clone(),
        })
    }
    pub fn agrees(&self, index: usize, size: [i32; 2], g: ScrollGeometry) -> bool {
        self.0
            .borrow_mut()
            .agrees(0, index.try_into().unwrap(), &payload(size, g))
            .unwrap()
    }
    #[cfg(all(test, debug_assertions))]
    pub fn work(&self) -> [usize; 2] {
        [false, true].map(|lookups| self.0.borrow_mut().work(0, lookups).unwrap() as usize)
    }
}
struct ObserveMeasurement {
    frame: Box<dyn SolverFrame>,
    measured: Measurements,
}
impl SolverFrame for ObserveMeasurement {
    fn step(&mut self, ctx: &mut StepContext<'_>, budget: &mut Budget) -> FrameStep {
        let step = self.frame.step(ctx, budget);
        let mut parent = u32::MAX;
        let mut data = None;
        if let FrameStep::Finish(FrameAnswer::Layout(id)) = step {
            parent = ctx
                .tree
                .parent(ctx.node)
                .map_or(u32::MAX, |p| ctx.tree.style(p).display as u32);
            let f = ctx.arena.get(id);
            data = f
                .scroll
                .as_deref()
                .map(|g| payload([f.size.width.raw(), f.size.height.raw()], *g));
        }
        let status = self
            .measured
            .0
            .borrow_mut()
            .observe(
                0,
                ctx.node.index,
                parent,
                matches!(step, FrameStep::Finish(FrameAnswer::Layout(_))),
                data.as_ref().map_or(&[][..], |x| &x[..]),
            )
            .unwrap();
        assert_ne!(status, 2, "measurement allocation failed");
        step
    }
}

const AXES: [Overflow; 5] = [
    Overflow::Visible,
    Overflow::Hidden,
    Overflow::Clip,
    Overflow::Scroll,
    Overflow::Auto,
];

pub fn policies(document: &Node) -> Vec<[Overflow; 2]> {
    let mut queue = vec![document];
    let mut nodes = Vec::new();
    let mut i = 0;
    while i < queue.len() {
        let node = queue[i];
        let tag = match node.element {
            Element::Div => 0,
            Element::Span => 1,
            Element::Button => 2,
            Element::Image(_) => 3,
            #[cfg(test)]
            Element::Svg(_) => 4,
            #[cfg(test)]
            Element::EmptyImage => 5,
        };
        let mut fields = [u32::MAX; 3];
        for property in &node.properties {
            match property {
                Property::Overflow(v) => fields[0] = *v as u32,
                Property::OverflowX(v) => fields[1] = *v as u32,
                Property::OverflowY(v) => fields[2] = *v as u32,
                _ => (),
            }
        }
        nodes.extend([
            tag,
            fields[0],
            fields[1],
            fields[2],
            queue.len() as u32,
            node.children.len() as u32,
        ]);
        queue.extend(&node.children);
        i += 1;
    }
    let mut result = vec![0; queue.len()];
    let mut stack = vec![0; queue.len()];
    assert_eq!(
        k::lc_scroll_hosts_policies(&nodes, &mut stack, &mut result).unwrap(),
        queue.len() as i64
    );
    result
        .into_iter()
        .map(|v| [AXES[(v & 255) as usize], AXES[(v >> 8) as usize]])
        .collect()
}
fn pack(p: &[[Overflow; 2]]) -> Vec<u32> {
    p.iter()
        .map(|[x, y]| *x as u32 | ((*y as u32) << 8))
        .collect()
}
fn unpack(bits: Vec<u32>) -> Vec<[bool; 2]> {
    bits.into_iter().map(|b| [b & 1 != 0, b & 2 != 0]).collect()
}
pub fn initial(p: &[[Overflow; 2]], current: bool) -> Vec<[bool; 2]> {
    let mut bars = vec![0; p.len()];
    assert!(k::lc_scroll_hosts_initial(&pack(p), current, &mut bars).unwrap());
    unpack(bars)
}
pub fn overflows(extent: i32, port: i32) -> bool {
    k::lc_scroll_hosts_overflows(extent, port).unwrap()
}
pub fn activate(
    p: &[[Overflow; 2]],
    bars: &[[bool; 2]],
    frozen: &mut [bool],
    published: impl Iterator<Item = (usize, ScrollGeometry, bool)>,
) -> Vec<[bool; 2]> {
    let b: Vec<_> = bars
        .iter()
        .map(|[x, y]| *x as u32 | ((*y as u32) << 1))
        .collect();
    let mut flags: Vec<_> = frozen.iter().map(|&v| v as u32).collect();
    let rows: Vec<_> = published
        .flat_map(|(i, g, m)| {
            [
                i as i32,
                g.overflow.width.raw(),
                g.overflow.height.raw(),
                g.port.width.raw(),
                g.port.height.raw(),
                m as i32,
            ]
        })
        .collect();
    let mut next = vec![0; b.len()];
    assert!(k::lc_scroll_hosts_activate(&pack(p), &b, &mut flags, &rows, &mut next).unwrap());
    for (f, x) in frozen.iter_mut().zip(flags) {
        *f = x != 0;
    }
    unpack(next)
}
pub fn gutters([v, h]: [bool; 2], direction: Direction, pixels: [u16; 2]) -> LayoutSides {
    let mut sides = [0; 4];
    assert!(k::lc_scroll_hosts_gutters(
        v as u32 | ((h as u32) << 1),
        direction as u32,
        pixels[0] as u32,
        pixels[1] as u32,
        &mut sides
    )
    .unwrap());
    let [left, right, top, bottom] = sides.map(LayoutUnit::from_raw);
    LayoutSides {
        left,
        right,
        top,
        bottom,
    }
}
pub const OBSERVATION: &str = include_str!("../data/classic-scrollbars.json");
pub fn measured_gutters() -> [u16; 2] {
    let mut pixels = [0; 2];
    assert!(k::lc_scroll_hosts_measured_gutters(&mut pixels).unwrap());
    pixels.map(|v| v as u16)
}
