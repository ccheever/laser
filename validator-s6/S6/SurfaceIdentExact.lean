import S6.SurfaceBytePaths
import S6.SurfaceLoopPaths
import S6.SurfaceIdentRun

-- @ref LLP 0002.003#4-sequence-gates-and-cost — annotated identifier execution with actual callee permissions.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

/-- Same binding order and permissions as the machine's real call entry. -/
def identMachineEntry (a : EntryInput) (heap : State) (start limit : Nat) : Scope :=
  ⟨{locals := [("b",.buffer (sourceBuffer a)),("start",Val.nat .size start),("limit",Val.nat .size limit)],
    buffers := [],heap := heapView heap},[],["b","start","limit"]⟩

def identMachineScope (a : EntryInput) (heap : State) (start limit cursor : Nat) : Scope :=
  let entry := identMachineEntry a heap start limit
  {entry with context := entry.context.set "i" (Val.nat .size cursor)}

variable {a : EntryInput} {ir : Config} {start limit cursor : Nat}

theorem ident_index_path (source : Source a ir) (hc : cursor ≤ a.n) :
    ExprPath layouts predicates (.index "b" (.var "i")) (identMachineScope a ir.state start limit cursor)
      (Val.nat .u8 (byteAt a ir.state.mem cursor)) (identMachineScope a ir.state start limit cursor) := by
  simpa only [identMachineScope,identMachineEntry,Context.set,heapView] using
    source_index_path (a := a) (p := predicates) (identMachineScope a ir.state start limit cursor) cursor
      (ExprPath.var (by rfl)) (by rfl) (by omega) (source_nowrap source)
      (source_initialized source cursor (by omega))

theorem ident_add_path (source : Source a ir) (hc : cursor ≤ a.n) (reservations : List (String × Bool)) :
    ExprPath layouts predicates (.binary .add (.var "i") (.num .size 1))
      {identMachineScope a ir.state start limit cursor with context :=
        {(identMachineScope a ir.state start limit cursor).context with reservations := reservations}}
      (Val.nat .size (cursor+1))
      {identMachineScope a ir.state start limit cursor with context :=
        {(identMachineScope a ir.state start limit cursor).context with reservations := reservations}} := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (by rfl)) (ExprPath.num (by decide)) rfl rfl
    (by change cursor < 2^64; omega) (by decide)
    (by simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega])

theorem ident_condition_path (source : Source a ir) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath layouts predicates identCondition (identMachineScope a ir.state start limit cursor)
      (.bool (identAdmit a ir.state.mem cursor limit)) (identMachineScope a ir.state start limit cursor) := by
  let scope := identMachineScope a ir.state start limit cursor
  have hn : a.n ≤ 16777214 := source.1.1.1
  have byteSmall : byteAt a ir.state.mem cursor < 256 := (ir.state.mem _).isLt
  have nextSmall : byteAt a ir.state.mem (cursor+1) < 256 := (ir.state.mem _).isLt
  have byte : ExprPath layouts predicates (.index "b" (.var "i")) scope
      (Val.nat .u8 (byteAt a ir.state.mem cursor)) scope := ident_index_path source (by omega)
  have word : ExprPath layouts predicates (.call "word" [.index "b" (.var "i")]) scope
      (.bool (wordByte (byteAt a ir.state.mem cursor))) scope :=
    word_call_path (by rfl) (by rfl) (by rfl) byteSmall byte
  have eq : ExprPath layouts predicates (.binary .eq (.index "b" (.var "i")) (.num .u8 45)) scope
      (.bool (byteAt a ir.state.mem cursor == 45)) scope :=
    ExprPath.nat_binary byte (ExprPath.num (by decide)) rfl rfl byteSmall (by decide) rfl
  have atPath : ExprPath layouts predicates (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) scope
      (Val.nat .u8 (byteAt a ir.state.mem (cursor+1))) scope := by
    simpa only [scope,identMachineScope,identMachineEntry,Context.set,heapView] using
      at_call_path (a := a) (p := predicates) scope (cursor+1) (by rfl) (ExprPath.var (by rfl))
        (ident_add_path source (by omega) _) rfl (by omega) hn (source_nowrap source)
        (source_initialized source (cursor+1) (by omega))
  have letter : ExprPath layouts predicates
      (.call "letter" [.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]]) scope
      (.bool (letterByte (byteAt a ir.state.mem (cursor+1)))) scope :=
    letter_call_path (by rfl) nextSmall atPath
  have left : ExprPath layouts predicates (.binary .lt (.var "i") (.var "limit")) scope
      (.bool (cursor < limit)) scope :=
    ExprPath.nat_binary (ExprPath.var (by rfl)) (ExprPath.var (by rfl)) rfl rfl
      (by change cursor < 2^64; omega) (by change limit < 2^64; omega) rfl
  exact ExprPath.andThen left (ExprPath.group (ExprPath.orElse word (ExprPath.andThen eq letter)))

