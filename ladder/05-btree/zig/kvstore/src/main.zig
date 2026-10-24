//! An ordered record store on a B-tree (CLRS chapter 18, t = 4) with cursors,
//! driven by a script of operations. See ../SPEC.md.

const std = @import("std");
const Io = std.Io;
const Allocator = std.mem.Allocator;
const Writer = Io.Writer;

const T = 4;
const MAX_KEYS = 2 * T - 1; // 7
const MIN_KEYS = T - 1; // 3

// ---------------------------------------------------------------------------
// Value storage: each record's value is kept as its canonical text
// "NAME QTY TAGS", which is exactly what a record line prints after the key.
// Texts live in a size-classed slab so updates and deletes recycle memory.

const SLAB_GRAIN = 16;
const MAX_VALUE_LEN = 64 + 1 + 20 + 1 + (16 * 64 + 15);
const SLAB_CLASSES = (MAX_VALUE_LEN + SLAB_GRAIN - 1) / SLAB_GRAIN + 1;
const SLAB_CHUNK = 1 << 20;

const FreeCell = struct { next: ?*FreeCell };

const Slab = struct {
    backing: Allocator,
    free: [SLAB_CLASSES]?*FreeCell = @splat(null),
    chunk: []align(SLAB_GRAIN) u8 = &.{},
    chunks: std.ArrayList([]align(SLAB_GRAIN) u8) = .empty,

    fn deinit(s: *Slab) void {
        for (s.chunks.items) |c| s.backing.free(c);
        s.chunks.deinit(s.backing);
    }

    fn alloc(s: *Slab, len: usize) ![]u8 {
        const cls = (len + SLAB_GRAIN - 1) / SLAB_GRAIN;
        if (s.free[cls]) |cell| {
            s.free[cls] = cell.next;
            const p: [*]u8 = @ptrCast(cell);
            return p[0..len];
        }
        const size = cls * SLAB_GRAIN;
        if (s.chunk.len < size) {
            const c = try s.backing.alignedAlloc(u8, .fromByteUnits(SLAB_GRAIN), SLAB_CHUNK);
            try s.chunks.append(s.backing, c);
            s.chunk = c;
        }
        const out = s.chunk[0..len];
        s.chunk = @alignCast(s.chunk[size..]);
        return out;
    }

    fn release(s: *Slab, mem: []u8) void {
        const cls = (mem.len + SLAB_GRAIN - 1) / SLAB_GRAIN;
        const cell: *FreeCell = @ptrCast(@alignCast(mem.ptr));
        cell.next = s.free[cls];
        s.free[cls] = cell;
    }

    fn dupe(s: *Slab, text: []const u8) ![]u8 {
        const m = try s.alloc(text.len);
        @memcpy(m, text);
        return m;
    }
};

// ---------------------------------------------------------------------------
// B-tree nodes, recycled through a free list.

const Node = struct {
    n: u8,
    leaf: bool,
    keys: [MAX_KEYS]u64,
    vals: [MAX_KEYS][]u8,
    kids: [MAX_KEYS + 1]*Node,
};

const NODE_CHUNK = 4096;

const NodePool = struct {
    backing: Allocator,
    /// Free nodes are chained through kids[0]; free_len says how many.
    free: *Node = undefined,
    free_len: usize = 0,
    chunk: []Node = &.{},
    chunks: std.ArrayList([]Node) = .empty,

    fn deinit(p: *NodePool) void {
        for (p.chunks.items) |c| p.backing.free(c);
        p.chunks.deinit(p.backing);
    }

    fn get(p: *NodePool, leaf: bool) !*Node {
        const node: *Node = if (p.free_len > 0) blk: {
            const f = p.free;
            p.free = f.kids[0];
            p.free_len -= 1;
            break :blk f;
        } else blk: {
            if (p.chunk.len == 0) {
                const c = try p.backing.alloc(Node, NODE_CHUNK);
                try p.chunks.append(p.backing, c);
                p.chunk = c;
            }
            const f = &p.chunk[0];
            p.chunk = p.chunk[1..];
            break :blk f;
        };
        node.n = 0;
        node.leaf = leaf;
        return node;
    }

    fn put(p: *NodePool, node: *Node) void {
        node.kids[0] = p.free;
        p.free = node;
        p.free_len += 1;
    }
};

