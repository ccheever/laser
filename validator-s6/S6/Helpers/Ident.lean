import S6.Helpers.Calls
import S6.Helpers.Traps
import S6.IdentRefinement

-- @ref LLP 0002.003.001#8-the-s6-pilot — identifier histories replay at the actual caller's Scope.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

structure IdentScopeData (a : EntryInput) (ir : Config) (entry : Scope) (start limit : Nat) : Prop where
  source : Source a ir
  memory : ir.state.mem = entry.context.heap.mem
  initialized : ir.state.initialized = entry.context.heap.initialized
  bufferRead : machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a))
  startRead : machineRead entry.context entry.loans "start" = .ok (Val.nat .size start)
  limitRead : machineRead entry.context entry.loans "limit" = .ok (Val.nat .size limit)
  cursorFree : entry.loans.contains "i" = false

def identScopeAt (entry : Scope) (cursor : Nat) : Scope :=
  {entry with context := entry.context.set "i" (Val.nat .size cursor),readonly := entry.readonly.filter (· != "i")}

variable {a : EntryInput} {ir : Config} {entry : Scope} {start limit cursor : Nat}

@[simp] theorem machine_read_set_other (different : name ≠ bound) :
    machineRead (ctx.set bound value) loans name = machineRead ctx loans name := by
  simp only [machineRead,read_set_other ctx bound name value different]

theorem ident_scope_cursor (data : IdentScopeData a ir entry start limit) :
    machineRead (identScopeAt entry cursor).context (identScopeAt entry cursor).loans "i" =
      .ok (Val.nat .size cursor) := by
  simp only [identScopeAt,machineRead,data.cursorFree,Bool.false_eq_true,↓reduceIte,read_set_scalar]
  exact read_set_scalar _ _ _ _

theorem ident_scope_index (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ a.n) :
    ExprPath fullLayouts fullProgram (.index "b" (.var "i")) (identScopeAt entry cursor)
      (Val.nat .u8 (byteAt a ir.state.mem cursor)) (identScopeAt entry cursor) := by
  apply ExprPath.byteIndex (ExprPath.var (ident_scope_cursor data))
    (nat_value .size cursor (by have hn : a.n ≤ 16777214 := data.source.1.1.1; change cursor < 2^64; omega))
  simpa only [identScopeAt,Surface.Context.set,← data.memory] using full_source_read_field a (identScopeAt entry cursor).context cursor
    (buffer_of_machine_read (by simpa [identScopeAt] using data.bufferRead)) (by omega)
    (source_nowrap data.source) (by simpa only [identScopeAt,Surface.Context.set,← data.initialized] using source_initialized data.source cursor (by omega))

theorem ident_scope_add (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ a.n)
    (reservations : List (String × Bool)) :
    ExprPath fullLayouts fullProgram (.binary .add (.var "i") (.num .size 1))
      {identScopeAt entry cursor with context := {(identScopeAt entry cursor).context with reservations := reservations}}
      (Val.nat .size (cursor+1))
      {identScopeAt entry cursor with context := {(identScopeAt entry cursor).context with reservations := reservations}} := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (machine_read_reserve_scalar (ident_scope_cursor data)))
    (ExprPath.num (by decide)) rfl rfl (by change cursor < 2^64; omega) (by decide)
    (by simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega])

