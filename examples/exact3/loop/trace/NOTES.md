## For the lead

Keep types.lsrk unchanged. Please stage trace/vendor/base/digest.lsrk as
digest.lsrk next to trace.lsrk in the main graph. It uses spaces so
concatenating it with tab-indented K fails. Stage radix, pull, json and
ignore there too, rewriting their imports of fields, number and text to
base.lsrk (including BaseJsonStep). Alternately include those four in the
joined base module. Our order lists trace fragments only. The standalone
driver stages units/catalog.lsrk as units.lsrk for the three pure exports.
