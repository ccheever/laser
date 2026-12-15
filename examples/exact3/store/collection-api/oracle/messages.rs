use super::*;
use api::origin::{OriginRefusal, StoreWhy};
pub fn run() {
    let observe = |code: u32, a: u64, b: u64, c: u64, app: &str, name: &str, text: String| {
        let mut x = words(&[code]);
        for v in [a, b, c] {
            x.extend(v.to_le_bytes());
        }
        x.extend(wire(&app.to_string()));
        x.extend(wire(&name.to_string()));
        emit(62, &x, 0, text.as_bytes());
    };
    use DescriptorError::*;
    let a = 4294967295u32;
    for (i, e) in [
        DuplicateSource(a),
        DuplicateCollection(a),
        DuplicateField(a, 0),
        MissingField(a, 0),
        NullableProjection(a, 0),
        ApartField(a, 0),
        ApartCount(a),
        EmptyPrimary(a),
        InvalidPrefix(a),
        UnknownCollection(a, 0),
        DuplicateOwner(a, 0, 9),
        MissingOwner(a),
        OwnershipChanged(a),
        OpenStore(a, Refusal::Busy),
        PagedOwnershipChanged(a),
        PagedSourceOwnershipChanged(a),
        OpenSource(a, Refusal::Busy),
    ]
    .into_iter()
    .enumerate()
    {
        observe(
            i as u32 + 101,
            a as u64,
            if i == 13 || i == 16 { 15 } else { 0 },
            9,
            "",
            "",
            e.to_string(),
        );
    }
    use OriginRefusal::*;
    for (i, e) in [
        SourceAssigned,
        IdCollision,
        InvalidCatalog,
        OriginRefusal::Descriptor,
        ProductLinks {
            name: "é\u{301}あ\u{a0}\n\r\t\0\u{1}\"\\'".into(),
        },
        OtherApp {
            app: "app".into(),
            name: "β".into(),
        },
        NotOpen,
        Damaged,
        RecoveryRequired,
        EditSize(0),
        KeyPresent { index: 0 },
        KeyMissing { index: 0 },
        InvalidWrite {
            index: 0,
            reason: Invalid::Projection,
        },
        InvalidWindow(Invalid::Projection),
    ]
    .into_iter()
    .enumerate()
    {
        let (app, name) = match &e {
            ProductLinks { name } => ("", name.as_ref()),
            OtherApp { app, name } => (app.as_ref(), name.as_ref()),
            _ => ("", ""),
        };
        observe(
            i as u32 + 301,
            if i == 13 { 10 } else { 0 },
            10,
            0,
            app,
            name,
            e.to_string(),
        );
    }
    use StoreWhy::*;
    for (i, e) in [
        CorrectKeySize,
        UseApplicationKey,
        ReduceBatch,
        OpenAsCurrentWriter,
        RetryWhenAvailable,
        FreeSpaceAndRetry,
        ReopenStore,
        UseByteStoreDirectory,
        UseCompatibleBuild,
        RestoreIntactStore,
    ]
    .into_iter()
    .enumerate()
    {
        observe(315, i as u64, 0, 0, "", "", Store(e).to_string());
    }
}
