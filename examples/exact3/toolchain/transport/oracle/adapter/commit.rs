// Serde's public trait can be invoked with arbitrary deserializers and
// admits records that parse would reject. Keep that entry point separate.
#[derive(Deserialize)]
#[serde(from = "ImportedRecord")]
pub struct CommitRecord {
    pub commit: String,
    storage: CommitStorage,
}

enum CommitStorage {
    Validated(crate::xtc_transport::Record),
    Imported(ImportedRecord),
}

impl From<ImportedRecord> for CommitRecord {
    fn from(mut value: ImportedRecord) -> Self {
        Self {
            commit: std::mem::take(&mut value.commit),
            storage: CommitStorage::Imported(value),
        }
    }
}

impl CommitRecord {
    fn part_count(&self) -> usize {
        match &self.storage {
            CommitStorage::Validated(row) => row.part_count(),
            CommitStorage::Imported(row) => row.parts.len(),
        }
    }

    fn pin(&self, rank: usize) -> (&str, &str, u64) {
        match &self.storage {
            CommitStorage::Validated(row) => row.pin(rank),
            CommitStorage::Imported(row) => {
                if rank == 0 {
                    return ("core", &row.core.hash, row.core.archive_bytes);
                }
                let (name, part) = row.parts.iter().nth(rank - 1).unwrap();
                (name, &part.hash, part.archive_bytes)
            }
        }
    }
}
