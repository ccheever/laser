pub(crate) trait TerminalClusters {
    fn term_indices(&self, paragraph: bool) -> impl Iterator<Item = (usize, &str)>;
    fn term_clusters(&self) -> impl Iterator<Item = &str> {
        self.term_indices(false).map(|(_, s)| s)
    }
}

const TERM_WINDOW: usize = 65536;
const TERM_BATCH: usize = 1024;

impl TerminalClusters for str {
    fn term_indices(&self, paragraph: bool) -> impl Iterator<Item = (usize, &str)> {
        term_chunks(self, paragraph, TERM_WINDOW)
    }
}

// Only slice on character boundaries. A K boundary can be at byte zero
// of the next loan or span arbitrarily many loans.
fn term_chunks(text: &str, paragraph: bool, window: usize) -> impl Iterator<Item = (usize, &str)> {
    let mut ends = vec![0; text.len().min(window) + 1];
    let mut state = [0; 6];
    let (mut base, mut end, mut start, mut at, mut n) = (0usize, 0usize, 0usize, 0usize, 0usize);
    std::iter::from_fn(move || {
        while at == n {
            if end == text.len() {
                return None;
            }
            base = end;
            end = text.floor_char_boundary((base + window).min(text.len()));
            let part = &text.as_bytes()[base..end];
            n = if text.len() <= window {
                crate::k::term_measure_boundaries(part, paragraph, &mut ends)
            } else {
                crate::k::term_measure_scan(
                    part,
                    paragraph,
                    end == text.len(),
                    &mut state,
                    &mut ends,
                )
            }
            .unwrap() as usize;
            assert!(n <= ends.len());
            at = 0;
        }
        let pos = start;
        start = base + ends[at] as usize;
        at += 1;
        Some((pos, &text[pos..start]))
    })
}

fn term_cluster_width(g: &str, window: usize) -> u32 {
    if g.len() <= window {
        return crate::k::term_measure_cluster_cols(g.as_bytes()).unwrap();
    }
    let mut carry = [0; 4];
    let mut end = g.len();
    loop {
        let start = g.ceil_char_boundary(end.saturating_sub(window));
        let cols =
            crate::k::term_measure_part(&g.as_bytes()[start..end], false, &mut carry).unwrap();
        if start == 0 {
            return cols.try_into().unwrap();
        }
        end = start;
    }
}

fn term_long_rows(
    text: &str,
    max: Option<usize>,
    preserve: bool,
    window: usize,
    batch: usize,
) -> impl Iterator<Item = (usize, &str, usize)> {
    let mut clusters = term_chunks(text, true, window).peekable();
    let mut parts = Vec::with_capacity(3 * batch);
    let mut words = vec![0; 6 * batch + 3];
    let mut state = [0; 10];
    let (mut at, mut n, mut finished) = (0, 0, false);
    std::iter::from_fn(move || {
        while at == n {
            if finished {
                return None;
            }
            parts.clear();
            for (i, g) in clusters.by_ref().take(batch) {
                parts.extend([
                    (i + g.len()) as u64,
                    term_cluster_width(g, window) as u64,
                    g.as_bytes()[0] as u64,
                ]);
            }
            finished = clusters.peek().is_none();
            n = crate::k::term_measure_flow(
                &parts,
                max.unwrap_or_default() as u64,
                max.is_some(),
                preserve,
                finished,
                &mut state,
                &mut words,
            )
            .unwrap() as usize;
            assert!(n <= words.len() / 3);
            at = 0;
        }
        let row = &words[3 * at..][..3];
        at += 1;
        let start = usize::try_from(row[0]).unwrap();
        Some((start, &text[start..row[1] as usize], row[2] as usize))
    })
}

fn term_dimensions(widths: impl Iterator<Item = usize>, batch: usize) -> [f32; 3] {
    let mut totals = [0; 2];
    let mut dims = [0.0; 3];
    let mut widths = widths.peekable();
    let mut part = Vec::with_capacity(batch);
    loop {
        part.clear();
        part.extend(widths.by_ref().take(batch).map(|w| w as u64));
        assert!(crate::k::term_measure_totals(&part, &mut totals, &mut dims).unwrap());
        if widths.peek().is_none() {
            return dims;
        }
    }
}
