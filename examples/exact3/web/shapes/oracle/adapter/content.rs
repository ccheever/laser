pub(crate) struct Content(PieceTable);
fn parse(source: &str) -> Result<Content, String> {
    pieces(source).map(Content)
}
impl Content {
    fn emit(&self, mode: u32, site: usize) -> String {
        let mut args = self.0.words.clone();
        args[0] = mode;
        args[1] = site.try_into().unwrap();
        let fields = self.0.fields.iter().map(String::as_str).collect::<Vec<_>>();
        crate::shapes_bridge::emit(30, &args, &fields)
    }
    pub(crate) fn links_allowed(&self, allowed: impl Fn(&str) -> bool) -> bool {
        let data = self.emit(4, 0);
        let mut rest = data.as_str();
        while !rest.is_empty() {
            let size = rest[..10].parse::<usize>().unwrap();
            if !allowed(&rest[10..10 + size]) {
                return false;
            }
            rest = &rest[10 + size..];
        }
        true
    }
    pub(crate) fn html(&self, site: Option<usize>, links: Option<&mut Vec<String>>) -> String {
        if let Some(links) = links {
            let links = std::cell::RefCell::new(links);
            self.links_allowed(|s| {
                record_region_link(*links.borrow_mut(), s);
                true
            });
        }
        self.emit(site.is_some() as u32, site.unwrap_or(0))
    }
    pub(crate) fn rows(&self, site: usize) -> String {
        self.emit(2, site)
    }
    fn data(&self, site: usize) -> String {
        self.emit(3, site)
    }
}
