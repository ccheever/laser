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
    // The public error borrows a static string. K selects the message
    // each time. Map identical bytes to storage with that lifetime.
    const TEXT: &[&str] = &[
        "Use an HTTPS or loopback HTTP URL without credentials or fragments.",
        "Use a valid authorization URL and omit OAuth parameters from its query.",
        "Use a valid token URL and omit OAuth parameters from its query.",
        "Use a custom callback scheme and omit OAuth parameters from its query.",
        "Configure a valid OAuth client ID without control characters.",
        "Configure OAuth scopes without whitespace or control characters.",
        "Use an access secret name matching [a-z0-9._-]{1,64} without a leading period.",
        "Use a loopback HTTP token URL for the fixture.",
        "Use an HTTPS token URL.",
    ];
    let mut bytes = [0; 128];
    let len = ffi::oa_help(tag, &mut bytes).unwrap() as usize;
    let text = TEXT
        .iter()
        .copied()
        .find(|s| s.as_bytes() == &bytes[..len])
        .expect("unrecognized K configuration diagnostic");
    AuthError::InvalidConfig(text)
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
        for (index, raw) in self.urls().into_iter().enumerate() {
            let role = index as u32;
            let size = ffi::oa_validation_room(raw, role).map_err(|_| invalid(role + 1))?;
            if size == 0
                || !ffi::oa_validate_url(
                    raw,
                    role,
                    &mut buffer(size)?,
                    &mut buffer(size)?,
                    &mut buffer(size)?,
                )
                .unwrap_or(false)
            {
                return Err(invalid(role + 1));
            }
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
        // Validate every scope in position before committing the main bank.
        self.validate()?;
        if !ffi::oa_config_room(
            urls,
            0,
            self.client_id.len() as u64,
            self.access_secret.len() as u64,
            &mut sizes,
        )
        .map_err(|_| AuthError::Storage)?
        {
            return Err(AuthError::Storage);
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
            &[],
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
    let size = ffi::oa_validation_room(raw.as_bytes(), 3).map_err(|_| invalid(4))?;
    if size == 0 {
        return Err(invalid(4));
    }
    let mut tmp = buffer(size)?;
    let n = ffi::oa_checked_scheme(raw.as_bytes(), 3, &mut tmp).map_err(|_| AuthError::Storage)?
        as usize;
    if n == 0 {
        return Err(invalid(4));
    }
    tmp.truncate(n);
    String::from_utf8(tmp).map_err(|_| invalid(4))
}
