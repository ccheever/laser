shutil.copy(root/'oracle/main.rs',work)
shutil.copy(rust/'apple/image-reports/src/lib.rs',work/'reference.rs')
if not (work/'adapter').exists(): (work/'adapter').symlink_to(root/'oracle/adapter')
compare({},[],path=work/'main.rs')
