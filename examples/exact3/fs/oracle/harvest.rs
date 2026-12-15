//! Test-only observer. Calls run entirely in the linked reference crate.
//! The caller is the unmodified seeded test binary, in serial test order.
pub use exact_fs::*;
use exact_grants::{GrantSet, Operation};
use std::io::Write;
type ResultFs = Result<FsResult, FsError>;
fn literal(s: &[u8]) -> String {
    let v: String = s.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{v}\"")
}
fn record(
    ctx: &FsContext,
    op: FsOp,
    p: &str,
    to: Option<&str>,
    data: Option<&[u8]>,
    direct: bool,
    outcome: ResultFs,
) -> ResultFs {
    let rights = |p: &str| {
        let path = p.to_string();
        ctx.grants
            .permits(&Operation::FsRead { path: path.clone() }) as u32
            + 2 * ctx.grants.permits(&Operation::FsWrite { path }) as u32
    };
    let flags = ctx.directories.is_some() as u32
        + 2 * ctx.roots.is_some_and(|r| r.home.is_some()) as u32
        + 4 * ctx.roots.is_some_and(|r| r.bundle.is_some()) as u32
        + 8 * ctx.documents.is_some() as u32
        + 16 * ctx.locks.is_some() as u32;
    let (tag, payload) = match &outcome {
        Ok(FsResult::Done) => (0, vec![]),
        Ok(FsResult::Bytes(v)) => (1, v.clone()),
        Ok(FsResult::Text(s)) => (2, s.as_bytes().to_vec()),
        Ok(FsResult::Stat(st)) => (3, st.mode.to_string().into_bytes()),
        Err(FsError::PermissionDenied(_)) => (104, vec![]),
        Err(FsError::OutsideRoot(_)) => (106, vec![]),
        Err(FsError::Denied {
            capability: "fs.read",
        }) => (101, vec![]),
        Err(FsError::Locked(_)) => (105, vec![]),
        Err(e) if e.to_string() == RESULT_LIMIT => (112, vec![]),
        Err(FsError::Io(_)) => (109, vec![]),
        _ => panic!("unhandled outcome {outcome:?}"),
    };
    let record=format!("op: {},path: {},to: {},has: {},context: {flags},rights: {},other: {},limit: {},direct: {direct},data: {},tag: {tag},payload: {}",op as u32,literal(p.as_bytes()),literal(to.unwrap_or("").as_bytes()),to.is_some(),rights(p),to.map_or(0,rights),ctx.limits.bytes,literal(data.unwrap_or_default()),literal(&payload));
    writeln!(
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("EFS_RECORD").unwrap())
            .unwrap(),
        "{record}"
    )
    .unwrap();
    outcome
}
pub fn run_with_context(
    c: &FsContext,
    o: FsOp,
    p: &str,
    t: Option<&str>,
    d: Option<&[u8]>,
) -> ResultFs {
    record(
        c,
        o,
        p,
        t,
        d,
        false,
        exact_fs::run_with_context(c, o, p, t, d),
    )
}
pub fn run(
    g: &GrantSet,
    dirs: Option<&AppDirectories>,
    o: FsOp,
    p: &str,
    t: Option<&str>,
    d: Option<&[u8]>,
) -> ResultFs {
    let ctx = FsContext {
        directories: dirs,
        ..FsContext::new(g)
    };
    record(&ctx, o, p, t, d, false, exact_fs::run(g, dirs, o, p, t, d))
}
pub fn run_with_documents(
    g: &GrantSet,
    dirs: Option<&AppDirectories>,
    docs: Option<&Documents>,
    o: FsOp,
    p: &str,
    t: Option<&str>,
    d: Option<&[u8]>,
) -> ResultFs {
    let ctx = FsContext {
        directories: dirs,
        documents: docs,
        ..FsContext::new(g)
    };
    record(
        &ctx,
        o,
        p,
        t,
        d,
        false,
        exact_fs::run_with_documents(g, dirs, docs, o, p, t, d),
    )
}
pub fn run_with_limits(
    g: &GrantSet,
    dirs: Option<&AppDirectories>,
    docs: Option<&Documents>,
    limits: ResultLimits,
    o: FsOp,
    p: &str,
    t: Option<&str>,
    d: Option<&[u8]>,
) -> ResultFs {
    let ctx = FsContext {
        directories: dirs,
        documents: docs,
        limits,
        ..FsContext::new(g)
    };
    record(
        &ctx,
        o,
        p,
        t,
        d,
        false,
        exact_fs::run_with_limits(g, dirs, docs, limits, o, p, t, d),
    )
}
pub fn run_document(
    g: &GrantSet,
    docs: Option<&Documents>,
    o: FsOp,
    p: &str,
    d: Option<&[u8]>,
) -> ResultFs {
    let ctx = FsContext {
        documents: docs,
        ..FsContext::new(g)
    };
    record(
        &ctx,
        o,
        p,
        None,
        d,
        true,
        exact_fs::run_document(g, docs, o, p, d),
    )
}
