use ses_bindings as k;
use style::{Offer,OfferEvents,message};

impl SavedSplice {
    fn image(file: String, before: &str, after: &str, start: usize, end: usize, captured: Option<&str>) -> Self {
        let (was,written,digest)=if style::parts::wide(before.len().max(after.len()).max(captured.map_or(0,str::len))) {
            style::parts::image(before,after,start,end,captured)
        } else {
            let mut digest = [0;64];
            let mut was = vec![0;captured.map_or(end-start,str::len)];
            let mut written = vec![0;after.len()-(before.len()-end)-start];
            let n = k::ses_host_splice(before.as_bytes(),after.as_bytes(),
                captured.unwrap_or_default().as_bytes(),captured.is_some(),start as u32,
                end as u32,&mut digest,&mut was,&mut written).unwrap();
            assert_eq!(n, (64 + was.len() + written.len()) as i64);
            let was = String::from_utf8(was).unwrap();
            let written = String::from_utf8(written).unwrap();
            (was,written,String::from_utf8(digest.to_vec()).unwrap())
        };
        Self { splice:SourceSplice {file,start,was,written,
            after_sha256:digest.into()}, link:k::ses_host_saved_link(0,false).unwrap() }
    }

    pub(super) fn style(edit: &crate::edit::Edit, place: &api::EditPlace) -> Self {
        Self::image(place.file.clone(),&edit.before,&edit.after,place.start,place.end,Some(&place.was))
    }

    pub(super) fn argument(mut self) -> Self {
        self.link = k::ses_host_saved_link(0,true).unwrap();
        self
    }

    pub(super) fn design(dir: &Path, path: &Path, before: &str, after: &str) -> Option<Self> {
        let root = dir.canonicalize().ok()?;
        let resolved = path.canonicalize().ok()?;
        let relative = resolved.strip_prefix(&root);
        let original = path.strip_prefix(dir);
        let rooted = path.strip_prefix(&root);
        let file = match k::ses_host_path(relative.is_ok(),original.is_ok(),rooted.is_ok()).unwrap() {
            0 => return None,
            1 => original.unwrap(),
            2 => rooted.unwrap(),
            3 => relative.unwrap(),
            _ => unreachable!(),
        }.to_str()?;
        if style::parts::wide(before.len().max(after.len())) {
            let (start,end)=style::parts::design(before,after);
            return Some(Self::image(file.into(),before,after,start,end,None));
        }
        let cut = k::ses_host_design(before.as_bytes(),after.as_bytes()).unwrap();
        Some(Self::image(file.into(),before,after,(cut >> 32) as usize,cut as u32 as usize,None))
    }
}

pub(super) fn argument_splice(edits: &[AcceptedEdit], index: usize) -> Option<&SourceSplice> {
    // Project only a borrowed page. The Rust one-based conversion stays
    // inside the nonempty branch so it follows this crate's overflow mode.
    let mut page = [k::SesHostVisit::default();64];
    for chunk in edits.chunks(page.len()) {
        for (dst,e) in page.iter_mut().zip(chunk) {
            let saved = match &e.source {
                Some(UndoEdit::Splice(s)) => Some(s.link),
                _ => None,
            };
            *dst=k::SesHostVisit { point:e.point as u64, present:u32::from(saved.is_some()),
                link:saved.unwrap_or_default() };
        }
        let result=k::ses_host_visit(&page,chunk.len() as u32,(index+1) as u64).unwrap();
        match result {
            -1 => continue,
            0 => return None,
            n => return Some(&chunk[(n-1) as usize].saved().splice),
        }
    }
    None
}

impl Held {
    pub(super) fn undo_head(&self, source: Option<&UndoEdit>) -> Option<usize> {
        let index = match source {
            Some(UndoEdit::Splice(s)) => s.link.inverse.checked_sub(1).map(|i|i as usize),
            _ => None,
        };
        let tag = |n: Option<usize>| n.map_or(0,|x| x as u64+1);
        k::ses_host_head(self.edits.len() as u64,
            tag(self.edits.last().and_then(|e| e.head)),
            tag(index.and_then(|j| self.edits[j].previous)),
            source.is_some(),index.is_some()).unwrap().checked_sub(1).map(|x|x as usize)
    }
}