const Tree = struct {
    pool: NodePool,
    slab: Slab,
    root: *Node,
    height: u64 = 1,
    nodes: u64 = 1,
    count: u64 = 0,

    fn init(backing: Allocator) !Tree {
        var pool: NodePool = .{ .backing = backing };
        const root = try pool.get(true);
        return .{ .pool = pool, .slab = .{ .backing = backing }, .root = root };
    }

    fn deinit(t: *Tree) void {
        t.pool.deinit();
        t.slab.deinit();
    }

    fn newNode(t: *Tree, leaf: bool) !*Node {
        t.nodes += 1;
        return t.pool.get(leaf);
    }

    fn dropNode(t: *Tree, node: *Node) void {
        t.nodes -= 1;
        t.pool.put(node);
    }

    /// Returns the slot holding K's value, or null.
    fn find(t: *Tree, k: u64) ?*[]u8 {
        var x = t.root;
        while (true) {
            var i: usize = 0;
            while (i < x.n and x.keys[i] < k) i += 1;
            if (i < x.n and x.keys[i] == k) return &x.vals[i];
            if (x.leaf) return null;
            x = x.kids[i];
        }
    }

    const Entry = struct { key: u64, val: []const u8 };

    /// The smallest record with key >= k (or > k when strict).
    fn lowerBound(t: *Tree, k: u64, strict: bool) ?Entry {
        var best: ?Entry = null;
        var x = t.root;
        while (true) {
            var i: usize = 0;
            if (strict) {
                while (i < x.n and x.keys[i] <= k) i += 1;
            } else {
                while (i < x.n and x.keys[i] < k) i += 1;
            }
            if (i < x.n) best = .{ .key = x.keys[i], .val = x.vals[i] };
            if (x.leaf) return best;
            x = x.kids[i];
        }
    }

    /// Insert or replace. Returns true when the key was newly inserted.
    fn put(t: *Tree, k: u64, text: []const u8) !bool {
        if (t.find(k)) |slot| {
            const v = try t.slab.dupe(text);
            t.slab.release(slot.*);
            slot.* = v;
            return false;
        }
        try t.insert(k, try t.slab.dupe(text));
        return true;
    }

    /// B-TREE-INSERT of a key known to be absent; takes ownership of v.
    fn insert(t: *Tree, k: u64, v: []u8) !void {
        if (t.root.n == MAX_KEYS) {
            const s = try t.newNode(false);
            s.kids[0] = t.root;
            t.root = s;
            t.height += 1;
            try t.splitChild(s, 0);
        }
        var x = t.root;
        while (!x.leaf) {
            var i: usize = 0;
            while (i < x.n and x.keys[i] < k) i += 1;
            if (x.kids[i].n == MAX_KEYS) {
                try t.splitChild(x, i);
                if (k > x.keys[i]) i += 1;
            }
            x = x.kids[i];
        }
        var i: usize = x.n;
        while (i > 0 and x.keys[i - 1] > k) : (i -= 1) {
            x.keys[i] = x.keys[i - 1];
            x.vals[i] = x.vals[i - 1];
        }
        x.keys[i] = k;
        x.vals[i] = v;
        x.n += 1;
        t.count += 1;
    }

    /// B-TREE-SPLIT-CHILD: x.kids[i] is full; its median moves up into x.
    fn splitChild(t: *Tree, x: *Node, i: usize) !void {
        const y = x.kids[i];
        const z = try t.newNode(y.leaf);
        z.n = MIN_KEYS;
        for (0..MIN_KEYS) |j| {
            z.keys[j] = y.keys[j + T];
            z.vals[j] = y.vals[j + T];
        }
        if (!y.leaf) {
            for (0..T) |j| z.kids[j] = y.kids[j + T];
        }
        y.n = MIN_KEYS;
        var j: usize = x.n;
        while (j > i) : (j -= 1) {
            x.kids[j + 1] = x.kids[j];
            x.keys[j] = x.keys[j - 1];
            x.vals[j] = x.vals[j - 1];
        }
        x.kids[i + 1] = z;
        x.keys[i] = y.keys[T - 1];
        x.vals[i] = y.vals[T - 1];
        x.n += 1;
    }

    /// Remove K if present. Returns true when a key was removed.
    fn delete(t: *Tree, key: u64) bool {
        const slot = t.find(key) orelse return false;
        t.slab.release(slot.*);
        var k = key;
        var x = t.root;
        while (true) {
            var i: usize = 0;
            while (i < x.n and x.keys[i] < k) i += 1;
            if (i < x.n and x.keys[i] == k) {
                if (x.leaf) {
                    // Case 1.
                    removeAt(x, i);
                    break;
                }
                const y = x.kids[i];
                const z = x.kids[i + 1];
                if (y.n >= T) {
                    // Case 2a: replace by the predecessor, then delete it from y.
                    var p = y;
                    while (!p.leaf) p = p.kids[p.n];
                    x.keys[i] = p.keys[p.n - 1];
                    x.vals[i] = p.vals[p.n - 1];
                    k = x.keys[i];
                    x = y;
                } else if (z.n >= T) {
                    // Case 2b: replace by the successor, then delete it from z.
                    var s = z;
                    while (!s.leaf) s = s.kids[0];
                    x.keys[i] = s.keys[0];
                    x.vals[i] = s.vals[0];
                    k = x.keys[i];
                    x = z;
                } else {
                    // Case 2c: merge y, the key and z into y.
                    t.merge(x, i);
                    x = y;
                }
                continue;
            }
            // Case 3: k is not in internal node x; c = x.kids[i] must hold it.
            std.debug.assert(!x.leaf);
            var c = x.kids[i];
            if (c.n == MIN_KEYS) {
                if (i > 0 and x.kids[i - 1].n >= T) {
                    rotateFromLeft(x, i);
                } else if (i < x.n and x.kids[i + 1].n >= T) {
                    rotateFromRight(x, i);
                } else if (i > 0) {
                    t.merge(x, i - 1);
                    c = x.kids[i - 1];
                } else {
                    t.merge(x, i);
                }
            }
            x = c;
        }
        t.count -= 1;
        if (t.root.n == 0 and !t.root.leaf) {
            const old = t.root;
            t.root = old.kids[0];
            t.dropNode(old);
            t.height -= 1;
        }
        return true;
    }

    fn removeAt(x: *Node, i: usize) void {
        var j = i;
        while (j + 1 < x.n) : (j += 1) {
            x.keys[j] = x.keys[j + 1];
            x.vals[j] = x.vals[j + 1];
        }
        x.n -= 1;
    }

    /// Merge x.kids[i], x.keys[i] and x.kids[i+1] into x.kids[i].
    fn merge(t: *Tree, x: *Node, i: usize) void {
        const y = x.kids[i];
        const z = x.kids[i + 1];
        const yn: usize = y.n;
        y.keys[yn] = x.keys[i];
        y.vals[yn] = x.vals[i];
        for (0..z.n) |j| {
            y.keys[yn + 1 + j] = z.keys[j];
            y.vals[yn + 1 + j] = z.vals[j];
        }
        if (!y.leaf) {
            for (0..@as(usize, z.n) + 1) |j| y.kids[yn + 1 + j] = z.kids[j];
        }
        y.n += z.n + 1;
        var j = i;
        while (j + 1 < x.n) : (j += 1) {
            x.keys[j] = x.keys[j + 1];
            x.vals[j] = x.vals[j + 1];
            x.kids[j + 1] = x.kids[j + 2];
        }
        x.n -= 1;
        t.dropNode(z);
    }

    /// Move x.keys[i-1] down to the front of c = x.kids[i] and the left
    /// sibling's last key up into x; the sibling's last child moves to c.
    fn rotateFromLeft(x: *Node, i: usize) void {
        const c = x.kids[i];
        const l = x.kids[i - 1];
        var j: usize = c.n;
        while (j > 0) : (j -= 1) {
            c.keys[j] = c.keys[j - 1];
            c.vals[j] = c.vals[j - 1];
        }
        if (!c.leaf) {
            j = @as(usize, c.n) + 1;
            while (j > 0) : (j -= 1) c.kids[j] = c.kids[j - 1];
            c.kids[0] = l.kids[l.n];
        }
        c.keys[0] = x.keys[i - 1];
        c.vals[0] = x.vals[i - 1];
        c.n += 1;
        x.keys[i - 1] = l.keys[l.n - 1];
        x.vals[i - 1] = l.vals[l.n - 1];
        l.n -= 1;
    }

    /// Move x.keys[i] down to the end of c = x.kids[i] and the right
    /// sibling's first key up into x; the sibling's first child moves to c.
    fn rotateFromRight(x: *Node, i: usize) void {
        const c = x.kids[i];
        const r = x.kids[i + 1];
        c.keys[c.n] = x.keys[i];
        c.vals[c.n] = x.vals[i];
        if (!c.leaf) c.kids[@as(usize, c.n) + 1] = r.kids[0];
        c.n += 1;
        x.keys[i] = r.keys[0];
        x.vals[i] = r.vals[0];
        for (0..@as(usize, r.n) - 1) |j| {
            r.keys[j] = r.keys[j + 1];
            r.vals[j] = r.vals[j + 1];
        }
        if (!r.leaf) {
            for (0..r.n) |j| r.kids[j] = r.kids[j + 1];
        }
        r.n -= 1;
    }

    /// Release every node and value, leaving a single empty leaf root.
    fn clear(t: *Tree) !void {
        t.freeSubtree(t.root);
        t.root = try t.pool.get(true);
        t.height = 1;
        t.nodes = 1;
        t.count = 0;
    }

    fn freeSubtree(t: *Tree, x: *Node) void {
        for (x.vals[0..x.n]) |v| t.slab.release(v);
        if (!x.leaf) {
            for (x.kids[0 .. @as(usize, x.n) + 1]) |c| t.freeSubtree(c);
        }
        t.pool.put(x);
    }

    // --- check -------------------------------------------------------------

    const CheckState = struct { leaf_depth: ?u64 = null, keys: u64 = 0 };

    fn check(t: *Tree) bool {
        var st: CheckState = .{};
        if (t.root.n > MAX_KEYS) return false;
        if (t.root.n == 0 and !(t.root.leaf and t.count == 0)) return false;
        if (!checkNode(t.root, true, null, null, 1, &st)) return false;
        return st.keys == t.count and st.leaf_depth == t.height;
    }

    fn checkNode(x: *Node, is_root: bool, lo: ?u64, hi: ?u64, depth: u64, st: *CheckState) bool {
        if (!is_root and (x.n < MIN_KEYS or x.n > MAX_KEYS)) return false;
        for (0..x.n) |i| {
            const k = x.keys[i];
            if (i > 0 and x.keys[i - 1] >= k) return false;
            if (lo) |b| if (k <= b) return false;
            if (hi) |b| if (k >= b) return false;
        }
        st.keys += x.n;
        if (x.leaf) {
            if (st.leaf_depth) |d| {
                if (d != depth) return false;
            } else st.leaf_depth = depth;
            return true;
        }
        // Internal nodes always have n + 1 children by construction; verify
        // each one is reachable and in range.
        for (0..@as(usize, x.n) + 1) |i| {
            const clo = if (i == 0) lo else x.keys[i - 1];
            const chi = if (i == x.n) hi else x.keys[i];
            if (!checkNode(x.kids[i], false, clo, chi, depth + 1, st)) return false;
        }
        return true;
    }
};

