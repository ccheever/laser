use crate::lc_inline_abi as k;
use exact_layout::*;

pub fn rows(family: &str) -> impl Iterator<Item = Vec<&'static str>> + '_ {
    let data = include_str!("../../data/controls-paragraph-runs.tsv");
    let mut row = [0; 3];
    std::iter::from_fn(move || {
        match k::lc_inline_run_row(data.as_bytes(), family.as_bytes(), &mut row).unwrap() {
            0 => None,
            1 => Some(data[row[1] as usize..row[2] as usize].split('\t').collect()),
            _ => panic!("invalid run cursor"),
        }
    })
}

fn start(kind: u32, width: i32, advance: f32) -> [u32; 7] {
    let mut state = [0; 7];
    assert!(k::lc_inline_job_start(kind, width, advance.to_bits(), &mut state).unwrap());
    state
}

pub fn layout(
    tree: SimpleTree,
    root: NodeKey,
    solver: Solver,
    width: i32,
    advance: f32,
) -> Result<(LayoutSession, FragmentId), LayoutRefusal> {
    let mut state = start(0, width, advance);
    let mut registry = SolverRegistry::new(exact_layout_block::block_factory);
    exact_layout_block::register_block(&mut registry);
    exact_layout_flex::register_flex(&mut registry);
    let releases = LayoutReleases::default();
    let id = state[3].into();
    let mut job = releases.into_job(id, state[3].into(), tree, registry);
    let space = ConstraintSpace::root(
        [
            Available::Definite(LayoutUnit::from_raw(state[4] as i32)),
            Available::MaxContent,
        ],
        EnvRevision(state[3].into()),
    );
    job.start(root, space, solver)?;
    let id = drive(&mut job, &mut state)?;
    Ok((job, id))
}

pub fn paragraph(
    mut tree: SimpleTree,
    text: &str,
    style: TextStyle,
    advance: f32,
) -> (LayoutSize, std::rc::Rc<Vec<LineRecord>>) {
    let mut state = start(1, 0, advance);
    let root = tree.insert(
        None,
        BoxStyle {
            display: Display::Block,
            size: [LengthValue::Px(state[4] as f32), LengthValue::Auto],
            ..Default::default()
        },
    );
    tree.set_text_style(root, style);
    tree.set_text(root, text.into());
    let releases = LayoutReleases::default();
    let mut job = releases.job(
        state[3].into(),
        state[3].into(),
        tree,
        SolverRegistry::new(exact_layout_block::block_factory),
    );
    job.start(root, ConstraintSpace::default(), Solver::Block)
        .unwrap();
    let id = drive(&mut job, &mut state).unwrap();
    let root = job.arena().get(id);
    (root.size, job.arena().lines(root.lines.unwrap()))
}

fn drive<O: std::borrow::Borrow<LayoutReleases<SimpleTree>>>(
    job: &mut LiveJob<SimpleTree, O>,
    state: &mut [u32; 7],
) -> Result<FragmentId, LayoutRefusal> {
    loop {
        let poll = job.step(&mut Budget::new(state[2].into()));
        let (event, count) = match &poll {
            Poll::Yielded => (1, 0),
            Poll::NeedsShaping(batch) => (2, batch.requests.len().try_into().unwrap()),
            Poll::Done(_) => (3, 0),
            Poll::Refused(_) => (4, 0),
        };
        let active = k::lc_inline_job_poll(event, count, state).unwrap();
        match (active, poll) {
            (1, _) => (),
            (2, Poll::NeedsShaping(batch)) => {
                let mut requests = batch.requests.into_iter();
                while state[0] == 2 {
                    let (ticket, input) = requests.next().unwrap();
                    let run = DeterministicShaper {
                        em: f32::from_bits(state[5]),
                    }
                    .shape(&input.request());
                    job.deliver_shaping(ticket, Ok(run)).unwrap();
                    k::lc_inline_job_poll(5, 0, state).unwrap();
                }
                assert!(requests.next().is_none());
            }
            (3, Poll::Done(answer)) => return Ok(answer.root),
            (4, Poll::Refused(reason)) => return Err(reason),
            (5, other) => panic!("{other:?}"),
            _ => panic!("invalid layout action"),
        }
    }
}
