## For the lead

No shared declaration changes requested. The range descriptor stays private.

The Contract syntax port uses two spaces and the base modules use tabs.
All vendored files are byte-identical. In web/oracle/join.py assemble,
replace the line appending to body with this indentation normalization
for the scratch source, matching contract/syntax/oracle/join.py.

    body.append(re.sub(r'^\t+', lambda m: '  '*len(m.group()), line))

Without this, joining embed and edits stops with “K line 1751: mixed
indentation. Use one tab or two spaces per level throughout the file”
at CsRange in vendor/syntax/shared.lsrk. The edits group has an order
file. No shared web record needs to change.
