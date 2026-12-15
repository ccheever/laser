// The query and change lists are K outputs. This is the bridge from each
// symbolic dictionary pair to the framework's CFTypeRef constants.
fn attributes(kind: u32, item: Item, value: CFTypeRef, extra: &[(CFTypeRef, CFTypeRef)]) -> Owned {
    let (service, account) = (string(item.service), string(item.account));
    let mut tags = [0; 8];
    let n = crate::ffi::aa_security(kind, &mut tags).unwrap() as usize;
    // A skipped or corrupt binding must never issue an unscoped query.
    assert!(n > 0 && n <= tags.len());
    let mut pairs = Vec::with_capacity(n + extra.len());
    for &tag in &tags[..n] {
        // SAFETY: The framework constants are immutable. The three dynamic
        // values remain live until dictionary retains them.
        pairs.push(unsafe {
            match tag {
                1 => (kSecClass, kSecClassGenericPassword),
                2 => (kSecAttrService, service.0),
                3 => (kSecAttrAccount, account.0),
                4 => (kSecUseDataProtectionKeychain, kCFBooleanTrue),
                5 => (kSecValueData, value),
                6 => (
                    kSecAttrAccessible,
                    kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
                ),
                7 => (kSecReturnData, kCFBooleanTrue),
                8 => (kSecMatchLimit, kSecMatchLimitOne),
                _ => unreachable!(),
            }
        });
    }
    pairs.extend_from_slice(extra);
    dictionary(&pairs)
}
fn status(code: i32) -> Result<(), i32> {
    if crate::ffi::aa_sec_success(code).unwrap() {
        Ok(())
    } else {
        Err(code)
    }
}
fn update_with(
    item: Item,
    bytes: &[u8],
    call: impl FnOnce(CFTypeRef, CFTypeRef) -> i32,
) -> Result<(), i32> {
    let value = data(bytes);
    let query = attributes(3, item, null(), &[]);
    let change = attributes(4, item, value.0, &[]);
    status(call(query.0, change.0))
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Security;
impl Security {
    #[cfg(test)]
    fn query(item: Item, extra: &[(CFTypeRef, CFTypeRef)]) -> Owned {
        attributes(3, item, null(), extra)
    }
}
impl SecOps for Security {
    fn copy(&self, item: Item) -> Result<Vec<u8>, i32> {
        let q = attributes(1, item, null(), &[]);
        let mut found = null();
        // SAFETY: A successful match with a return-data request gives an
        // owned data object. Borrow the bytes only until its guard drops.
        status(unsafe { SecItemCopyMatching(q.0, &mut found) })?;
        let v = Owned(found);
        unsafe {
            let n = CFDataGetLength(v.0) as usize;
            if n == 0 {
                return Ok(Vec::new());
            }
            Ok(std::slice::from_raw_parts(CFDataGetBytePtr(v.0), n).to_vec())
        }
    }
    fn add(&self, item: Item, bytes: &[u8]) -> Result<(), i32> {
        let v = data(bytes);
        let q = attributes(2, item, v.0, &[]);
        status(unsafe { SecItemAdd(q.0, std::ptr::null_mut()) })
    }
    fn update(&self, item: Item, bytes: &[u8]) -> Result<(), i32> {
        update_with(item, bytes, |q, v| unsafe { SecItemUpdate(q, v) })
    }
    fn delete(&self, item: Item) -> Result<(), i32> {
        let q = attributes(5, item, null(), &[]);
        status(unsafe { SecItemDelete(q.0) })
    }
}
