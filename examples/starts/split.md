# Additional test after the first freeze

In a separate standalone split.src, use your language's existing public
definition of unfold unchanged (include it or the original public.src
verbatim as needed). Export 'split(data, k)' where data is edit u64,
followed by its u32 count, then k is a u32. Return 2 with no edits for
k >= count. Otherwise call unfold on data[0..k+1), stop with 0 if it
fails, then call unfold on data[k..count) and return that result.
The two temporary edits share the decoded seed at k sequentially. Even
a decoded zero is a valid second seed. The task requires real calls or
language-level inlining of the unchanged definition, no copying the
algorithm. Report an unsupported demand and retain the refused source
as refused-split.src if applicable. Build independently of extra.src.
