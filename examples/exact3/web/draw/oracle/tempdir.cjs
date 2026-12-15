// The Node fixture passes an absolute /tmp prefix, ignoring the supplied TMPDIR.
// Keep the original creation, permissions and cleanup calls in the lane.
const fs = require("node:fs")
const path = require("node:path")
const create = fs.mkdtempSync
fs.mkdtempSync = function (prefix, ...options) {
    if (prefix === "/tmp/exact-p2-sh-") {
        prefix = path.join(process.env.TMPDIR, "exact-p2-sh-")
    }
    return create.call(this, prefix, ...options)
}