// ---------------------------------------------------------------------------
// Field validation.

fn parseKey(s: []const u8) ?u64 {
    if (s.len == 0) return null;
    if (s[0] == '0') return if (s.len == 1) 0 else null;
    var v: u64 = 0;
    for (s) |ch| {
        if (ch < '0' or ch > '9') return null;
        const m = @mulWithOverflow(v, 10);
        if (m[1] != 0) return null;
        const a = @addWithOverflow(m[0], ch - '0');
        if (a[1] != 0) return null;
        v = a[0];
    }
    return v;
}

fn parseQty(s: []const u8) ?i64 {
    if (s.len > 0 and s[0] == '-') {
        const mag = parseKey(s[1..]) orelse return null;
        if (mag == 0 or mag > (1 << 63)) return null;
        return @bitCast(0 -% mag);
    }
    const mag = parseKey(s) orelse return null;
    if (mag > std.math.maxInt(i64)) return null;
    return @intCast(mag);
}

fn isNameChar(ch: u8) bool {
    return std.ascii.isAlphanumeric(ch) or ch == '_';
}

fn validName(s: []const u8) bool {
    if (s.len == 0 or s.len > 64) return false;
    for (s) |ch| if (!isNameChar(ch)) return false;
    return true;
}

fn validTags(s: []const u8) bool {
    if (std.mem.eql(u8, s, "-")) return true;
    var n: usize = 0;
    var it = std.mem.splitScalar(u8, s, ',');
    while (it.next()) |tag| {
        n += 1;
        if (n > 16 or !validName(tag)) return false;
    }
    return true;
}

