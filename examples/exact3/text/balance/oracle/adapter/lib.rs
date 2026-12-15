//! ABI loans and the caller's measurement callback. The search cursor,
//! scoring, callback choice, budget and publication all live in K.
#![forbid(unsafe_code)]
use exact_layout::Budget;
use exact_layout_unit::LayoutUnit;
use exact_text::lines::BalanceSearch;
use laser_balance as k;
use std::task::Poll;

pub struct Balance {
    state: k::BalanceJob,
    words: Vec<u32>,
    costs: Vec<f64>,
    ends: Vec<u32>,
    wide: Option<Vec<u64>>,
    // Preserve the original unit tests' private length observations.
    #[cfg(test)]
    previous: Vec<()>,
    #[cfg(test)]
    current: Vec<()>,
}
impl Balance {
    pub fn new(
        opportunities: usize,
        greedy: &[usize],
        width: LayoutUnit,
        max_lines: usize,
    ) -> Self {
        Self::try_new(opportunities, greedy, width, max_lines)
            .expect("invalid or unrepresentable balance search")
    }
    pub fn try_new(
        opportunities: usize,
        greedy: &[usize],
        width: LayoutUnit,
        max_lines: usize,
    ) -> Result<Self, &'static str> {
        let too_large = "active balance storage exceeds the K slice ABI";
        u32::try_from(greedy.len()).map_err(|_| too_large)?;
        let Ok(n) = u32::try_from(opportunities) else {
            let input: Vec<_> = greedy.iter().map(|&i| i as u64).collect();
            let mut ends = vec![0; input.len()];
            match k::balance_wide(opportunities as u64, &input, max_lines as u64, &mut ends)
                .unwrap()
            {
                0 => {
                    return Ok(Self {
                        state: Default::default(),
                        words: vec![],
                        costs: vec![],
                        ends: vec![],
                        wide: Some(ends),
                        #[cfg(test)]
                        previous: vec![],
                        #[cfg(test)]
                        current: vec![],
                    })
                }
                6 => return Err(too_large),
                _ => return Err("invalid greedy endpoints"),
            }
        };
        let g: Vec<_> = greedy
            .iter()
            .map(|&i| u32::try_from(i))
            .collect::<Result<_, _>>()
            .map_err(|_| "invalid greedy endpoint")?;
        let mut words = vec![0; g.len().saturating_add(256).min(u32::MAX as usize)];
        let mut costs = Vec::new();
        let limit = u32::try_from(max_lines).unwrap_or(u32::MAX);
        let mut state =
            k::balance_search(n, &g, width.raw(), limit, &mut words, &mut costs).unwrap();
        if state.status == 5 {
            costs.resize(2 * (opportunities - g.len()), 0.);
            state = k::balance_search(n, &g, width.raw(), limit, &mut words, &mut costs).unwrap();
        }
        if state.status == 6 {
            return Err(too_large);
        }
        if state.status != 1 {
            return Err("invalid greedy endpoints");
        }
        Ok(Self {
            wide: None,
            state,
            words,
            costs,
            ends: vec![0; g.len()],
            #[cfg(test)]
            previous: vec![(); state.previous as usize],
            #[cfg(test)]
            current: vec![(); state.current as usize],
        })
    }
    pub fn poll(
        &mut self,
        budget: &mut Budget,
        mut measure: impl FnMut(usize, usize) -> f64,
    ) -> Poll<Vec<usize>> {
        BalanceSearch::poll(self, budget, &mut |i, j, _| Poll::Ready(measure(i, j)))
    }
}
pub fn search(n: usize, g: &[usize], w: LayoutUnit, max: usize) -> Box<dyn BalanceSearch> {
    Box::new(Balance::new(n, g, w, max))
}
impl BalanceSearch for Balance {
    fn poll(
        &mut self,
        b: &mut Budget,
        measure: &mut dyn FnMut(usize, usize, &mut Budget) -> Poll<f64>,
    ) -> Poll<Vec<usize>> {
        if let Some(ends) = &self.wide {
            return Poll::Ready(ends.iter().map(|&i| usize::try_from(i).unwrap()).collect());
        }
        let mut reply = None;
        loop {
            self.state = k::balance_step(
                &self.state,
                b.remaining,
                b.spent,
                reply.is_some(),
                reply.take().unwrap_or(0.),
                &mut self.words,
                &mut self.costs,
                &mut self.ends,
            )
            .unwrap();
            b.remaining = self.state.remaining;
            b.spent = self.state.spent;
            match self.state.status {
                0 => return Poll::Ready(self.ends.iter().map(|&v| v as usize).collect()),
                1 => return Poll::Pending,
                2 => {
                    reply = Some(std::task::ready!(measure(
                        self.state.start as usize,
                        self.state.end as usize,
                        b
                    )))
                }
                4 => {
                    let len = (self.words.len() * 2).min(u32::MAX as usize);
                    assert!(len > self.words.len());
                    self.words.resize(len, 0);
                }
                _ => panic!("invalid balance request"),
            }
        }
    }
}
pub fn select(
    n: usize,
    g: &[usize],
    w: LayoutUnit,
    max: usize,
    f: &mut dyn FnMut(usize, usize) -> f64,
) -> Vec<usize> {
    let mut job = Balance::new(n, g, w, max);
    loop {
        if let Poll::Ready(v) = job.poll(&mut Budget::new(u32::MAX), &mut *f) {
            return v;
        }
    }
}