theorem ident_invariant_path (source : Source a ir) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ClausesHold layouts predicates [identInvariant] (identMachineScope a ir.state start limit cursor) := by
  intro clause member
  have same : clause = identInvariant := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := source.1.1.1
  apply ExprPath.andThen (a := true) (b := true)
  · exact ExprPath.nat_binary (ExprPath.var (by rfl)) (ExprPath.var (by rfl)) rfl rfl
      (by change cursor < 2^64; omega) (by change limit < 2^64; omega) (by simp [hc])
  · exact ExprPath.nat_binary (ExprPath.var (by rfl))
      (ExprPath.len (by rfl) (by change a.n+64 ≤ 9007199254740991; omega)) rfl rfl
      (by change limit < 2^64; omega) (by change a.n+64 < 2^64; omega)
      (by simp [sourceBuffer,show limit ≤ a.n+64 by omega])

theorem ident_rank_path (source : Source a ir) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath layouts predicates identRank (identMachineScope a ir.state start limit cursor)
      (Val.nat .size (limit-cursor)) (identMachineScope a ir.state start limit cursor) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (by rfl)) (ExprPath.var (by rfl)) rfl rfl
    (by change limit < 2^64; omega) (by change cursor < 2^64; omega) (by simp [hc])

theorem ident_increment_path (source : Source a ir) (hc : cursor ≤ a.n) :
    BodyPath layouts predicates identBody (identMachineScope a ir.state start limit cursor) .normal
      (identMachineScope a ir.state start limit (cursor+1)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  apply BodyPath.addLocal (n := "i") (x := Val.nat .size cursor) (y := Val.nat .size 1)
    (v := Val.nat .size (cursor+1)) rfl rfl (ExprPath.num (by decide))
    ((size_add_range cursor 1 (by omega) (by decide)).trans (by simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega]))
  have same : (identMachineScope a ir.state start limit cursor).context.set "i" (Val.nat .size (cursor+1)) =
      (identMachineScope a ir.state start limit (cursor+1)).context := by
    simp [identMachineScope,identMachineEntry,Context.set,List.filter_filter]
  rw [same]
  change BodyPath layouts predicates [] (identMachineScope a ir.state start limit (cursor+1)) .normal _
  exact BodyPath.nil

theorem ident_source_path (source : Source a ir) (hl : limit ≤ a.n) (hc : cursor ≤ limit)
    (history : Prefix (fun i => identAdmit a ir.state.mem i limit) start cursor)
    (stop : identAdmit a ir.state.mem cursor limit = false) :
    BodyPath layouts predicates identEnd.body (identMachineEntry a ir.state start limit)
      (.returned (Val.nat .size cursor)) (identMachineScope a ir.state start limit cursor) := by
  let Q := fun i => ∀ (previous : Option Int),
    ((((limit-i : Nat) : Int) < 0) || previous.any (fun old => ((limit-i : Nat) : Int) >= old)) = false →
    LoopTestPath layouts predicates identCondition [identInvariant] identRank identBody [.result (.var "i")]
      previous (identMachineScope a ir.state start limit i) (.returned (Val.nat .size cursor))
      (identMachineScope a ir.state start limit cursor)
  have hn : a.n ≤ 16777214 := source.1.1.1
  have last : Q cursor := by
    intro previous valid
    exact LoopTestPath.stop (by simpa only [stop] using ident_condition_path (start := start) source hc hl)
      (BodyPath.result (ExprPath.var (by rfl)))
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
        (by simpa only [positive] using ident_condition_path (start := start) source (show i ≤ limit by omega) hl)
        (ident_rank_path source (by omega) hl) (size_asInt _ (by omega)) valid
        (ident_increment_path source (by omega)) (Or.inl rfl)
        (ident_invariant_path source (by omega) hl)
      apply tail
      change (decide (((limit-(i+1) : Nat) : Int) < 0) ||
        decide (((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int))) = false
      simp [show ¬(((limit-(i+1) : Nat) : Int) < 0) by omega,
        show ¬(((limit-(i+1) : Nat) : Int) >= ((limit-i : Nat) : Int)) by omega]
  have order : ∀ {s f}, Prefix (fun i => identAdmit a ir.state.mem i limit) s f → s ≤ f := by
    intro s f path
    induction path with
    | refl => exact Nat.le_refl _
    | snoc _ _ ih => exact Nat.le_trans ih (Nat.le_succ _)
  have startLe : start ≤ cursor := order history
  apply BodyPath.letMut (ExprPath.var (by rfl))
  change BodyPath layouts predicates [.loop identCondition identInvariant identRank identBody,.result (.var "i")]
    (identMachineScope a ir.state start limit start) _ _
  apply BodyPath.loop (ident_invariant_path source (by omega) hl)
  exact replay _ history last none (by simp)

#print axioms ident_source_path
end S6.Pilot
