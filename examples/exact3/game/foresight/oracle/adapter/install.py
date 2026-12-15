dependent='chronobounce'
p=src/'hitstop.rs'
text=p.read_text()
p.write_text(text[:text.index('/// Active')]+Path('oracle/adapter/hitstop.rs').read_text()+text[text.index('#[cfg(test)]'):])
p=src/'moment.rs'
text=p.read_text()
# Inline tests construct malformed PNG fixtures with these private helpers.
helpers=text[text.index('fn crc32'):text.index('fn adler32')]+text[text.index('fn append_chunk'):text.index('fn encode_envelope')]
p.write_text(text[:text.index('fn crc32')]+Path('oracle/adapter/moment.rs').read_text()+'\n#[cfg(test)]\n'+helpers.replace('fn append_chunk','#[cfg(test)]\nfn append_chunk')+text[text.index('#[cfg(test)]'):])
