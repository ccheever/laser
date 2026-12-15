// Additional replay on the SQLite backend. The real numbered and native
// file-host targets run separately with their original Directory types.
extern crate self as exact_store_file_host;
use exact_store_api::{Admission, Epoch, Refusal, StoreDirectory};
use exact_store_sqlite::{Sqlite, SqliteDirectory};
use std::path::Path;
#[derive(Default)]
pub struct Directory;
impl StoreDirectory for Directory {
    type Handle = Sqlite;
    fn open(&self, path: &Path, epoch: Epoch) -> Result<Sqlite, Refusal> {
        SqliteDirectory.open(path, epoch)
    }
    fn open_next(&self, path: &Path) -> Result<(Sqlite, Epoch), Refusal> {
        SqliteDirectory.open_next(path)
    }
    fn open_next_when(
        &self,
        path: &Path,
        admit: &mut Admission<'_>,
    ) -> Result<Option<(Sqlite, Epoch)>, Refusal> {
        SqliteDirectory.open_next_when(path, admit)
    }
    fn close(&self, handle: Sqlite) -> Result<(), Refusal> {
        SqliteDirectory.close(handle)
    }
    fn destroy(&self, path: &Path) -> Result<(), Refusal> {
        SqliteDirectory.destroy(path)
    }
}
#[path = "file_host/mod.rs"]
mod schedules;
