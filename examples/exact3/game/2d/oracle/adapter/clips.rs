fn acquire_clip(
    &mut self,
    out: &mut Records<'_>,
    old_key: Option<ClipKey>,
    new_rect: Option<[f32; 4]>,
) -> (Option<ClipId>, Option<ClipKey>, Option<ClipKey>) {
    let key = new_rect.map(|a| a.map(f32::to_bits));
    let count = self.clips.len();
    self.clip_words.resize((count + 1) * 5, 0);
    let result = crate::g2::g2_clip_acquire(
        &mut self.clip_words,
        count.try_into().unwrap(),
        old_key.as_ref().map(|a| &a[..]).unwrap_or_default(),
        key.as_ref().map(|a| &a[..]).unwrap_or_default(),
    )
    .unwrap();
    let slot = result as u32 as usize;
    let id = match (result >> 32) & 15 {
        0 => None,
        1 | 2 => Some(self.clips[slot]),
        3 => {
            out.update_clip(self.clips[slot], new_rect.unwrap());
            Some(self.clips[slot])
        }
        4 => {
            let id = out.alloc_clip(new_rect.unwrap());
            self.clips.push(id);
            Some(id)
        }
        _ => unreachable!(),
    };
    self.clip_words.truncate(self.clips.len() * 5);
    (id, key, if result >> 36 != 0 { old_key } else { None })
}
fn release_clip(&mut self, out: &mut Records<'_>, key: Option<ClipKey>) {
    let slot = crate::g2::g2_clip_release(
        &mut self.clip_words,
        key.as_ref().map(|a| &a[..]).unwrap_or_default(),
    )
    .unwrap();
    if slot != u32::MAX {
        out.free_clip(self.clips.remove(slot as usize));
        self.clip_words.truncate(self.clips.len() * 5);
    }
}