/// A cursor name packed into a u64, or null if it is not `[a-z][a-z0-9]{0,7}`.
fn cursorId(s: []const u8) ?u64 {
    if (s.len == 0 or s.len > 8) return null;
    if (s[0] < 'a' or s[0] > 'z') return null;
    var buf: [8]u8 = @splat(0);
    for (s, 0..) |ch, i| {
        if (!((ch >= 'a' and ch <= 'z') or (ch >= '0' and ch <= '9'))) return null;
        buf[i] = ch;
    }
    return std.mem.readInt(u64, &buf, .little);
}

// ---------------------------------------------------------------------------
// The script interpreter.

const Cursor = struct {
    epoch: u64,
    /// Position: before the first key >= `pos` when !started, else after `pos`.
    pos: u64,
    started: bool = false,
    ended: bool = false,
};

const Store = struct {
    gpa: Allocator,
    tree: Tree,
    cursors: std.AutoHashMapUnmanaged(u64, Cursor) = .empty,
    epoch: u64 = 0,
    scratch: std.ArrayList(u8) = .empty,

    fn init(gpa: Allocator, backing: Allocator) !Store {
        return .{ .gpa = gpa, .tree = try Tree.init(backing) };
    }

    fn deinit(s: *Store) void {
        s.tree.deinit();
        s.cursors.deinit(s.gpa);
        s.scratch.deinit(s.gpa);
    }

    /// Execute one script line (without its line feed).
    fn exec(s: *Store, line: []const u8, line_no: u64, w: *Writer) !void {
        if (line.len == 0 or line[0] == '#') return;
        var f: [5][]const u8 = undefined;
        var nf: usize = 0;
        var start: usize = 0;
        while (true) {
            const end = std.mem.indexOfScalarPos(u8, line, start, ' ') orelse line.len;
            if (end == start or nf == f.len) return errorLine(w, line_no);
            f[nf] = line[start..end];
            nf += 1;
            if (end == line.len) break;
            start = end + 1;
        }
        const cmd = f[0];
        if (eql(cmd, "put")) {
            if (nf != 5) return errorLine(w, line_no);
            const k = parseKey(f[1]) orelse return errorLine(w, line_no);
            if (!validName(f[2]) or parseQty(f[3]) == null or !validTags(f[4]))
                return errorLine(w, line_no);
            const text = line[@intFromPtr(f[2].ptr) - @intFromPtr(line.ptr) ..];
            const inserted = try s.tree.put(k, text);
            s.epoch += 1;
            try w.writeAll(if (inserted) "inserted\n" else "updated\n");
        } else if (eql(cmd, "get")) {
            if (nf != 2) return errorLine(w, line_no);
            const k = parseKey(f[1]) orelse return errorLine(w, line_no);
            if (s.tree.find(k)) |slot| {
                try writeRecord(w, k, slot.*);
            } else try w.writeAll("missing\n");
        } else if (eql(cmd, "del")) {
            if (nf != 2) return errorLine(w, line_no);
            const k = parseKey(f[1]) orelse return errorLine(w, line_no);
            if (s.tree.delete(k)) {
                s.epoch += 1;
                try w.writeAll("deleted\n");
            } else try w.writeAll("missing\n");
        } else if (eql(cmd, "scan")) {
            if (nf != 3) return errorLine(w, line_no);
            const lo = parseKey(f[1]) orelse return errorLine(w, line_no);
            const hi = parseKey(f[2]) orelse return errorLine(w, line_no);
            var n: u64 = 0;
            if (lo < hi) _ = try scanNode(s.tree.root, lo, hi, w, &n);
            try w.writeAll("scan ");
            try writeU64(w, n);
            try w.writeByte('\n');
        } else if (eql(cmd, "count")) {
            if (nf != 1) return errorLine(w, line_no);
            try w.writeAll("count ");
            try writeU64(w, s.tree.count);
            try w.writeByte('\n');
        } else if (eql(cmd, "stats")) {
            if (nf != 1) return errorLine(w, line_no);
            try w.writeAll("stats height ");
            try writeU64(w, s.tree.height);
            try w.writeAll(" nodes ");
            try writeU64(w, s.tree.nodes);
            try w.writeAll(" keys ");
            try writeU64(w, s.tree.count);
            try w.writeByte('\n');
        } else if (eql(cmd, "check")) {
            if (nf != 1) return errorLine(w, line_no);
            try w.writeAll(if (s.tree.check()) "check ok\n" else "check failed\n");
        } else if (eql(cmd, "open")) {
            if (nf != 3) return errorLine(w, line_no);
            const id = cursorId(f[1]) orelse return errorLine(w, line_no);
            const lo = parseKey(f[2]) orelse return errorLine(w, line_no);
            try s.cursors.put(s.gpa, id, .{ .epoch = s.epoch, .pos = lo });
            try w.print("opened {s}\n", .{f[1]});
        } else if (eql(cmd, "next")) {
            if (nf != 2) return errorLine(w, line_no);
            const id = cursorId(f[1]) orelse return errorLine(w, line_no);
            const c = s.cursors.getPtr(id) orelse return w.print("no cursor {s}\n", .{f[1]});
            if (c.epoch != s.epoch) return w.writeAll("invalidated\n");
            if (c.ended) return w.writeAll("end\n");
            if (s.tree.lowerBound(c.pos, c.started)) |e| {
                c.started = true;
                c.pos = e.key;
                try writeRecord(w, e.key, e.val);
            } else {
                c.ended = true;
                try w.writeAll("end\n");
            }
        } else if (eql(cmd, "close")) {
            if (nf != 2) return errorLine(w, line_no);
            const id = cursorId(f[1]) orelse return errorLine(w, line_no);
            if (s.cursors.remove(id)) {
                try w.print("closed {s}\n", .{f[1]});
            } else try w.print("no cursor {s}\n", .{f[1]});
        } else if (eql(cmd, "save")) {
            if (nf != 1) return errorLine(w, line_no);
            try w.writeAll("image ");
            try s.save(w);
            try w.writeByte('\n');
        } else if (eql(cmd, "load")) {
            if (nf != 2) return errorLine(w, line_no);
            if (try s.load(f[1])) |n| {
                s.epoch += 1;
                try w.writeAll("loaded ");
                try writeU64(w, n);
                try w.writeByte('\n');
            } else try w.writeAll("bad image\n");
        } else return errorLine(w, line_no);
    }

    fn save(s: *Store, w: *Writer) !void {
        var hw: HexWriter = .{ .w = w };
        try hw.bytes("LKV1\x01");
        try hw.int(u32, @intCast(s.tree.count));
        try saveNode(s.tree.root, &hw);
    }

    fn saveNode(x: *Node, hw: *HexWriter) !void {
        for (0..x.n) |i| {
            if (!x.leaf) try saveNode(x.kids[i], hw);
            try saveRecord(x.keys[i], x.vals[i], hw);
        }
        if (!x.leaf) try saveNode(x.kids[x.n], hw);
    }

    fn saveRecord(key: u64, text: []const u8, hw: *HexWriter) !void {
        var it = std.mem.splitScalar(u8, text, ' ');
        const name = it.next().?;
        const qty = parseQty(it.next().?).?;
        const tags = it.next().?;
        try hw.int(u64, key);
        try hw.int(u16, @intCast(name.len));
        try hw.bytes(name);
        try hw.int(i64, qty);
        if (eql(tags, "-")) {
            try hw.int(u16, 0);
        } else {
            try hw.int(u16, @intCast(std.mem.countScalar(u8, tags, ',') + 1));
            var ti = std.mem.splitScalar(u8, tags, ',');
            while (ti.next()) |tag| {
                try hw.int(u16, @intCast(tag.len));
                try hw.bytes(tag);
            }
        }
    }

    /// Replace the store by a valid image's records; null if the image is bad.
    fn load(s: *Store, hex: []const u8) !?u64 {
        if (hex.len % 2 != 0) return null;
        s.scratch.clearRetainingCapacity();
        const bytes = try s.scratch.addManyAsSlice(s.gpa, hex.len / 2);
        for (bytes, 0..) |*b, i| {
            const hi = hexVal(hex[2 * i]) orelse return null;
            const lo = hexVal(hex[2 * i + 1]) orelse return null;
            b.* = hi << 4 | lo;
        }
        // Validate everything before touching the store.
        var r: ImageReader = .{ .buf = bytes };
        const n = r.header() orelse return null;
        var prev: ?u64 = null;
        for (0..n) |_| {
            const rec = r.record() orelse return null;
            if (prev) |p| if (rec.key <= p) return null;
            prev = rec.key;
        }
        if (r.pos != bytes.len) return null;

        try s.tree.clear();
        r = .{ .buf = bytes };
        _ = r.header();
        var text: std.ArrayList(u8) = .empty;
        defer text.deinit(s.gpa);
        for (0..n) |_| {
            const rec = r.record().?;
            text.clearRetainingCapacity();
            try text.appendSlice(s.gpa, rec.name);
            try text.print(s.gpa, " {d} ", .{rec.qty});
            if (rec.ntags == 0) try text.append(s.gpa, '-');
            var tr: ImageReader = .{ .buf = rec.tags };
            for (0..rec.ntags) |j| {
                if (j > 0) try text.append(s.gpa, ',');
                try text.appendSlice(s.gpa, tr.str().?);
            }
            try s.tree.insert(rec.key, try s.tree.slab.dupe(text.items));
        }
        return n;
    }
};

