# Android JNI

The platform owns object handles, JNI function tables, thread
attachment, array allocation, class lookup and Java exceptions.
The session retains its handle until the platform destroys it.
JNI lends a bounded byte or word destination for one call. K
encodes UTF-16, prepares printable exception text, frames aborted
request IDs and chooses the fields and flags published to Java.
The input owner releases the loan after the shim makes the
requested JNI call. A failed conversion publishes no new string.
The group check uses a disposable host build of the JNI modules
and explicit test functions in place of selected VM operations.
The platform-only portions remain outside the coverage claim.

The JNI module is gated on Android. The scratch package admits the
same source under cfg(test), including layout, multi-window and the
Tier-2 query. The test only exposes the SDK lookup and shaper helper
from the latter, leaving the Tier-2 invalidation export gated on its
normal engine feature. The function table supplies controlled class
lookup, SDK reads, exception state, UTF-16 output, throwing and local
reference release. The capture moves the pinned conversion expressions
into callable helpers. Reference results include both signed zeros,
an exception during SDK lookup, missing class, nulls within strings,
ordered pairs of intents, absent and empty targets and IDs above 2^63.

`ah_jni_string` accepts whole UTF-8 scalars. Operation one emits
little-endian UTF-16. Operation two produces JNI refusal text with
one space per NUL and one question mark per non-ASCII scalar.
A nonnegative result publishes that many bytes. A malformed input
or unknown operation returns -1. A short loan returns -2. Discard
the uncommitted output on either error. The adapter sends at most
65,536 bytes at a time and retains incomplete scalars for the next
chunk. Destination capacity is at most twice the source length.
The separate field decoder handles the opposite direction.

`ah_jni_decimal` returns the number of ASCII digits or zero on a
short loan. `ah_jni_aborted` writes one count followed by 64-bit
IDs in order. A continuation omits the header. Each call returns
the byte count or -1. The session's empty queue produces no frame.
`ah_jni_window_intent` writes the verb, one boolean digit and two
source slot indices in eight bytes. `ah_jni_select` uses tags 1–7
for time, hinge, gesture flags, layout time, curve presence, SDK
selection and layout output eligibility. Signed values cross as
raw bits of the corresponding Java integer width.

The two short JNI files that hand off clipboard and palette calls
are platform shims. Their portable behavior belongs to the effects
and colours groups. No Android ART, APK, device, platform clipboard
or palette delivery is claimed. The host checks keep the JVM and
two device tests ignored and separately run the IME source check.
