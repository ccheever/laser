use crate::{ffi, AuthError};
#[derive(Clone, Debug)]
pub struct AuthConfig {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub callback_uri: String,
    pub access_secret: String,
}
pub(crate) fn invalid(tag: u32) -> AuthError {
    use std::sync::OnceLock;
    static HELP: [OnceLock<String>; 10] = [const { OnceLock::new() }; 10];
    AuthError::InvalidConfig(HELP[tag as usize].get_or_init(|| {
        let mut bytes = vec![0; 128];
        let len = ffi::oa_help(tag, &mut bytes).unwrap();
        bytes.truncate(len as usize);
        String::from_utf8(bytes).unwrap()
    }))
}

fn buffer(size: u64) -> Result<Vec<u8>, AuthError> {
    let n = usize::try_from(size).map_err(|_| AuthError::Storage)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(n).map_err(|_| AuthError::Storage)?;
    bytes.resize(n, 0);
    Ok(bytes)
}

fn field(mut value: &str, role: u32) -> Result<(), AuthError> {
    let mut state = 1;
    loop {
        let (piece, rest) = value.split_at(value.floor_char_boundary(65536));
        state = ffi::oa_piece(piece.as_bytes(), role, state).map_err(|_| AuthError::Storage)?;
        if state == 0 || rest.is_empty() {
            return if state == 2 {
                Ok(())
            } else {
                Err(invalid(role))
            };
        }
        value = rest;
    }
}

impl AuthConfig {
    fn urls(&self) -> [&[u8]; 4] {
        [
            self.issuer.as_bytes(),
            self.authorization_endpoint.as_bytes(),
            self.token_endpoint.as_bytes(),
            self.callback_uri.as_bytes(),
        ]
    }

    pub fn validate(&self) -> Result<(), AuthError> {
        let mut sizes = [0; 2];
        let mut used = 0;
        let mut urls = self.urls();
        for url in &mut urls {
            let next = used + url.len() as u64;
            if !ffi::oa_config_room(next, 0, 0, 0, &mut sizes).map_err(|_| AuthError::Storage)? {
                // Marshal an unrepresentable URL as invalid in its own position.
                *url = &[];
            } else {
                used = next;
            }
        }
        if !ffi::oa_config_room(used, 0, 0, 0, &mut sizes).map_err(|_| AuthError::Storage)? {
            return Err(AuthError::Storage);
        }
        let [issuer, auth, token, callback] = urls;
        let size = sizes[0];
        let tag = ffi::oa_endpoints(
            issuer,
            auth,
            token,
            callback,
            &mut buffer(size)?,
            &mut buffer(size)?,
            &mut buffer(2 * size)?,
            &mut buffer(2 * size)?,
            &mut [0; 2],
        )
        .map_err(|_| AuthError::Storage)?;
        if tag != 0 {
            return Err(invalid(tag));
        }
        field(&self.client_id, 5)?;
        for scope in &self.scopes {
            field(scope, 6)?;
        }
        if !ffi::oa_field(self.access_secret.as_bytes(), 7).unwrap_or(false) {
            return Err(invalid(7));
        }
        Ok(())
    }

    pub(crate) fn checked(&self) -> Result<([u64; 135], Vec<u8>), AuthError> {
        let mut sizes = [0; 2];
        let urls = self.urls().iter().map(|v| v.len() as u64).sum();
        let framed = self.scopes.iter().map(|s| 4 + s.len() as u64).sum();
        if !ffi::oa_config_room(
            urls,
            framed,
            self.client_id.len() as u64,
            self.access_secret.len() as u64,
            &mut sizes,
        )
        .map_err(|_| AuthError::Storage)?
        {
            self.validate()?;
            return Err(AuthError::Storage);
        }
        let mut scopes = Vec::new();
        scopes
            .try_reserve_exact(framed as usize)
            .map_err(|_| AuthError::Storage)?;
        for s in &self.scopes {
            scopes.extend(
                u32::try_from(s.len())
                    .map_err(|_| AuthError::Storage)?
                    .to_le_bytes(),
            );
            scopes.extend_from_slice(s.as_bytes());
        }
        let mut words = [0; 135];
        let [size, bank_size] = sizes;
        let mut bank = buffer(bank_size)?;
        let [issuer, auth, token, callback] = self.urls();
        let result = ffi::oa_open(
            issuer,
            auth,
            token,
            callback,
            self.client_id.as_bytes(),
            self.access_secret.as_bytes(),
            &scopes,
            &mut buffer(size)?,
            &mut buffer(size)?,
            &mut buffer(2 * size)?,
            &mut buffer(2 * size)?,
            &mut words,
            &mut bank,
        )
        .map_err(|_| AuthError::Storage)?;
        match result {
            0 => {
                bank.truncate(words[0] as usize);
                Ok((words, bank))
            }
            1..=7 => Err(invalid(result)),
            _ => Err(AuthError::Storage),
        }
    }
}
pub fn callback_scheme(raw: &str) -> Result<String, AuthError> {
    let size = ffi::oa_query_room(raw.len() as u64).map_err(|_| AuthError::Storage)?;
    if size == 0 {
        return Err(invalid(4));
    }
    let mut tmp = buffer(size)?;
    let n = ffi::oa_url(raw.as_bytes(), 3, &mut tmp).map_err(|_| AuthError::Storage)? as usize;
    if n == 0 {
        return Err(invalid(4));
    }
    tmp.truncate(n);
    String::from_utf8(tmp).map_err(|_| invalid(4))
}
