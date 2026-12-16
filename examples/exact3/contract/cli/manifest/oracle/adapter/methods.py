"""Single entry list for the normal build and response dependency checks."""

def methods(replace):
    for module,name,adapter in [
        ('activities','live_activities','activities'),
        ('widgets','widgets','widgets'),
        ('watch','watch','watch'),
        ('auth','secret_grant','grant_text'),
        ('auth','auth_required_construct','construct')
    ]:
        replace('manifest/'+module,name,'super::bridge::'+adapter+'(self)')

    replace('manifest/auth','auth','super::bridge::auth(self)')
    replace('manifest/auth','web_auth','super::bridge::web(json)')
    replace('manifest/auth','web_account_refusal','super::bridge::web_refusal(json)')
    for name,body in {
        'rust_mode':'Ok(bridge::static_word(&bridge::request(if development {8} else {7}, &self.json,platform,"",None)?))',
        'placement':'bridge::placement(self,language,platform)',
        'host':'bridge::request(10,&self.json,platform,"",None).unwrap().as_object().unwrap().clone()',
        'painter':'let v=bridge::request(13,&self.json,platform,"",None)?; Ok((!v.is_null()).then(||bridge::static_word(&v)))',
        'windows_window':'Ok(bridge::text(&bridge::request(14,&self.json,"","",None)?))',
        'keys':'bridge::request(15,&self.json,"","",None)',
        'channel':'bridge::channel(self)',
        'appdrop_origin':'Ok(bridge::text(&bridge::request(17,&self.json,"","",Some("EXACT_APPDROP_ORIGIN"))?))',
        'activate':'bridge::text(&bridge::request(18,&self.json,"","",None).unwrap())',
        'store':'bridge::text(&bridge::request(19,&self.json,platform,"",None).unwrap())',
    }.items():
        replace('manifest',name,body)
    replace('manifest/widgets','json','super::bridge::configuration_json(self)')
    replace('manifest','version','bridge::borrowed(self,11,"")')
    replace('manifest','build_number','bridge::borrowed(self,12,platform)')
    replace('manifest','inspect_bytes','bridge::inspect_bytes(app_dir,path,input)')
    replace('manifest','inspect_in','bridge::document(0,app_dir,policy,None)')
    replace('manifest','generated_matches','!manifest_k::bindings::cli_manifest_generated_stale(authored.unwrap_or_default(),record.unwrap_or_default(),authored.is_some(),true).unwrap()')

    replace('strings','load_tables','cli_mf_load(app_root,manifest,policy)')
    replace('manifest','event_streams','bridge::streams(self,root)')
    replace('manifest','linked_locals','bridge::locals(self).into_iter()')
    replace('manifest/schema','check','issues.diagnostics.extend(super::bridge::diagnostics(&super::bridge::call(32,value).unwrap(),issues.path))')

    replace('manifest','read_manifest','bridge::read(policy,root,path)')
    replace('manifest','read_with_source_in','bridge::finish(Self::inspect_in(app_dir,policy))')
    replace('manifest','generated_stale','bridge::stale(app_dir)')
    replace('manifest','inspect_captured','match captured {Some(c)=>bridge::document(if c.generated{4}else{3},app_dir,None,c.bytes),None=>Self::inspect(app_dir)}')
    replace('manifest','authored_diagnostics','bridge::document(2,policy.root(),Some(&mut crate::workspace_policy::ActivePolicy::from_policy(policy)),None).2')
    replace('manifest/schema','pattern_regex','cli_mf_compile(pattern)')
    replace('manifest/auth','web_account_of','super::bridge::web_account_of(plan,json,input)')
    replace('manifest/auth','missing_imported_account','super::bridge::imported(root,file)')
    replace('manifest/auth','check_build','super::bridge::check_build(input,root,file,plan,manifest,sources)')
