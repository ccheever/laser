p=dest/'src/lib.rs'
text=p.read_text()
decls=text[text.index('#[derive'):text.index('impl Default')]
p.write_text(header+decls+(adapter/'catalogue.rs').read_text()+text[text.index('#[cfg(test)]'):])
