# Native views

See the [public interface](../README.md) for all names. K accepts the
host capability query and splits a borrowed payload at the first NUL.
The properties are opaque bytes. Missing or empty properties select
the literal empty object.

The snapshot lends native payloads, parent and child links, covered
roots and authored flags. The flag walker returns an ordered dirty
list or a new set of remembered ancestor flags. The tail writer
accepts the previous membership and revision streams and publishes
its draft together with the membership change bit. The reader
returns node IDs and borrowed UTF-8 ranges in wire order.
