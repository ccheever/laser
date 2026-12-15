use super::*;
use exact_plan::collection::Paging;
/// The reply and the request URLs that determine where it can page.
pub struct PageReply<'a> {
    pub body: &'a [u8],
    pub headers: &'a [(String, String)],
    pub first_url: &'a str,
    pub current_url: &'a str,
}

/// The projected rows and the next request, absent on the final page.
pub type DecodedPage = (Value, Option<NextRequest>);

#[derive(Debug)]
pub struct NextRequest {
    pub token: String,
    /// Request this URL with the source's existing method and headers.
    pub url: String,
}

#[derive(Debug)]
pub enum PageFailure {
    Rows(Option<super::MappedFieldFailure>),
    CursorShape(String, &'static str),
    Link(&'static str, &'static str),
    CrossOriginNext(String, String, &'static str),
    InvalidRequestUrl,
}
// K answers u32::MAX when a buffer is too small; grow and ask again.
pub fn normalized_request_url(s: &str) -> Option<String> {
    let mut cap = wire::end(16, s.len().checked_mul(4)?).ok()?;
    loop {
        let mut dst = vec![0; cap];
        let mut work = vec![0; wire::end(s.len(), cap).ok()?];
        let (clean, normalized) = work.split_at_mut(s.len());
        let n = k::fetch_normalize(s.as_bytes(), clean, normalized, &mut dst).ok()?;
        if n == u32::MAX {
            cap = wire::end(cap, cap).ok()?;
            continue;
        }
        dst.truncate(n as usize);
        return (n != 0).then(|| String::from_utf8(dst).unwrap());
    }
}
pub fn decode_bound_paged_spelled(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    paging: &Paging,
    reply: PageReply,
) -> (Result<DecodedPage, PageFailure>, Counts) {
    decode_bound_paged(p, row, ty, &[], paging, reply)
}
pub fn decode_bound_paged(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    paths: &[String],
    paging: &Paging,
    reply: PageReply,
) -> (Result<DecodedPage, PageFailure>, Counts) {
    let cursor = paging.body_cursor();
    let a = apply(
        p,
        row,
        ty,
        reply.body,
        None,
        if paths.is_empty() { 1 } else { 3 },
        paths,
        cursor.map(|x| x.0),
        (0, 0),
    );
    let mut counts = a.counts();
    let result = (|| {
        let more = match k::fetch_continuation(a.v, &a.t, cursor.is_some()).unwrap() {
            0 => None,
            1 => {
                return Err(PageFailure::CursorShape(
                    cursor.unwrap().0.into(),
                    wire::kind(a.t[17]),
                ))
            }
            2 => return Err(PageFailure::Rows(a.mismatch())),
            3 => next(&reply, &mut counts, false)?.map(|url| NextRequest {
                token: url.clone(),
                url,
            }),
            4 => {
                let start = a.t[15] as usize;
                let token =
                    String::from_utf8(a.b[start..start + a.t[16] as usize].to_vec()).unwrap();
                Some(NextRequest {
                    url: cursor_url(reply.first_url, cursor.unwrap().1, &token)
                        .ok_or(PageFailure::InvalidRequestUrl)?,
                    token,
                })
            }
            _ => unreachable!(),
        };
        let rows = a.result().unwrap();
        Ok((rows, more))
    })();
    (result, counts)
}
fn cursor_url(base: &str, key: &str, token: &str) -> Option<String> {
    let params = wire::end(key.len(), token.len()).ok()?;
    let mut dst = vec![0; wire::end(base.len(), 3 * params + 2).ok()?];
    let n = k::fetch_cursor(base.as_bytes(), key.as_bytes(), token.as_bytes(), &mut dst).ok()?;
    dst.truncate(n as usize);
    String::from_utf8(dst).ok()
}
pub(crate) fn next(
    reply: &PageReply,
    counts: &mut Counts,
    repeat: bool,
) -> Result<Option<String>, PageFailure> {
    let too_large = |_| PageFailure::InvalidRequestUrl;
    let mut data = Wire::new();
    for (name, value) in reply.headers {
        let p = data.reserve(4).map_err(too_large)?;
        data.range(p, name).map_err(too_large)?;
        data.range(p + 2, value).map_err(too_large)?
    }
    let urls = wire::end(reply.first_url.len(), reply.current_url.len()).map_err(too_large)?;
    let len = wire::end(data.b.len(), urls).map_err(too_large)?;
    let mut cap = wire::end(16, 4 * len).map_err(too_large)?;
    let (code, t, buf, dst) = loop {
        let [mut buf, mut base, mut clean, mut normalized, mut dst] =
            std::array::from_fn(|_| vec![0; cap]);
        let mut t = [0; 4];
        let code = k::fetch_link(
            reply.first_url.as_bytes(),
            reply.current_url.as_bytes(),
            &data.b,
            &data.w[16..],
            repeat,
            &mut buf,
            &mut base,
            &mut clean,
            &mut normalized,
            &mut dst,
            &mut t,
        )
        .unwrap();
        if code != 7 {
            break (code, t, buf, dst);
        }
        cap = wire::end(cap, cap).map_err(too_large)?;
    };
    #[cfg(all(test, debug_assertions))]
    {
        counts.link_fields += t[0] as usize;
        counts.link_bytes += t[1] as usize;
    }
    let _ = counts;
    let text = |mut b: Vec<u8>, n: u32| {
        b.truncate(n as usize);
        String::from_utf8(b).unwrap()
    };
    use PageFailure::*;
    match code {
        0 => Ok(None),
        1 => Err(Link(
            "MalformedLink",
            "send a Link like </items?p=2>; rel=next",
        )),
        2 => Err(Link("MultipleNextLinks", "send one next Link")),
        3 => Err(Link("FragmentNext", "remove the next Link fragment")),
        4 => Err(CrossOriginNext(
            text(buf, t[2]),
            text(dst, t[3]),
            "send a next Link on the first request's scheme, host and port",
        )),
        5 => Err(InvalidRequestUrl),
        6 => Ok(Some(text(dst, t[2]))),
        _ => unreachable!(),
    }
}