fn eql(a: []const u8, comptime b: []const u8) bool {
    return std.mem.eql(u8, a, b);
}

fn hexVal(ch: u8) ?u8 {
    return switch (ch) {
        '0'...'9' => ch - '0',
        'a'...'f' => ch - 'a' + 10,
        else => null,
    };
}

const ImageReader = struct {
    buf: []const u8,
    pos: usize = 0,

    const Record = struct { key: u64, name: []const u8, qty: i64, ntags: u16, tags: []const u8 };

    fn take(r: *ImageReader, n: usize) ?[]const u8 {
        if (r.buf.len - r.pos < n) return null;
        const out = r.buf[r.pos..][0..n];
        r.pos += n;
        return out;
    }

    fn int(r: *ImageReader, comptime I: type) ?I {
        const b = r.take(@sizeOf(I)) orelse return null;
        return std.mem.readInt(I, b[0..@sizeOf(I)], .little);
    }

    /// A length-prefixed string that satisfies the name rules.
    fn str(r: *ImageReader) ?[]const u8 {
        const len = r.int(u16) orelse return null;
        const s = r.take(len) orelse return null;
        return if (validName(s)) s else null;
    }

    fn header(r: *ImageReader) ?u32 {
        const magic = r.take(5) orelse return null;
        if (!std.mem.eql(u8, magic, "LKV1\x01")) return null;
        return r.int(u32);
    }

    fn record(r: *ImageReader) ?Record {
        const key = r.int(u64) orelse return null;
        const name = r.str() orelse return null;
        const qty = r.int(i64) orelse return null;
        const ntags = r.int(u16) orelse return null;
        if (ntags > 16) return null;
        const tags_start = r.pos;
        for (0..ntags) |_| _ = r.str() orelse return null;
        return .{ .key = key, .name = name, .qty = qty, .ntags = ntags, .tags = r.buf[tags_start..r.pos] };
    }
};

