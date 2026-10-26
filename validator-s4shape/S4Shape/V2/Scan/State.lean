import S4Shape.V2.Scan.Paths
import Validator.Showcase.LexerCore.ScanState
import Validator.Showcase.LexerCore.SplitPath

/-!
[inferred] Checkpoints retain the frozen scan invariant and its actual live
frame. Only values needed at an outer header are synchronized; the cleanup's
private temporaries and allocator counters may differ.
-- @ref LLP 0002.003#118-s4-the-route — preserve the frozen call-site resources through local shape changes.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

structure Origin where
  af : EntryInput
  av : EntryInput
  frozen : Config
  variant : Config
  initial : LexState
  start : Nat
  finish : Nat
  available : Nat
  ready : ScanReady af frozen initial start finish available
  inputs : Inputs frozen (initial.values "s@1319" ++ [("start@1300",u64 start),
    ("end@1289",u64 finish),("bad_col@1360",u32 1)])
  entries : EntryPair LaserFragment.fn_934 shapeScan (Public af) frozen variant
  same : FragmentV1Machine.SameCaller lexerS3 af av frozen.state.mem variant.state.mem
  contract : InputContract shapeProgram av variant.state.mem
  pools : PoolsReady av variant

/-- There is no successful execution premise in Origin. It is exactly the
existential data already present in the public AtEntries precondition. -/
theorem origin_of_entries (pre : ScanPre af c)
    (entries : EntryPair LaserFragment.fn_934 shapeScan (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) :
    ∃ o : Origin, o.af = af ∧ o.av = av ∧ o.frozen = c ∧ o.variant = d := by
  obtain ⟨initial,start,finish,available,_,ready,inputs⟩ := pre
  exact ⟨⟨af,av,c,d,initial,start,finish,available,ready,inputs,entries,same,contract,pools⟩,
    rfl,rfl,rfl,rfl⟩

def frozenTail (o : Origin) : List Task := .stmt ret :: o.frozen.todo
def variantTail (o : Origin) : List Task := .stmt ret :: o.variant.todo

structure Sync (o : Origin) (f v : Config) (current : LexState) (cursor : Nat) : Prop where
  frozenLive : LiveFrame LaserFragment.fn_934 f
  variantLive : LiveFrame shapeScan v
  frozenInv : ScanInvariant o.af f o.initial current o.start o.finish cursor o.available
  flags : ScanHeaderFlags o.initial current o.start cursor
  endRead : Inputs f [("end@1289",u64 o.finish)]
  frozenFrame : f.frame = o.frozen.frame
  variantFrame : v.frame = o.variant.frame
  frozenCallers : f.callers = o.frozen.callers
  variantCallers : v.callers = o.variant.callers
  formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
    f.frame.read f.state name = v.frame.read v.state name
  cursorRead : Inputs v [("i@1393",u64 cursor)]
  memory : PublicEqual (Public o.af) f v
  frozenEffect : Effect LaserFragment.fn_934 o.frozen f
    (scanWrites o.af o.initial o.start o.finish) scanMutable
  variantEffect : Effect shapeScan o.variant v
    (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenImmutable : ImmutablePreserved lexerS3 o.af o.frozen.state.mem f.state.mem
  variantImmutable : ImmutablePreserved shapeProgram o.av o.variant.state.mem v.state.mem
  contract : InputContract shapeProgram o.av v.state.mem
  pools : PoolsReady o.av v

/-- Changing the continuation never changes synchronized data or resources. -/
theorem Sync.with_todo (h : Sync o f v current cursor) (fTodo vTodo : List Task) :
    Sync o {f with todo := fTodo} {v with todo := vTodo} current cursor :=
  ⟨Split.live_todo h.frozenLive _,Split.live_todo h.variantLive _,h.frozenInv,h.flags,h.endRead,
    h.frozenFrame,h.variantFrame,h.frozenCallers,h.variantCallers,h.formals,h.cursorRead,
    h.memory,h.frozenEffect,h.variantEffect,h.frozenImmutable,h.variantImmutable,h.contract,h.pools⟩

structure Header (o : Origin) where
  frozen : Config
  variant : Config
  current : LexState
  cursor : Nat
  previous : Option (List Nat)
  sync : Sync o frozen variant current cursor
  frozenTodo : frozen.todo = ScanSplit.headTasks previous (frozenTail o)
  variantTodo : variant.todo = headTasks previous (variantTail o)
  decrease : previous = none ∨ ∃ old, previous = some [old] ∧ o.finish-cursor < old

theorem Sync.cursor_bound (h : Sync o f v current cursor) : cursor ≤ o.finish :=
  h.frozenInv.2.2.2.2.2.1

theorem Sync.finish_bound (h : Sync o f v current cursor) : o.finish ≤ o.af.n :=
  h.frozenInv.2.2.2.2.2.2.1

theorem Sync.variant_source (h : Sync o f v current cursor) :
    v.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
  have b := o.entries.buffers ⟨"b","u8",false⟩ (by decide)
  rw [h.variantFrame,←b,o.ready.1.2]
  rw [o.same.1,o.same.2.2.2.2.1]

theorem Sync.header_inputs (h : Sync o f v current cursor) :
    Inputs v [("i@1393",u64 cursor),("end@1289",u64 o.finish)] := by
  intro nv mem
  rcases List.mem_cons.mp mem with rfl | mem
  · exact h.cursorRead ("i@1393",u64 cursor) (by simp)
  · have eq := List.mem_singleton.mp mem
    subst nv
    exact (h.formals "end@1289" (by decide)).symm.trans
      (h.endRead ("end@1289",u64 o.finish) (by simp))

#print axioms origin_of_entries
#print axioms Sync.with_todo
end S4Shape.V2.ScanProgress
