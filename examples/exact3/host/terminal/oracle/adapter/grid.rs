impl Grid {
    fn render_projection(
        &self,
        mode: u32,
        row: Option<usize>,
        prev: Option<&Grid>,
    ) -> (usize, String) {
        let cells = if let Some(y) = row {
            &self.cells[y * self.cols..(y + 1) * self.cols]
        } else {
            &self.cells[..]
        };
        let plane = pack_cells(cells.iter(), |i| self.url(i));
        let prior = prev.filter(|g| g.cols == self.cols && g.rows == self.rows);
        let before = prior.map_or_else(Vec::new, |g| pack_cells(g.cells.iter(), |i| g.url(i)));
        let rows = row.map_or(self.rows, |_| 1);
        let mut out = vec![0; plane.len() + (cells.len() + rows + 1) * 128];
        let (x, y) = self.cursor.unwrap_or_default();
        let result = crate::k::term_grid_render(
            mode,
            self.cols.try_into().unwrap(),
            rows.try_into().unwrap(),
            self.colors as u32,
            &plane,
            &before,
            prior.is_some(),
            self.cursor.is_some(),
            x.try_into().unwrap(),
            y.try_into().unwrap(),
            &mut out,
        )
        .unwrap();
        assert_ne!(result, u64::MAX);
        out.truncate(result as u32 as usize);
        ((result >> 32) as usize, String::from_utf8(out).unwrap())
    }
}