const HexWriter = struct {
    w: *Writer,

    fn bytes(h: HexWriter, b: []const u8) !void {
        const digits = "0123456789abcdef";
        for (b) |byte| {
            const out = try h.w.writableArray(2);
            out[0] = digits[byte >> 4];
            out[1] = digits[byte & 15];
        }
    }

    fn int(h: HexWriter, comptime I: type, v: I) !void {
        var b: [@sizeOf(I)]u8 = undefined;
        std.mem.writeInt(I, &b, v, .little);
        try h.bytes(&b);
    }
};

/// In-order output of records with lo <= key < hi. Returns false once a key
/// >= hi has been seen.
fn scanNode(x: *Node, lo: u64, hi: u64, w: *Writer, n: *u64) !bool {
    var i: usize = 0;
    while (i < x.n and x.keys[i] < lo) i += 1;
    if (!x.leaf and !try scanNode(x.kids[i], lo, hi, w, n)) return false;
    while (i < x.n) : (i += 1) {
        if (x.keys[i] >= hi) return false;
        try writeRecord(w, x.keys[i], x.vals[i]);
        n.* += 1;
        if (!x.leaf and !try scanNode(x.kids[i + 1], lo, hi, w, n)) return false;
    }
    return true;
}

fn writeU64(w: *Writer, v: u64) !void {
    var buf: [20]u8 = undefined;
    var i: usize = buf.len;
    var x = v;
    while (true) {
        i -= 1;
        buf[i] = @intCast('0' + x % 10);
        x /= 10;
        if (x == 0) break;
    }
    try w.writeAll(buf[i..]);
}

