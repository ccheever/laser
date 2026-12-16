// Measurement-only owner of the input and scratch windows. K remains
// responsible for validation, grant selection and the complete encoding.
fn reserved(auth:&contract::AuthManifest,kept:&[String])->Result<String,String>{
    let fields=[&auth.issuer,&auth.authorization_endpoint,&auth.token_endpoint,
                &auth.client_id,&auth.callback,&auth.secret].into_iter().chain(&auth.scopes).chain(kept);
    let mut cuts=Vec::with_capacity(7+auth.scopes.len()+kept.len());
    let mut data=Vec::with_capacity(fields.clone().map(String::len).sum());
    cuts.push(0);
    for value in fields {
        data.extend_from_slice(value.as_bytes());
        cuts.push(u32::try_from(data.len()).unwrap());
    }
    // At most one separator per cut and one repetition of the auth name.
    let bound=data.len().checked_add(auth.secret.len()).unwrap().checked_add(cuts.len()).unwrap();
    let mut result=vec![0;u32::try_from(bound).unwrap() as usize];
    let n=k::at_origin_record(&data,&cuts,auth.scopes.len().try_into().unwrap(),&mut result).unwrap();
    if n == -9223372036854775806 {
        return Err(k::text(|b|k::at_origin_account_message(6,0,b"",b"",b)));
    }
    assert!(n>=0 && n as usize<=result.len());
    result.truncate(n as usize);
    Ok(String::from_utf8(result).unwrap())
}
