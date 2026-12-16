use ses_bindings as k;
use style::{Offer,OfferEvents,message};

impl SavedSplice {
    fn image(file: String, before: &str, after: &str, start: usize, end: usize) -> Self {
        let mut bytes = vec![0; 64+before.len()+after.len()];
        let n = k::ses_host_splice(before.as_bytes(),after.as_bytes(),start.try_into().unwrap(),
            end.try_into().unwrap(),&mut bytes).unwrap();
        let text = std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap();
        let (digest,rest) = text.split_at(64);
        let (was,written) = rest.split_at(end-start);
        Self { splice:SourceSplice {file,start,was:was.into(),written:written.into(),
            after_sha256:digest.into()}, undid:None, argument:false }
    }

    pub(super) fn style(edit: &crate::edit::Edit, place: &api::EditPlace) -> Self {
        Self::image(place.file.clone(),&edit.before,&edit.after,place.start,place.end)
    }

    pub(super) fn argument(mut self) -> Self {
        self.argument = true;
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
        let cut = k::ses_host_design(before.as_bytes(),after.as_bytes()).unwrap();
        Some(Self::image(file.into(),before,after,(cut >> 32) as usize,cut as u32 as usize))
    }
}

pub(super) fn argument_splice(edits: &[AcceptedEdit], index: usize) -> Option<&SourceSplice> {
    let rows: Vec<_> = edits.iter().enumerate().map(|(i,e)| {
        let saved = match &e.source {
            Some(UndoEdit::Splice(s)) => Some(s),
            _ => None,
        };
        let arg = k::ses_host_saved(saved.is_some(),saved.is_some_and(|s| s.argument),true).unwrap();
        k::SesAcceptedEdit { serial: i as u64, checkpoint:e.point.try_into().unwrap(), inverse:0,
            splice:if arg { (i+1).try_into().unwrap() } else { 0 } }
    }).collect();
    let key = k::ses_host_argument(&rows,rows.len().try_into().unwrap(),index.try_into().unwrap()).unwrap();
    Some(&edits[key.checked_sub(1)? as usize].saved().splice)
}

impl Held {
    pub(super) fn undo_head(&self, source: Option<&UndoEdit>) -> Option<usize> {
        let index = match source { Some(UndoEdit::Splice(s)) => s.undid, _ => None };
        let tag = |n: Option<usize>| n.map_or(0,|x| (x+1).try_into().unwrap());
        k::ses_host_head(self.edits.len().try_into().unwrap(),
            tag(self.edits.last().and_then(|e| e.head)),
            tag(index.and_then(|j| self.edits[j].previous)),
            source.is_some(),index.is_some()).unwrap().checked_sub(1).map(|x|x as usize)
    }
}
