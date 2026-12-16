"""Route the pinned publisher's path operations through the joined K archive."""
case="changed_input_refuses_only_the_unverified_archive_and_catalogue"
entries={"destinations":("publication_paths","catalogue_publication_tests.rs",case)}


def install(source,adapters,probes):
    a=source.index("fn publish_with_compiler(")
    b=source.index("\n}",a)+2
    body=source[a:b]
    stock=body.replace("fn publish_with_compiler(","fn at_original_paths(",1)
    for before,after in [
        ("let parent = catalogue.directory.parent().unwrap();",
         "let parent = &at_public_part(1, &catalogue.directory);"),
        ('parent.join("publish.lock")','at_public_part(2, parent)'),
        ('catalogue.directory.with_extension("building")','at_public_part(3, &catalogue.directory)'),
        ('scratch.join(&catalogue.key)','at_public_join(scratch, Path::new(&catalogue.key))'),
        ('workspace.join(&generation)','at_public_join(&workspace, &generation)'),
        ('''entry
            .archive
            .strip_prefix(root().join(SKELIOS))
            .map_err(|e| e.to_string())?''','''at_public_path(6, &at_public_part(5, &root()), &entry.archive, &[])?'''),
        ('pending.join(relative)','at_public_join(&pending, &relative)'),
        ('copy.parent().unwrap()','at_public_part(1, &copy)'),
        ('''generation
                .join(entry.recipe_directory()?)''','''at_public_join(&generation, Path::new(entry.recipe_directory()?))'''),
        ('workspace.join(&args[directory])','at_public_join(&workspace, Path::new(&args[directory]))'),
        ('''catalogue
                    .directory
                    .with_extension(format!("private-{time}-{}", std::process::id()))''',
         '''at_public_path(7, &catalogue.directory, Path::new(&time.to_string()), std::process::id().to_string().as_bytes())?'''),
        ('''let stamp = if private {
        PRIVATE_STAMP
    } else {
        &catalogue.key
    };''','''let stamp = at_public_stamp(private, &catalogue.key);'''),
        ('pending.join("stamp")','at_public_part(8, &pending)'),
        ('root().join(scratch)','at_public_join(&root(), scratch)'),
        ('directory.file_name() != catalogue.key.as_str()',
         'crate::at_bridge::at_publish_remove(directory.file_name().as_encoded_bytes(), catalogue.key.as_bytes()).unwrap()'),
    ]:
        assert body.count(before)==1,before
        body=body.replace(before,after)
    if probes:
        body=body.replace("    let parent = &at_public_part(1, &catalogue.directory);",'''    if std::env::var_os("AT_RETURN_RUST_publication_paths").is_some() {
        return at_original_paths(simulator, catalogue, handed_to, open_store, jobs, compile);
    }
    if std::env::var_os("AT_SKIP_destinations").is_some() { return Err("missing publication path".into()); }
    let parent = &at_public_part(1, &catalogue.directory);
    if std::env::var_os("AT_REPLACE_destinations").is_some() { return Err("missing publication path".into()); }''')
        body+="\n"+stock
    return source[:a]+body+source[b:]+"\n"+(adapters/"destinations.rs").read_text()
