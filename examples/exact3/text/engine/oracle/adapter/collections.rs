// Payloads still have Rust references and destructors until their producers
// are ported. K decides page transitions, positions, charges and batch sizes.
use engine_k as k;

async fn chunk(work: &mut Work, left: usize, collect: bool) -> usize {
    let mut w = work.loan();
    let amount = k::te_next_chunk(&mut w, left.try_into().unwrap(), collect).unwrap();
    work.steps = w.steps;
    if amount < 0 {
        checkpoint().await;
    }
    amount.unsigned_abs() as usize
}

pub(crate) async fn filled<T: Copy>(work: &mut Work, value: T, len: usize) -> Vec<T> {
    let mut dst = Vec::with_capacity(len);
    grow(work, &mut dst, value, len).await;
    dst
}

pub(crate) async fn grow<T: Copy>(work: &mut Work, dst: &mut Vec<T>, value: T, len: usize) {
    while dst.len() < len {
        let n = chunk(work, len - dst.len(), false).await;
        dst.resize(dst.len() + n, value);
    }
}

pub(crate) async fn copied<T: Copy>(work: &mut Work, src: &[T]) -> Vec<T> {
    let mut dst = Vec::with_capacity(src.len());
    extend(work, &mut dst, src).await;
    dst
}

pub(crate) async fn extend<T: Copy>(work: &mut Work, dst: &mut Vec<T>, mut src: &[T]) {
    while !src.is_empty() {
        let n = chunk(work, src.len(), false).await;
        dst.extend_from_slice(&src[..n]);
        src = &src[n..];
    }
}

pub(crate) async fn collect<T>(
    work: &mut Work,
    mut src: impl ExactSizeIterator<Item = T>,
) -> Vec<T> {
    let mut dst = Vec::with_capacity(src.len());
    while let Some(value) = src.next() {
        assert_eq!(chunk(work, 1, true).await, 1);
        dst.push(value);
    }
    dst
}

#[derive(Clone, Debug)]
pub(crate) struct Parts<T> {
    cursor: k::TeParts,
    pages: Vec<Vec<T>>,
}
impl<T> Default for Parts<T> {
    fn default() -> Self {
        Self {
            cursor: k::te_parts_new().unwrap(),
            pages: vec![vec![]],
        }
    }
}
impl<T> Parts<T> {
    pub(crate) fn len(&self) -> usize {
        self.cursor.count as usize
    }

    pub(crate) fn push(&mut self, value: T) {
        assert!(k::te_parts_add(&mut self.cursor).unwrap());
        if self.pages.len() <= self.cursor.full as usize {
            self.pages.push(Vec::with_capacity(256));
        }
        self.pages[self.cursor.full as usize].push(value);
    }

    pub(crate) fn pop(&mut self) -> Option<T> {
        if !k::te_parts_take(&mut self.cursor).unwrap() {
            return None;
        }
        self.pages.truncate(self.cursor.full as usize + 1);
        self.pages.last_mut().unwrap().pop()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.pages.iter().flatten()
    }
    pub(crate) fn last(&self) -> Option<&T> {
        let at = usize::try_from(k::te_parts_last_index(self.cursor).unwrap()).ok()?;
        let loc = k::te_parts_index(self.cursor, at as u32).unwrap() as u64;
        self.pages[(loc >> 32) as usize].get(loc as u32 as usize)
    }
    pub(crate) fn last_mut(&mut self) -> Option<&mut T> {
        let at = usize::try_from(k::te_parts_last_index(self.cursor).unwrap()).ok()?;
        Some(self.get_mut(at))
    }

    pub(crate) fn get_mut(&mut self, at: usize) -> &mut T {
        let loc = k::te_parts_index(self.cursor, at.try_into().unwrap()).unwrap();
        let pair = u64::try_from(loc).unwrap();
        &mut self.pages[(pair >> 32) as usize][pair as u32 as usize]
    }

    // A page loan crosses the boundary only after K grants the transfer.
    async fn visit(self, work: &mut Work, mut output: Option<&mut Vec<T>>) {
        let cost = if output.is_some() {
            k::te_page_charges(core::mem::size_of::<T>().try_into().unwrap()).unwrap()
        } else {
            1
        };
        let mut visit = k::te_visit_open(self.cursor.full, cost, output.is_some()).unwrap();
        let mut pages = self.pages.into_iter();
        loop {
            let mut w = work.loan();
            let status = k::te_visit_next(&mut visit, &mut w).unwrap();
            work.steps = w.steps;
            match status {
                0 => return,
                1 => checkpoint().await,
                2 => {
                    let page = pages.next().unwrap();
                    if let Some(dst) = &mut output {
                        dst.extend(page);
                    }
                }
                other => panic!("invalid page visit {other}"),
            }
        }
    }
    pub(crate) async fn gather(self, work: &mut Work) -> Vec<T> {
        let mut dst = Vec::with_capacity(self.len());
        self.visit(work, Some(&mut dst)).await;
        dst
    }
    pub(crate) async fn discard(self, work: &mut Work) {
        self.visit(work, None).await;
    }
    pub(crate) fn retire(self, arena: &exact_layout::FragmentArena)
    where
        T: 'static,
    {
        match release_k::te_retire_decision(self.cursor.full).unwrap() {
            1 => self.pages.into_iter().for_each(drop),
            2 => arena.retire_values(self.pages.into_iter()),
            e => panic!("invalid page count {e}"),
        }
    }
}
