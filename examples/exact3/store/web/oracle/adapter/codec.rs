#[allow(unsafe_code)]
pub(crate) mod k {
    include!(env!("SW_BINDINGS"));

    pub(crate) fn outcome(code: u32) -> Result<u8, exact_store_api::Refusal> {
        use exact_store_api::Refusal::*;
        match code {
            0..=255 => Ok(code as u8),
            65536..=131071 => Err(UnsupportedFormat {
                version: code - 65536,
            }),
            131072 => Err(NotAByteStore),
            _ => Err(CannotRecover(
                [
                    "incomplete file header",
                    "file header checksum failed",
                    "invalid native file header",
                    "invalid native tear unit",
                    "invalid partition selector",
                    "run file header is cut short",
                    "invalid native run file header",
                    "run file is not the one the root names",
                    "run file's header and root entry differ on its kind",
                    "invalid manifest slot",
                    "invalid slots file length",
                    "no valid native root slot",
                    "root does not identify the selected store",
                    "two native heads have one generation",
                    "a head names a root above every valid root slot: the root slot was damaged",
                    "the root generation cannot advance",
                    "the epoch cannot advance",
                    "the last commit cannot advance",
                    "the next file number cannot advance",
                    "a native head names a missing durable head",
                    "a native head class has unequal ends",
                    "manifest generations are tied",
                    "invalid first log unit",
                    "complete log record does not follow its predecessor",
                    "complete log record has invalid entries or continuation",
                    "a surviving record proves that flushed log data is missing",
                    "missing initial log unit",
                    "invalid native log header",
                    "expected native log",
                    "log header names another file",
                    "short log header",
                    "an engine log header holds more than its fields",
                    "a root names a segment frame that is not there",
                    "a group's copy disagrees with its primary",
                    "the group origin could not reach the named segment",
                    "a later barrier witnesses damage before it",
                    "a frame's logical offset breaks the log",
                    "a frozen segment's chain ends short of the end its root names",
                    "run length differs from its manifest",
                    "run footer is missing",
                    "manifest names a file with a damaged run header",
                    "manifest names a file that is not a run",
                    "run footer failed validation",
                    "run footer counts more deletes than rows",
                    "the oldest run holds deletes",
                    "run footer disagrees with its manifest's first commit",
                    "runs are out of order",
                    "run index page checksum failed",
                    "run index page failed validation",
                    "run maximum key length is invalid",
                ][(code - 131073) as usize]
                    .into(),
            )),
        }
    }

    pub(crate) fn join(lo: u64, hi: u64) -> u128 {
        u128::from(lo) | (u128::from(hi) << 64)
    }
}
