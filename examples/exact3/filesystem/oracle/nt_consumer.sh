# Optional cross-crate probe against the toolchain sources in this checkout.
set -eu
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
tc=../toolchain/storage
cp shared/fs_nt.lsrk vendor/base/text.lsrk ../toolchain/shared/lease.lsrk "$d/"
{
    sed -n '1s/, fs_nt_validate//p' oracle/nt_tests.lsrk
    echo 'from "lease.lsrk" import XtcFileLease, xtc_lease_new, xtc_lease_acquire, xtc_lease_find, xtc_lease_release'
    echo 'from "text.lsrk" import base_validate'
    sed -n '/^fn xtc_storage_letter(/,/^$/p' "$tc/local.lsrk"
    sed -n '/^fn xtc_resolve_request(/,/^$/p; /^fn xtc_resolve_finish(/,/^$/p' "$tc/resolution.lsrk"
    sed -n '/^pub fn xtc_cache_timestamp(/,/^$/p' "$tc/cache.lsrk"
    cat "$tc/windows.lsrk"
    sed -n '/^fn nt_feed(/,/^$/p' oracle/nt_tests.lsrk
    cat <<'K'

pub fn test_fs_nt_consumer() -> bool:
	facets no_gc, fuel
	var lease=xtc_lease_new(11)
	let generation=xtc_lease_acquire(edit lease:, role: 1)
	let path=b"x\x00"
	for i in 0..<4:
		var store: FixedArray[u64, 14]=fixed_new()
		var reply: FixedArray[u64, 6]=fixed_new()
		let job=store.as_mut_slice()
		let words=reply.as_mut_slice()
		if xtc_win_step(action: 0, kind: 1, held: true, path: b"x", edit j: job, reply: words)!=4: return false
		var j=fs_nt_begin(slot: lease.slot, generation:, kind: 2, ticket: 1+10*as_u64(i), path:)
		if not nt_feed(edit j:, path:, op: 1, flags: 16, error: 0, cancel: false): return false
		var code: u32=0
		if i==1: code=2
		if i==2: code=5
		if not nt_feed(edit j:, path:, op: 2, flags: 0, error: code, cancel: false): return false
		var id: u64=0
		if code==0:
			if not nt_feed(edit j:, path:, op: 3, flags: 1024*as_u32(i==3), error: 0, cancel: false): return false
			if i==3:
				if not nt_feed(edit j:, path:, op: 5, flags: 0, error: 0, cancel: false): return false
			else:
				if fs_nt_take(edit j:)!=1: return false
				id=91
		if not xtc_lease_find(lease:, slot: j.slot, generation: j.generation, role: 1): return false
		if not fs_nt_toolchain(j:, ticket: job[1], handle: id, edit words:): return false
		let next=xtc_win_step(action: 1, kind: 1, held: true, path: b"x", edit j: job, reply: words)
		if i==0:
			if next!=5 or job[3]!=91: return false
			words[0]=job[1]
			words[1]=0
			if xtc_win_step(action: 1, kind: 1, held: true, path: b"x", edit j: job, reply: words)!=0: return false
		else if next!=0: return false
		if job[9]!=id or job[10]!=as_u64(i==0): return false
		if i<2 and job[2]!=0: return false
		if i==2 and job[2]!=2: return false
		if i==3 and job[2]!=1: return false
	return xtc_lease_release(edit lease:, slot: 11, generation:, role: 1)
K
} > "$d/consumer.lsrk"
"$LASER" test "$d/consumer.lsrk"
