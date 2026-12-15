# Paragraph line boundary

| Exact3 text/typeset | K | Owner |
|---|---|---|
| Refusal(pub &'static str) | TypesetRefusal | K property identifier, including forwarded solver names, owned by the result. |
| ParagraphLines | TypesetParagraph | Reader owns prepared flow, styles, settings, current job and sticky error until release. |
| ParagraphLines::next_line | typeset_next_line | K drives the job with renewed credit and publishes at most one line using the current exclusions. |
| ParagraphLines::rewind | typeset_rewind | K retains preparation, resolves indent against the new offer and replaces the job or stores refusal. |
| Typesetter, Typesetter::paragraph | typeset_paragraph | K prepares the input, translates refusal and constructs the reader. |
| lines | typeset_lines | K starts a paragraph and collects it. |
| rest | typeset_rest | K drains the reader, publishing the result prefix only on success. |
| EngineTypesetter<S>(pub Rc<RefCell<S>>), EngineTypesetter::new | TypesetEngine, typeset_new | Session owns the shaper. Readers take exclusive synchronous turns. |
| law | typeset_law | K validates UTF-8 and checks flow, line, interval, glyph, cluster and coverage invariants in order, owning scratch and the first diagnostic. |

The caller supplies backing buffers and reclaims them on cancellation or
completion. No persistent pointer lives inside the cursor. Discard unpublished
work on a trap. The Rust harness under oracle is only a reference and supplies
no production behavior.
