// Each extra CpLiveImage holds an empty slot table and a bounded name
// loan. The leading slash is the empty locale delimiter of that image.
// The actual joined locale/zone may split inside a UTF-8 scalar.
const PAGE: usize = 65536;

fn keep_pages(ctx: &TimeContext) -> Result<Vec<Snapshot>, CoreFault> {
    let mut pages = Vec::new();
    if streamed(&ctx.locale, &ctx.time_zone) {
        let mut bytes = chunks(ctx);
        let mut key = Vec::with_capacity(PAGE + 1);
        loop {
            key.clear();
            key.push(b'/');
            key.extend(bytes.by_ref().take(PAGE));
            if key.len() == 1 {
                break;
            }
            let meta = [0, 0, 0, key.len() as u64];
            pages.push(Snapshot::new(meta, &mut key, &mut [0], &mut [])?);
        }
    }
    Ok(pages)
}
