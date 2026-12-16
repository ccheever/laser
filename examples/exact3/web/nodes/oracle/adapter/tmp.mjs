// The P2 surface-host test hardcodes /tmp. Keep its real files inside scratch.
import fs from 'node:fs'
import path from 'node:path'
const create = fs.mkdtempSync
fs.mkdtempSync = function (prefix, ...options) {
    if (prefix === '/tmp/exact-p2-sh-')
        prefix = path.join(process.env.TMPDIR, 'exact-p2-sh-')
    return create.call(this, prefix, ...options)
}