fn writeRecord(w: *Writer, key: u64, text: []const u8) !void {
    try writeU64(w, key);
    try w.writeByte(' ');
    try w.writeAll(text);
    try w.writeByte('\n');
}

fn errorLine(w: *Writer, line_no: u64) !void {
    try w.writeAll("error line ");
    try writeU64(w, line_no);
    try w.writeByte('\n');
}

/// Run a whole script held in memory.
fn runScript(store: *Store, script: []const u8, w: *Writer) !void {
    var line_no: u64 = 0;
    var pos: usize = 0;
    while (pos < script.len) {
        const end = std.mem.indexOfScalarPos(u8, script, pos, '\n') orelse script.len;
        line_no += 1;
        try store.exec(script[pos..end], line_no, w);
        pos = end + 1;
    }
}

/// Run a script streamed from a file, holding only the current lines in memory.
fn runFile(store: *Store, gpa: Allocator, io: Io, file: Io.File, w: *Writer) !void {
    var buf = try gpa.alloc(u8, 1 << 16);
    defer gpa.free(buf);
    var start: usize = 0;
    var end: usize = 0;
    var scanned: usize = 0; // bytes of buf[start..end] known to hold no '\n'
    var line_no: u64 = 0;
    var eof = false;
    while (true) {
        if (std.mem.indexOfScalarPos(u8, buf[0..end], start + scanned, '\n')) |nl| {
            line_no += 1;
            try store.exec(buf[start..nl], line_no, w);
            start = nl + 1;
            scanned = 0;
            continue;
        }
        scanned = end - start;
        if (eof) {
            if (start < end) {
                line_no += 1;
                try store.exec(buf[start..end], line_no, w);
            }
            return;
        }
        // Make room: slide the partial line to the front, growing if it fills buf.
        if (start > 0) {
            std.mem.copyForwards(u8, buf[0 .. end - start], buf[start..end]);
            end -= start;
            start = 0;
        }
        if (end == buf.len) buf = try gpa.realloc(buf, buf.len * 2);
        const got = file.readStreaming(io, &.{buf[end..]}) catch |err| switch (err) {
            error.EndOfStream => blk: {
                eof = true;
                break :blk 0;
            },
            else => |e| return e,
        };
        end += got;
    }
}

pub fn main(init: std.process.Init) !void {
    const io = init.io;
    const gpa = init.gpa;
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const path: []const u8 = if (args.len > 1) args[1] else init.environ_map.get("KV_INPUT") orelse {
        std.debug.print("usage: kvstore SCRIPT (or set KV_INPUT)\n", .{});
        std.process.exit(2);
    };

    const file = try Io.Dir.cwd().openFile(io, path, .{});
    defer file.close(io);

    var out_buf: [1 << 16]u8 = undefined;
    var out: Io.File.Writer = .init(.stdout(), io, &out_buf);
    const w = &out.interface;

    var store = try Store.init(gpa, std.heap.page_allocator);
    defer store.deinit();
    try runFile(&store, gpa, io, file, w);
    try w.flush();
}

// ---------------------------------------------------------------------------
// Tests

