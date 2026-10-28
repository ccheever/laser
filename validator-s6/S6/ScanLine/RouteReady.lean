import S6.ScanLine.SharedInputs
import S6.ScanLine.Invariant
import S6.ScanLine.ArmLocals
import S6.ScanLine.VendorJoint

/-!
[inferred] One endpoint relation serves the whole dispatcher. It carries the
resource invariant and actual source permissions, without branch histories.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common dispatcher boundary.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def routeKeep : List Name := Scan.scanKeep++["c@1484","begin@1610","vendor@1684","kind@1773"]
def routeInput (byte : BitVec 8) (cursor finish vendor bad : Nat) : CoreRules.Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("i@1393",u64 cursor),("end@1289",u64 finish),
    ("vendor@1684",u64 vendor),("bad_col@1360",u32 bad)]

structure RouteReady (a : EntryInput) (origin c : Config) (s : Scope) (initial current : LexState)
    (start finish cursor available vendor : Nat) (byte : BitVec 8) : Prop where
  live : LiveFrame scanLineFn c
  inv : ScanInvariant a c initial current start finish cursor available
  originInv : ScanInvariant a origin initial current start finish cursor available
  flags : ScanFlags initial current
  initialBounds : initial.depth ≤ start ∧ initial.base ≤ start
  inside : cursor < finish
  vendorBound : vendor ≤ finish
  header : CursorScope a s cursor finish
  fields : FieldsAgree s.context current
  badRead : s.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1))
  beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size cursor)
  byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat)
  vendorRead : machineRead s.context s.loans "vendor" = .ok (Val.nat .size vendor)
  tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a))
  free : s.context.reservations.any (fun r => r.1 == "toks") = false
  shared : SharedStateAgree scanLineFn c.frame c.state s.context
  input : Inputs c (routeInput byte cursor finish vendor (cursor-initial.base+1))
  byteValue : byteAt a c.state.mem cursor = byte.toNat

variable {a : EntryInput} {origin c t : Config} {s : Scope} {initial current : LexState}
  {start finish cursor available vendor : Nat} {byte : BitVec 8}

theorem RouteReady.with_todo (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (todo : List Task) : RouteReady a origin {c with todo} s initial current start finish cursor available vendor byte :=
  ⟨Split.live_todo ready.live _,ready.inv,ready.originInv,ready.flags,ready.initialBounds,ready.inside,ready.vendorBound,
    ready.header,ready.fields,ready.badRead,ready.beginRead,ready.byteRead,ready.vendorRead,ready.tokensRead,ready.free,ready.shared,ready.input,ready.byteValue⟩

theorem RouteReady.after_read (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (path : CoreRules.ReadPath lexerS3 a routeKeep c t) :
    RouteReady a origin t s initial current start finish cursor available vendor byte := by
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := path
  have alloc := AllocReadEffect.of_read effect
  have kept : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ member => List.mem_append_left _ member
  have live := ready.live.after frame callers alloc.grows (alloc.fresh (fun b hb => (ready.live.bounds b hb).1) ready.live.fresh)
  have shared := shared_read_effect ready.shared (restrict_read effect (by
    intro name member
    exact List.mem_append_left _ (List.mem_append_left _ member)))
  refine ⟨live,invariant_of_alloc ready.inv frame alloc kept,ready.originInv,ready.flags,ready.initialBounds,
    ready.inside,ready.vendorBound,ready.header,ready.fields,ready.badRead,ready.beginRead,ready.byteRead,ready.vendorRead,
    ready.tokensRead,ready.free,?_,?_,?_⟩
  · simpa only [frame] using shared
  · intro pair member
    have named : pair.1 ∈ routeKeep := by
      simp only [routeInput,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> simp [routeKeep,Scan.scanKeep,Scan.scanReadonly]
    have same : c.frame.read t.state pair.1 = c.frame.read c.state pair.1 := effect.1.2.2.2.2.2 pair.1 named
    rw [frame]
    exact same.trans (ready.input pair member)
  · simpa only [alloc.memory] using ready.byteValue

theorem invariant_prefix (inv : ScanInvariant a c initial current start finish cursor available) : TokenPrefix a c current.ntok := by
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩ := inv
  exact prefix_

theorem invariant_tail (inv : ScanInvariant a c initial current start finish cursor available) :
    TemplateTail a current.ntok current.ntok (finish-cursor) := by
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,tail⟩ := inv
  exact tail

theorem route_candidate {final : Scope} {next kind depth : Nat} (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (live : LiveFrame scanLineFn t) (src : Source a t) (tokens : Tokens a t) (pool : Pool a t)
    (prefix_ : TokenPrefix a t current.ntok)
    (progress : cursor < next) (upper : next ≤ finish) (kindBound : kind ≤ 41) (depthBound : depth ≤ current.depth+1)
    (shared : SharedStateAgree scanLineFn t.frame t.state final.context)
    (fields : FieldsAgree final.context {current with depth})
    (badRead : final.context.read "bad_col" = .ok (Val.nat .u32 (cursor-initial.base+1)))
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next))
    (beginRead : t.frame.read t.state "begin@1610" = .ok (u64 cursor))
    (kindRead : t.frame.read t.state "kind@1773" = .ok (u32 kind))
    (endRead : t.frame.read t.state "end@1289" = .ok (u64 finish)) :
    ScanSplit.Candidate a origin t initial current start finish cursor next available kind depth := by
  refine ⟨ready.originInv,ready.flags,ready.initialBounds,live,src,tokens,pool,prefix_,progress,upper,kindBound,depthBound,?_⟩
  have input := shared_state_inputs shared fields badRead
  intro pair member
  rcases List.mem_append.mp member with state | local_
  · exact input pair (List.mem_append_left _ state)
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at local_
    rcases local_ with rfl | rfl | rfl | rfl | rfl
    · exact cursorRead
    · exact beginRead
    · exact kindRead
    · exact endRead
    · exact input ("bad_col@1360",u32 (cursor-initial.base+1)) (by simp)
end S6.ScanLine
