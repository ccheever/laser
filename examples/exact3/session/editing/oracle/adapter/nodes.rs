fn nodes_at<'a>(&'a self, path: &'a Path, head: Span) -> impl Iterator<Item = usize> + 'a {
    edit_nodes(self, path, head).into_iter()
}