fn runToString(script: []const u8) ![]u8 {
    const gpa = std.testing.allocator;
    var store = try Store.init(gpa, gpa);
    defer store.deinit();
    var out: Writer.Allocating = .init(gpa);
    errdefer out.deinit();
    try runScript(&store, script, &out.writer);
    return out.toOwnedSlice();
}

fn expectRun(script: []const u8, expected: []const u8) !void {
    const got = try runToString(script);
    defer std.testing.allocator.free(got);
    try std.testing.expectEqualStrings(expected, got);
}

test "field parsing" {
    try std.testing.expectEqual(@as(?u64, 0), parseKey("0"));
    try std.testing.expectEqual(@as(?u64, std.math.maxInt(u64)), parseKey("18446744073709551615"));
    try std.testing.expectEqual(@as(?u64, null), parseKey("18446744073709551616"));
    try std.testing.expectEqual(@as(?u64, null), parseKey("01"));
    try std.testing.expectEqual(@as(?i64, std.math.minInt(i64)), parseQty("-9223372036854775808"));
    try std.testing.expectEqual(@as(?i64, null), parseQty("9223372036854775808"));
    try std.testing.expectEqual(@as(?i64, null), parseQty("-0"));
    try std.testing.expectEqual(@as(?i64, null), parseQty("-"));
    try std.testing.expect(validTags("-"));
    try std.testing.expect(!validTags("a,,b"));
    try std.testing.expect(cursorId("a1234567") != null);
    try std.testing.expect(cursorId("a12345678") == null);
    try std.testing.expect(cursorId("1a") == null);
}

test "basic operations" {
    try expectRun(
        \\put 2 b 1 -
        \\put 1 a -5 x,y
        \\get 1
        \\scan 0 10
        \\del 3
        \\del 2
        \\count
        \\stats
        \\check
    ,
        \\inserted
        \\inserted
        \\1 a -5 x,y
        \\1 a -5 x,y
        \\2 b 1 -
        \\scan 2
        \\missing
        \\deleted
        \\count 1
        \\stats height 1 nodes 1 keys 1
        \\check ok
        \\
    );
}

test "save and load round trip" {
    const got = try runToString("put 7 n 3 t,u\nput 1 m -1 -\nsave\n");
    defer std.testing.allocator.free(got);
    const img_line = got[std.mem.indexOf(u8, got, "image ").? ..];
    const hex = std.mem.trimEnd(u8, img_line["image ".len..], "\n");
    const script = try std.fmt.allocPrint(std.testing.allocator, "put 9 z 0 -\nload {s}\nscan 0 100\nload 00\n", .{hex});
    defer std.testing.allocator.free(script);
    try expectRun(script,
        \\inserted
        \\loaded 2
        \\1 m -1 -
        \\7 n 3 t,u
        \\scan 2
        \\bad image
        \\
    );
}

test "randomized operations keep invariants" {
    const gpa = std.testing.allocator;
    var store = try Store.init(gpa, gpa);
    defer store.deinit();
    var prng: std.Random.DefaultPrng = .init(42);
    const rand = prng.random();
    var present: std.AutoHashMapUnmanaged(u64, void) = .empty;
    defer present.deinit(gpa);
    for (0..20000) |_| {
        const k = rand.uintLessThan(u64, 2000);
        if (rand.boolean()) {
            const inserted = try store.tree.put(k, "n 1 -");
            try std.testing.expectEqual(!present.contains(k), inserted);
            try present.put(gpa, k, {});
        } else {
            try std.testing.expectEqual(present.remove(k), store.tree.delete(k));
        }
        try std.testing.expect(store.tree.check());
        try std.testing.expectEqual(@as(u64, present.count()), store.tree.count);
    }
}

test "public fixtures" {
    const build_options = @import("build_options");
    const gpa = std.testing.allocator;
    const io = std.testing.io;
    var dir = try Io.Dir.cwd().openDir(io, build_options.fixtures_dir, .{ .iterate = true });
    defer dir.close(io);
    var it = dir.iterate();
    var ran: usize = 0;
    while (try it.next(io)) |entry| {
        if (!std.mem.endsWith(u8, entry.name, ".ops")) continue;
        const script = try dir.readFileAlloc(io, entry.name, gpa, .unlimited);
        defer gpa.free(script);
        const golden_name = try std.fmt.allocPrint(gpa, "{s}.out", .{entry.name[0 .. entry.name.len - 4]});
        defer gpa.free(golden_name);
        const golden = try dir.readFileAlloc(io, golden_name, gpa, .unlimited);
        defer gpa.free(golden);
        const got = try runToString(script);
        defer gpa.free(got);
        std.testing.expectEqualStrings(golden, got) catch |err| {
            std.debug.print("fixture {s} differs\n", .{entry.name});
            return err;
        };
        ran += 1;
    }
    try std.testing.expect(ran > 0);
}
