// The generated record is the backing storage. Rust supplies contiguous
// loans and converts copied input and output values, never a row index.
type Root = (crate::SpaceId, crate::Solver, FragmentId);

#[derive(Default)]
pub struct AcceptedRoots {
    meta: Vec<u64>,
    pool: Vec<u64>,
    spare: Vec<u32>,
    rows: Vec<layout_k::LaAcceptedRoot>,
}

impl AcceptedRoots {
    fn decode(value: layout_k::LaAcceptedRoot) -> Root {
        use crate::Solver::*;
        let solver =
            [Block, Flex, Grid, Table, Sticky, Columns, Shapes, Balance][value.solver as usize];
        (
            crate::SpaceId(value.space),
            solver,
            FragmentId(value.fragment),
        )
    }
    fn read(&self, key: u64, iterate: bool, cursor: &mut [u64; 3]) -> Option<Root> {
        let mut row = [layout_k::LaAcceptedRoot::default()];
        match layout_k::la_accepted_read(
            &self.meta, &self.pool, &self.rows, key, iterate, cursor, &mut row,
        )
        .unwrap()
        {
            0 => None,
            1 => Some(Self::decode(row[0])),
            _ => panic!("K root storage limit"),
        }
    }
    pub fn get(&self, key: &NodeKey) -> Option<Root> {
        self.read(key.slot() as u64, false, &mut [0; 3])
    }
    pub fn contains_key(&self, key: &NodeKey) -> bool {
        self.get(key).is_some()
    }
    pub fn nodes(&self) -> impl Iterator<Item = (NodeKey, Root)> + '_ {
        let mut cursor = [0; 3];
        core::iter::from_fn(move || {
            let value = self.read(0, true, &mut cursor)?;
            Some((
                NodeKey {
                    index: cursor[1] as u32,
                    generation: cursor[2] as u32,
                },
                value,
            ))
        })
    }
    fn change(&mut self, op: u32, key: u64, input: layout_k::LaAcceptedRoot) -> Option<Root> {
        let mut row = [input];
        loop {
            let mut answer = [0; 3];
            let code = layout_k::la_accepted_change(
                &mut self.meta,
                &mut self.pool,
                &mut self.spare,
                &mut self.rows,
                op,
                key,
                &mut row,
                &mut answer,
            )
            .unwrap();
            let size = answer[0] as usize;
            match code {
                0 => {
                    if answer[1] != 0 {
                        self.meta.truncate(answer[1] as usize);
                        self.meta.shrink_to_fit();
                    }
                    if let Some(size) = token(answer[2]) {
                        self.pool.truncate(size);
                        self.pool.shrink_to_fit();
                        self.spare = Vec::new();
                        self.rows = Vec::new();
                    }
                    return (size == 1).then(|| Self::decode(row[0]));
                }
                1 => self.meta.resize(size, 0),
                2 => self.pool.resize(size, 0),
                3 => {
                    self.spare.resize(size, 0);
                    self.rows.resize(size, layout_k::LaAcceptedRoot::default());
                }
                _ => panic!("K root storage limit"),
            }
        }
    }
    pub fn insert(&mut self, key: NodeKey, (space, solver, fragment): Root) -> Option<Root> {
        let row = layout_k::LaAcceptedRoot {
            space: space.0,
            solver: solver as u32,
            fragment: fragment.0,
        };
        self.change(20, key.slot() as u64, row)
    }
    pub fn remove(&mut self, key: &NodeKey) -> Option<Root> {
        self.change(23, key.slot() as u64, layout_k::LaAcceptedRoot::default())
    }
    pub fn pop(&mut self) -> Option<Root> {
        self.change(26, 0, layout_k::LaAcceptedRoot::default())
    }
}
