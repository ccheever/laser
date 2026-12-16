## For the lead

The six adopted check_admit entries in SEAMS.tsv are present and used.
No new fields are needed on XcliAdmissionContext, XcliAdmissionSites
or XcliAdmissionGuidance. Remove the seven duplicate placeholders from
the root sheet when integrating this group.

For check.rs the remaining shared interface needs the following data.

* CompileSession must accept overlay pairs and a source or target request
  and return the compiled files, diagnostics and a plan/map handle or
  typed compilation errors. The current CliCompletion returns a handle.
* The admission plan needs host, origin, engine acceptance, style column,
  link mode, Plan and SourceMap loans, and ordered missing counts or
  a link error. Refusal events need message, optional key and hint,
  site IDs and the count of previous findings to compare.
* Diagnostic edits need title, applicability, ordered file/revision
  rows and replacement byte intervals with text. The report accumulator
  needs ordered findings, holes, lines and an error count through publish.

The other open rows need BufferSet and Buffer alternate sequence/object
forms with serde error offsets, formatter results with the original
path and span or failure, and module inspection and receipt projections
with exact JSON errors. Please keep these SEAMS.tsv entries open.
