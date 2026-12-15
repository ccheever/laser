use exact_data_seam::{HttpScheduling, Request};

pub fn flags(q: &Request) -> u32 {
    [
        q.continuation.is_some(),
        q.storage.is_some(),
        q.surface.is_some(),
        q.stream,
        q.socket,
        q.listen.is_some(),
        q.long_poll.is_some(),
        q.upload_progress,
        q.body_from.is_some(),
        q.body_to.is_some(),
        q.held,
        matches!(q.http, HttpScheduling::Independent { .. }),
        !q.body.is_empty(),
        q.prefetch,
        q.timeout_ms.is_some(),
        q.idle_timeout_ms.is_some(),
        !q.headers.is_empty(),
    ]
    .into_iter()
    .enumerate()
    .fold(0, |n, (i, v)| n | (u32::from(v) << i))
}

pub const FROM: &[&str] = &[
    "",
    "exactBodyFrom must be an app:/ path",
    "exactBodyFrom: a path is at most 4096 bytes",
    "exactBodyFrom: an app:/ path has no . or .. segment",
    "fetch: a request has one body: body or exactBodyFrom",
    "exactBodyFrom: a WebSocket sends no body",
    "fetch: a GET or HEAD request cannot have a body",
    "only HTTP takes exactBodyFrom",
];
pub const TO: &[&str] = &[
    "",
    "exactBodyTo must be an app:/ path",
    "exactBodyTo: a path is at most 4096 bytes",
    "exactBodyTo: an app:/ path has no . or .. segment",
    "exactBodyTo: a stream's body is its messages, not a file",
    "exactBodyTo: a HEAD reply has no body to write",
    "",
    "only HTTP takes exactBodyTo",
];
pub const TIME: &[&str] = &[
    "",
    "an idle timeout must be 1 to 3600000 ms",
    "only a WebSocket stream takes an idle timeout",
    "a request timeout must be 1 to 3600000 ms",
    "a stream has no timeout",
    "only HTTP takes a timeout",
];
pub const LIMIT: &[&str] = &[
    "",
    "independent HTTP response limit must be 1..=64 MiB",
    "exactBodyTo: the response limit must be 1 byte to 1 GiB",
];
pub const UP: &[&str] = &[
    "",
    "exactUploadProgress reports an upload's progress to its stream: give exactStream too",
    "exactUploadProgress: a WebSocket sends no body",
    "exactUploadProgress: an upload is an http: or https: request",
    "exactUploadProgress: a long poll sends no body",
    "exactUploadProgress: a GET or HEAD request sends no body",
    "exactUploadProgress: an upload follows its redirects",
];
pub const POLL: &[&str] = &["",
    "exactLongPoll: a long poll is an HTTP request's, not other host work's",
    "exactLongPoll asks again for an answer that keeps coming: it is a stream's",
    "exactLongPoll: a long poll is HTTP, not a WebSocket",
    "exactLongPoll: a long poll is a GET with no body",
    "exactLongPoll.cursor is the query parameter the cursor goes in, a name of 1 to 256 characters",
    "exactLongPoll.from is the reply's field the cursor comes from: a name, or two joined by one `.`, of 1 to 256 characters"];
