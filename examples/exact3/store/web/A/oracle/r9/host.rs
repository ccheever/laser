// Validation is generic over a host. It must not issue an I/O request.
use exact_store_files::{FileInventory,FileLayer,Refusal as FileError};
use exact_store_api::{Epoch,Refusal};
use std::path::Path;
struct NoIo;
impl FileInventory for NoIo {
    fn present(&self) -> Vec<u32> { unreachable!() }
}
impl FileLayer for NoIo {
    fn len(&mut self,_:u32) -> Result<u64,FileError> { unreachable!() }
    fn read(&mut self,_:u32,_:u64,_:&mut [u8]) -> Result<(),FileError> { unreachable!() }
    fn write(&mut self,_:u32,_:u64,_:&[u8]) -> Result<(),FileError> { unreachable!() }
    fn truncate(&mut self,_:u32,_:u64) -> Result<(),FileError> { unreachable!() }
    fn flush(&mut self,_:u32) -> Result<(),FileError> { unreachable!() }
}
impl exact_store_web::Host for NoIo {
    type Files=Self;
    fn files(&self,_:&Path) -> Result<Self,Refusal> { unreachable!() }
    fn claim_writer(&self,_:&mut Self,_:Epoch) -> Result<(),Refusal> { unreachable!() }
    fn allowance(&self,_:&Self) -> Option<u64> { unreachable!() }
    fn busy(&self,_:&Path) -> bool { unreachable!() }
}