theorem ident_scope_condition (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath fullLayouts fullProgram identCondition (identScopeAt entry cursor)
      (.bool (identAdmit a ir.state.mem cursor limit)) (identScopeAt entry cursor) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have byteSmall : byteAt a ir.state.mem cursor < 256 := (ir.state.mem _).isLt
  have nextSmall : byteAt a ir.state.mem (cursor+1) < 256 := (ir.state.mem _).isLt
  have byte := ident_scope_index data (by omega : cursor ≤ a.n)
  have word := word_call_path (p := fullProgram) (by rfl) (by rfl) (by rfl) byteSmall byte
  have eq := ExprPath.nat_binary (op := .eq) byte (ExprPath.num (n := 45) (by decide)) rfl rfl byteSmall (by decide) rfl
  have atPath : ExprPath fullLayouts fullProgram (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)])
      (identScopeAt entry cursor) (Val.nat .u8 (byteAt a ir.state.mem (cursor+1))) (identScopeAt entry cursor) := by
    have path := at_scope_call (identScopeAt entry cursor) a ir (cursor+1) data.source data.memory data.initialized
      (by simpa [identScopeAt] using data.bufferRead) (ident_scope_add data (by omega) _) (by omega)
    simpa only [show cursor+1 < a.n+64 by omega,ite_true] using path
  have letter := letter_call_path (p := fullProgram) (by rfl) nextSmall atPath
  have left := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .lt) (ExprPath.var (ident_scope_cursor data))
    (ExprPath.var (show machineRead (identScopeAt entry cursor).context (identScopeAt entry cursor).loans "limit" =
      .ok (Val.nat .size limit) by simpa [identScopeAt] using data.limitRead)) rfl rfl
    (by change cursor < 2^64; omega) (by change limit < 2^64; omega) rfl
  exact ExprPath.andThen left (ExprPath.group (ExprPath.orElse word (ExprPath.andThen eq letter)))

theorem ident_scope_invariant (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ClausesHold fullLayouts fullProgram [identInvariant] (identScopeAt entry cursor) := by
  intro clause member
  have same : clause = identInvariant := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have limitRead : machineRead (identScopeAt entry cursor).context (identScopeAt entry cursor).loans "limit" =
      .ok (Val.nat .size limit) := by simpa [identScopeAt] using data.limitRead
  have bufRead : machineRead (identScopeAt entry cursor).context (identScopeAt entry cursor).loans "b" =
      .ok (.buffer (sourceBuffer a)) := by simpa [identScopeAt] using data.bufferRead
  apply ExprPath.andThen (a := true) (b := true)
  · exact ExprPath.nat_binary (ExprPath.var (ident_scope_cursor data)) (ExprPath.var limitRead) rfl rfl
      (by change cursor < 2^64; omega) (by change limit < 2^64; omega) (by simp [hc])
  · exact ExprPath.nat_binary (ExprPath.var limitRead)
      (ExprPath.len bufRead (by change a.n+64 ≤ 9007199254740991; omega)) rfl rfl
      (by change limit < 2^64; omega) (by change a.n+64 < 2^64; omega)
      (by simp [sourceBuffer,show limit ≤ a.n+64 by omega])

theorem ident_scope_rank (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath fullLayouts fullProgram identRank (identScopeAt entry cursor)
      (Val.nat .size (limit-cursor)) (identScopeAt entry cursor) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (show machineRead (identScopeAt entry cursor).context
      (identScopeAt entry cursor).loans "limit" = .ok (Val.nat .size limit) by simpa [identScopeAt] using data.limitRead))
    (ExprPath.var (ident_scope_cursor data)) rfl rfl (by change limit < 2^64; omega)
    (by change cursor < 2^64; omega) (by simp [hc])

theorem ident_scope_increment (data : IdentScopeData a ir entry start limit) (hc : cursor ≤ a.n) :
    BodyPath fullLayouts fullProgram identBody (identScopeAt entry cursor) .normal (identScopeAt entry (cursor+1)) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  apply BodyPath.addLocal (n := "i") (x := Val.nat .size cursor) (y := Val.nat .size 1) (v := Val.nat .size (cursor+1))
  · simp [identScopeAt,show "i" ∉ entry.loans by simpa using data.cursorFree]
  · exact read_set_scalar _ _ _ _
  · exact ExprPath.num (by decide)
  · exact (size_add_range cursor 1 (by omega) (by decide)).trans
      (by simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega])
  · have same : (identScopeAt entry cursor).context.set "i" (Val.nat .size (cursor+1)) =
        (identScopeAt entry (cursor+1)).context := by simp [identScopeAt,Surface.Context.set,List.filter_filter]
    rw [same]
    exact BodyPath.nil

