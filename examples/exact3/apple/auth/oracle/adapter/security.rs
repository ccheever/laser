// The query and change lists are K outputs. This is the bridge from each
// symbolic dictionary pair to the framework's CFTypeRef constants.
fn attributes(
    kind: u32,
    service: CFTypeRef,
    account: CFTypeRef,
    value: CFTypeRef,
    extra: &[(CFTypeRef, CFTypeRef)],
) -> Owned {
    let mut tags = [0; 8];
    let n = usize::try_from(crate::ffi::aa_security(kind, &mut tags).unwrap()).unwrap();
    // A skipped or corrupt binding must never issue an unscoped query.
    assert!(n > 0 && n <= tags.len());
    let mut pairs = Vec::with_capacity(n + extra.len());
    for &tag in &tags[..n] {
        // SAFETY: The framework constants are immutable. The three dynamic
        // values remain live until dictionary retains them.
        pairs.push(unsafe {
            match tag {
                1 => (kSecClass, kSecClassGenericPassword),
                2 => (kSecAttrService, service),
                3 => (kSecAttrAccount, account),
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

// One host operation per request. The options are native reference slots.
// Taking a slot on a release request drops its one create reference. Drop
// also protects live slots during unwinding through a caller's update hook.
fn drive(
    kind: u32,
    item: Item,
    bytes: &[u8],
    extra: &[(CFTypeRef, CFTypeRef)],
    call: impl FnOnce(CFTypeRef, CFTypeRef) -> i32,
) -> Result<(Vec<u8>, Option<Owned>), i32> {
    let mut update = Some(call);
    let (mut value, mut service, mut account, mut query, mut change, mut found) =
        (None, None, None, None, None, None);
    let mut raw = null();
    let mut length = 0;
    let mut result = Vec::new();
    let mut phase = 0;
    let mut rc = SUCCESS;
    let ptr = |slot: &Option<Owned>| slot.as_ref().unwrap().0;
    loop {
        phase = crate::ffi::aa_sec_step(kind, phase, status(rc).is_ok(), length).unwrap();
        match phase {
            1 => value = Some(data(bytes)),
            2 => service = Some(string(item.service)),
            3 => account = Some(string(item.account)),
            4 | 18 => {
                query = Some(attributes(
                    if phase == 18 { 3 } else { kind },
                    ptr(&service),
                    ptr(&account),
                    value.as_ref().map_or(null(), |v| v.0),
                    extra,
                ))
            }
            5 => drop(account.take().unwrap()),
            6 => drop(service.take().unwrap()),
            7 => change = Some(attributes(4, null(), null(), ptr(&value), &[])),
            // SAFETY: Dictionary slots remain live until the corresponding
            // releases. The query selects a single owned data result on success.
            8 => rc = unsafe { SecItemCopyMatching(ptr(&query), &mut raw) },
            9 => rc = unsafe { SecItemAdd(ptr(&query), std::ptr::null_mut()) },
            10 => rc = update.take().unwrap()(ptr(&query), ptr(&change)),
            11 => rc = unsafe { SecItemDelete(ptr(&query)) },
            12 => {
                assert!(!raw.is_null());
                found = Some(Owned(raw));
                // SAFETY: K only asks for this on a successful copy.
                length = unsafe { CFDataGetLength(ptr(&found)) }.try_into().unwrap();
            }
            13 => {
                // SAFETY: The CFData owns this span until the next release.
                let p = unsafe { CFDataGetBytePtr(ptr(&found)) };
                assert!(!p.is_null());
                result =
                    unsafe { std::slice::from_raw_parts(p, length.try_into().unwrap()) }.to_vec();
            }
            14 => drop(found.take().unwrap()),
            15 => drop(change.take().unwrap()),
            16 => drop(query.take().unwrap()),
            17 => drop(value.take().unwrap()),
            20 => return Ok((result, None)),
            21 => return Err(rc),
            22 => return Ok((result, query.take())),
            _ => panic!("invalid Security request {phase}"),
        }
    }
}
fn no_update(_: CFTypeRef, _: CFTypeRef) -> i32 {
    unreachable!()
}
fn update_with(
    item: Item,
    bytes: &[u8],
    call: impl FnOnce(CFTypeRef, CFTypeRef) -> i32,
) -> Result<(), i32> {
    drive(3, item, bytes, &[], call).map(drop)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Security;
impl Security {
    #[cfg(test)]
    fn query(item: Item, extra: &[(CFTypeRef, CFTypeRef)]) -> Owned {
        drive(6, item, &[], extra, no_update).unwrap().1.unwrap()
    }
}
impl SecOps for Security {
    fn copy(&self, item: Item) -> Result<Vec<u8>, i32> {
        drive(1, item, &[], &[], no_update).map(|r| r.0)
    }
    fn add(&self, item: Item, bytes: &[u8]) -> Result<(), i32> {
        drive(2, item, bytes, &[], no_update).map(drop)
    }
    fn update(&self, item: Item, bytes: &[u8]) -> Result<(), i32> {
        // SAFETY: The driver holds both K-selected dictionaries through the call.
        update_with(item, bytes, |q, c| unsafe { SecItemUpdate(q, c) })
    }
    fn delete(&self, item: Item) -> Result<(), i32> {
        drive(5, item, &[], &[], no_update).map(drop)
    }
}
