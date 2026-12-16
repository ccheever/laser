// The K page number selects a host loan. Each adjacency list fits a
// separate slice even with every other public entity as a neighbor.
#[derive(Default, Clone)]
struct Page {
    rows: Vec<u32>,
    edges: Vec<Vec<u32>>,
}

#[derive(Default, Clone)]
struct Pages(Vec<Page>);

impl Pages {
    fn address(id: u32) -> (usize, usize) {
        let s = k::game_space_page_address(id).unwrap();
        (s.at as usize, s.count as usize)
    }
    fn rent(&mut self, id: u32) -> (&mut [u32], &mut Vec<u32>) {
        let (p, i) = Self::address(id);
        if p >= self.0.len() {
            self.0.resize_with(p + 1, Page::default);
        }
        let page = &mut self.0[p];
        if i >= page.edges.len() {
            page.rows.resize((i + 1) * 8, 0);
            page.edges.resize_with(i + 1, Vec::new);
        }
        (&mut page.rows[i * 8..][..8], &mut page.edges[i])
    }
    fn migrate(rows: &[u32], edges: &[u32]) -> Self {
        let mut pages = Self::default();
        let mut next = 0;
        loop {
            let from = k::game_space_page_source(rows, next).unwrap();
            let at = from.at as usize * 14;
            if at == rows.len() {
                break;
            }
            let span = k::game_space_graph_span(rows, from.count).unwrap();
            let (row, list) = pages.rent(from.count);
            assert!(k::game_space_graph_copy(&rows[at..][..8], row).unwrap());
            list.resize(span.count as usize, 0);
            assert!(
                k::game_space_graph_copy(&edges[span.at as usize..][..list.len()], list).unwrap()
            );
            next = from.at + 1;
        }
        pages
    }
    fn neighbors(&self, id: u32) -> &[u32] {
        let (p, i) = Self::address(id);
        self.0
            .get(p)
            .and_then(|page| page.edges.get(i))
            .map_or(&[], Vec::as_slice)
    }
    fn visit(&self, b: &k::SpaceBox3, except: u64, mut emit: impl FnMut(Entity)) {
        let mut hits = Vec::new();
        for (p, page) in self.0.iter().enumerate() {
            if page.rows.is_empty() {
                continue;
            }
            hits.resize(page.edges.len(), 0);
            let n = k::game_space_page_scan(&page.rows, p as u32, b, except, &mut hits).unwrap();
            for &v in &hits[..n as usize] {
                emit(Entity {
                    index: (v >> 32) as u32,
                    generation: v as u32,
                });
            }
        }
    }
    fn link(list: &mut Vec<u32>, id: u32, add: bool) {
        if add {
            list.push(0);
        }
        let n = k::game_space_page_edge(list, id, add).unwrap();
        list.truncate(n as usize);
    }
    fn detach(&mut self, id: u32) -> Vec<u32> {
        let mut old = std::mem::take(self.rent(id).1);
        for &j in &old {
            Self::link(self.rent(j).1, id, false);
        }
        old.clear();
        old
    }
    fn remove(&mut self, id: u32) {
        let (p, i) = Self::address(id);
        if self.0.get(p).and_then(|page| page.edges.get(i)).is_none() {
            return;
        }
        k::game_space_page_set(
            self.rent(id).0,
            0,
            &Default::default(),
            Default::default(),
            true,
        )
        .unwrap();
        self.detach(id);
    }
    fn update(&mut self, e: Entity, b: Aabb, margin: Vec3) {
        let id = e.index;
        let (row, _) = self.rent(id);
        match k::game_space_page_set(row, e.generation, &bounds(b), point(margin), false).unwrap() {
            0 => return,
            1 => {}
            3 => panic!("invalid spatial envelope"),
            4 => panic!("nonfinite spatial envelope"),
            other => panic!("unexpected page status {other}"),
        }
        let envelope = k::game_space_page_box(row).unwrap();
        let mut list = self.detach(id);
        self.visit(&envelope, id.into(), |other| {
            Self::link(&mut list, other.index, true)
        });
        for &j in &list {
            Self::link(self.rent(j).1, id, true);
        }
        *self.rent(id).1 = list;
    }
}