theorem ident_scope_path (data : IdentScopeData a ir entry start limit) (hl : limit ≤ a.n) (hc : cursor ≤ limit)
    (history : Prefix (fun i => identAdmit a ir.state.mem i limit) start cursor)
    (stop : identAdmit a ir.state.mem cursor limit = false) :
    BodyPath fullLayouts fullProgram identEnd.body entry (.returned (Val.nat .size cursor)) (identScopeAt entry cursor) := by
  let Q := fun i => ∀ (previous : Option Int),
    ((((limit-i : Nat) : Int) < 0) || previous.any (fun old => ((limit-i : Nat) : Int) >= old)) = false →
    LoopTestPath fullLayouts fullProgram identCondition [identInvariant] identRank identBody [.result (.var "i")]
      previous (identScopeAt entry i) (.returned (Val.nat .size cursor)) (identScopeAt entry cursor)
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have last : Q cursor := by
    intro previous valid
    exact LoopTestPath.stop (by simpa only [stop] using ident_scope_condition data hc hl)
      (BodyPath.result (ExprPath.var (ident_scope_cursor data)))
  have replay : ∀ finish, Prefix (fun i => identAdmit a ir.state.mem i limit) start finish → Q finish → Q start := by
    intro finish history
    induction history with
    | refl => exact id
    | @snoc i prior positive ih =>
      intro tail
      apply ih
      intro previous valid
      have gap : i < limit := by
        have h := positive
        simp only [identAdmit,Bool.and_eq_true,decide_eq_true_eq] at h
        exact h.1
      apply LoopTestPath.next
        (by simpa only [positive] using ident_scope_condition data (show i ≤ limit by omega) hl)
        (ident_scope_rank data (by omega) hl) (size_asInt _ (by omega)) valid
        (ident_scope_increment data (by omega)) (Or.inl rfl) (ident_scope_invariant data (by omega) hl)
      apply tail
      change (decide (((limit-(i+1) : Nat) : Int) < 0) || decide (((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int))) = false
      simp [show ¬(((limit-(i+1) : Nat) : Int) < 0) by omega,
        show ¬(((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int)) by omega]
  have order : ∀ {s f}, Prefix (fun i => identAdmit a ir.state.mem i limit) s f → s ≤ f := by
    intro s f path
    induction path with
    | refl => exact Nat.le_refl _
    | snoc _ _ ih => exact Nat.le_trans ih (Nat.le_succ _)
  have startLe : start ≤ cursor := order history
  apply BodyPath.letMut (ExprPath.var data.startRead)
  apply BodyPath.loop (ident_scope_invariant data (by omega) hl)
  exact replay _ history last none (by simp)

theorem ident_end_normal : Joint.Normal LaserFragment.fn_945 identEnd Joint.Entry.ident_end := by
  intro a c entry ready contract
  obtain ⟨start,limit,source,hs,hl,inputs,bufRead,startRead,limitRead,available,mem,init⟩ := contract
  let data : IdentScopeData a c entry start limit :=
    ⟨source,mem,init,bufRead,startRead,limitRead,available "i" (by decide)⟩
  obtain ⟨result,last,checked,hframe,effect,hlo,hhi,stop,history⟩ := ident_joint a c start limit ready source hs hl inputs
  refine ⟨[u64 result],last,Val.nat .size result,identScopeAt entry result,checked,hframe,
    checked_callers checked,ident_scope_path data hl hhi history stop,?_,rfl,
    effect.memory.trans mem,effect.initialized.trans init,?_⟩
  · simp [identEnd]
  · simp [InoutsAgree,LaserFragment.fn_945]

theorem ident_end_trap : Joint.Trap LaserFragment.fn_945 identEnd Joint.Entry.ident_end := Joint.trap_of_normal ident_end_normal

#print axioms machine_read_set_other
#print axioms ident_scope_cursor
#print axioms ident_scope_index
#print axioms ident_scope_add
#print axioms ident_scope_condition
#print axioms ident_scope_invariant
#print axioms ident_scope_rank
#print axioms ident_scope_increment
#print axioms ident_scope_path
#print axioms ident_end_normal
#print axioms ident_end_trap
end S6.Pilot
