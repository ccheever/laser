// llp1184_web_p2 asks Node for a literal /tmp directory. Relocate only
// that scratch prefix. The original test still reads and writes real files.
const fs = require('node:fs')
const path = require('node:path')
const original = fs.mkdtempSync
fs.mkdtempSync = (prefix, ...args) => original(
    prefix === '/tmp/exact-p2-sh-' ? path.join(process.env.TMPDIR, 'exact-p2-sh-') : prefix, ...args)
require('node:module').syncBuiltinESMExports()
