// The same witnesses run on the untouched bodies and the adapter.
// A bypass trial runs only its own witness, in a fresh test process.
#[test]
fn lo_entry_witness() {
    use std::os::unix::process::CommandExt;
    let root=tempfile::tempdir().unwrap();
    let dir=root.path();
    let only=std::env::var("LO_SKIP_ENTRY").unwrap_or_default();
    let enabled=|name:&str|only.is_empty()||only==name;
    // ABI probes
    if enabled("scrubbed") {assert!(scrubbed("RUSTFLAGS"));}
    if enabled("reason") {assert!(stopped("interrupted"));}
    if enabled("tail") {assert_eq!(tail("é中",1),"中");}
    if enabled("identity") {
        assert_eq!(leader_matches(std::process::id() as i32,"",""),Some(true));
    }
    if enabled("shell") {
        let cmd=shell_command(dir,"echo ok");
        assert_eq!(cmd.get_program(),"sh");
        assert_eq!(cmd.get_args().count(),2);
        let mut rejected=shell_command(dir,"true\0");
        assert_eq!(rejected.get_args().last().unwrap(),"<string-with-nul>");
        assert_eq!(rejected.spawn().unwrap_err().kind(),std::io::ErrorKind::InvalidInput);
    }
    if enabled("io_error") {
        assert_eq!(process_error(std::io::Error::other("denied"),||"open".into()),"open: denied");
    }
    if enabled("fixture") {
        assert!(crate::test_environment::prepare(&mut Command::new("true"))>=11);
    }
    if enabled("fixture_text") {
        assert_eq!(crate::test_environment::cargo_home(dir),dir.join("target/fixture-cargo-home"));
    }
    if enabled("failure_text") {
        let expired=crate::lease::Lease::acquire(&dir.join("short"),Duration::ZERO).unwrap();
        assert_eq!(expired.check().unwrap_err(),"lease expired; retry the operation with a fresh lease");
        assert_eq!(crate::lease::Lease::acquire(Path::new(""),Duration::ZERO).err().unwrap(),
                   "lock needs a parent directory");
    }
    if enabled("step_lease") || enabled("holder_error") {
        // Rust derives the directory entry ".." for "..b". Publication
        // must fail in this private subdirectory and leave no live holder.
        let parent=dir.join("double-dot");
        let invalid=crate::lease::Lease::acquire(&parent.join("..b"),Duration::ZERO);
        assert!(invalid.is_err());
        assert!(!parent.join("..holder.json").exists());
        let dot=dir.join(".lock");
        let max=crate::lease::Lease::acquire(&dot,Duration::from_secs(u64::MAX)).unwrap();
        let holder=dir.join(".lock.holder.json");
        let stored=std::fs::read_to_string(&holder).unwrap();
        assert!(stored.ends_with(&format!(":{}}}",u64::MAX)));
        max.check().unwrap();
        drop(max);
        assert!(!holder.exists());
        let path=dir.join("a.lock");
        let _lease=crate::lease::Lease::acquire(&path,Duration::from_secs(30)).unwrap();
        assert!(path.with_extension("holder.json").is_file());
        std::fs::write(path.with_extension("holder.json"),"{}").unwrap();
        let e=crate::lease::Lease::acquire(&path,Duration::ZERO).err().unwrap();
        assert!(e.contains("missing field `pid` at line 1 column 2"),"{e}");
    }
    if enabled("step_watch") {
        let watch=Watch::start_with(Some(dir),true).unwrap();
        assert!(watch.is_some());
        drop(watch);
    }
    if enabled("step_run") || enabled("lossy") || enabled("capture_text") {
        assert_eq!(capture_lossy(dir,&["sh","-c","printf '\\377'"],&[],None).unwrap(),"�");
    }
    if enabled("step_reap") {
        let groups=tempfile::tempdir().unwrap();
        let mut child=Command::new("sleep").arg("300").process_group(0).spawn().unwrap();
        let record=groups.path().join(child.id().to_string());
        std::fs::write(&record,format!("stale-token\tstale-time\n{}","x".repeat(70000))).unwrap();
        let result=reap_child_groups_for(groups.path(),Duration::ZERO);
        let _=child.kill();
        let _=child.wait();
        result.unwrap();
        assert!(!record.exists());
    }
    if enabled("step_config") || enabled("includes") || enabled("base_sha256") {
        let cargo=dir.join(".cargo");
        std::fs::create_dir_all(&cargo).unwrap();
        std::fs::write(cargo.join("config.toml"),"include='child'").unwrap();
        std::fs::write(cargo.join("child"),"a=1").unwrap();
        let a=configuration_digest(dir,None).unwrap();
        assert_eq!(a.len(),64);
        std::fs::write(cargo.join("child"),"a=2").unwrap();
        assert_ne!(a,configuration_digest(dir,None).unwrap());
    }
    if enabled("channel") || enabled("resolve") {
        let tool=dir.join("rust-toolchain.toml");
        std::fs::write(&tool,"toolchain.channel=7").unwrap();
        let e=BlockingEnvironment::resolve(dir,None).err().unwrap();
        assert_eq!(e,"rust-toolchain.toml: declare toolchain.channel");
        std::fs::write(&tool,format!("toolchain.channel='{}'",env!("RUSTUP_TOOLCHAIN"))).unwrap();
        let env=BlockingEnvironment::resolve(dir,None).unwrap();
        assert!(!env.toolchain.is_empty());
    }
}
