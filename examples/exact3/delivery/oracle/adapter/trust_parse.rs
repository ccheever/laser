struct Decoded<'a> {
    bytes:&'a [u8],
    m:[u64;32],
    b:[u8;3168],
}
impl<'a> Decoded<'a> {
    fn parse(bytes:&'a [u8],kind:u32,role:&'static str,limit:usize)->Result<Self,TrustError>{
        let mut d=Self{bytes,m:[0;32],b:[0;3168]};
        let code=delivery_k::trust::trust_parse(bytes,kind,limit as u32,&mut d.m,&mut d.b).unwrap();
        let details=[
        "", "",
        "invalid UTF-8",
        "CR is forbidden; use LF",
        "missing signature separator",
        "malformed signature line",
        "signature missing fields",
        "invalid key_id hex",
        "invalid sig hex",
        "too many signature entries",
        "no signatures present",
        "header mismatch",
        "truncated payload",
        "missing field separator",
        "unexpected or empty field",
        "invalid u64",
        "invalid u8",
        "invalid sha256 hex",
        "unexpected trailing field",
        "key count exceeds MAX_ROLE_KEYS",
        "inconsistent optional role threshold",
        "invalid role threshold or empty key set",
        "truncated key list",
        "malformed key entry",
        "invalid pubkey hex",
        "key_id does not match sha256(pubkey)",
        "keys must be strictly sorted and unique",
        "invalid domain or channel",
        "root version must be >= 1",
        "expires_at must exceed issued_at",
        "invalid automated max_age",
        "automated freshness max_age must be 1..=86400 seconds",
        "invalid signed-head max_age",
        "signed-head max_age must be 1..=90 days",
        "unknown freshness policy",
        "max_targets_validity must be 1..=90 days",
        "invalid target or commit",
        "duplicate or misordered core_sha256",
        "bad core_sha256",
        "duplicate qualification_sha256",
        "bad qualification_sha256",
        "unknown critical field in targets",
        "root version overflow",
        "timestamp targets_sequence disagrees with targets.sequence",
        "timestamp targets_sha256 disagrees with targets envelope digest",
    ];
        match code {
            0=>Ok(d),
            1=>Err(TrustError::Oversized{role,limit}),
            20|21|31|33|35=>Err(TrustError::InvalidPolicy{detail:details[code as usize]}),
            _=>Err(malformed(role,details[code as usize])),
        }
    }
    fn text(&self,slot:usize)->String {
        let start=self.m[slot] as usize;
        String::from_utf8(self.bytes[start..start+self.m[slot+1] as usize].to_vec()).unwrap()
    }
    fn env(&self)->Envelope<'a>{
        Envelope{
            payload:std::str::from_utf8(&self.bytes[..self.m[1] as usize]).unwrap(),
            signatures:(0..self.m[2] as usize).map(|i|{
                let p=1632+96*i;
                SignatureEntry{key_id:hex_encode(&self.b[p..p+32]),signature:self.b[p+32..p+96].try_into().unwrap()}
            }).collect()
        }
    }
    fn role(&self,i:usize)->RoleKeys {
        RoleKeys{threshold:self.m[13+2*i] as u8,keys:(0..self.m[14+2*i] as usize).map(|k|{
            let p=96+i*512+k*64;
            PublicKeyEntry{key_id:hex_encode(&self.b[p..p+32]),public_key:self.b[p+32..p+64].try_into().unwrap()}
        }).collect()}
    }
}
pub fn parse_root(bytes:&[u8])->Result<(Envelope<'_>,RootMetadata),TrustError>{
    let d=Decoded::parse(bytes,1,"root",ROOT_LIMIT)?;
    let m=d.m;
    let max_age_secs=m[11];
    Ok((d.env(),RootMetadata{domain:d.text(3),channel:d.text(5),version:m[7],issued_at:m[8],expires_at:m[9],
        freshness:match m[10] {
            1=>FreshnessPolicy::Automated{max_age_secs},
            _=>FreshnessPolicy::SignedHead{max_age_secs},
        },
        max_targets_validity:m[12],root:d.role(0),targets:d.role(1),timestamp:d.role(2)}))
}
pub fn parse_targets(bytes:&[u8])->Result<(Envelope<'_>,TargetsMetadata),TrustError>{
    let d=Decoded::parse(bytes,2,"targets",TARGETS_LIMIT)?;
    let m=d.m;
    Ok((d.env(),TargetsMetadata{domain:d.text(3),channel:d.text(5),sequence:m[7],issued_at:m[8],expires_at:m[9],
        target:d.text(19),commit:d.text(21),manifest_sha256:d.b[..32].try_into().unwrap(),manifest_bytes:m[23],
        core_sha256:(m[24]!=0).then(||d.b[32..64].try_into().unwrap()),
        qualification_sha256:(m[25]!=0).then(||d.b[64..96].try_into().unwrap())}))
}
pub fn parse_timestamp(bytes:&[u8])->Result<(Envelope<'_>,TimestampMetadata),TrustError>{
    let d=Decoded::parse(bytes,3,"timestamp",TIMESTAMP_LIMIT)?;
    let m=d.m;
    Ok((d.env(),TimestampMetadata{domain:d.text(3),channel:d.text(5),timestamp_seq:m[7],issued_at:m[8],expires_at:m[9],
        targets_sequence:m[23],targets_sha256:d.b[..32].try_into().unwrap()}))
}
