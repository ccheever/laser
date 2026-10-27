import S6.Helpers.TrimmedIR
import S6.Helpers.ScopedReplay

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact trimmed-end expressions under actual local loans and readonly names.
namespace S6.Pilot.TrimmedScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare
open ScopedReplay
open S6.Pilot.ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false

def names : List String := ["b","begin","finish","end","c","a","d"]
class ClearLoans (loans : List String) : Prop where
  clear : ∀ name ∈ names, loans.contains name = false
instance {loans : List String} [ClearLoans loans] : LoanFree loans "b" :=
  ⟨ClearLoans.clear "b" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "begin" :=
  ⟨ClearLoans.clear "begin" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "finish" :=
  ⟨ClearLoans.clear "finish" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "end" :=
  ⟨ClearLoans.clear "end" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "c" :=
  ⟨ClearLoans.clear "c" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "a" :=
  ⟨ClearLoans.clear "a" (by simp [names])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "d" :=
  ⟨ClearLoans.clear "d" (by simp [names])⟩

structure Bindings (a : EntryInput) (ctx : Surface.Context) (begin finish cursor : Nat) : Prop where
  first : ctx.read "begin" = .ok (Val.nat .size begin)
  last : ctx.read "finish" = .ok (Val.nat .size finish)
  cursor : ctx.read "end" = .ok (Val.nat .size cursor)
  buffer : ctx.buffer "b" = .ok (sourceBuffer a)

structure Header (a : EntryInput) (ir : Config) (ctx : Surface.Context) (begin finish cursor : Nat) : Prop where
  source : Source a ir
  bindings : Bindings a ctx begin finish cursor
  memory : ctx.heap.mem = ir.state.mem
  initialized : ctx.heap.initialized = ir.state.initialized
  bounds : begin ≤ cursor ∧ cursor ≤ finish ∧ finish ≤ a.n

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish cursor : Nat}
variable {loans : List String} [ClearLoans loans]

theorem Bindings.set_aux (h : Bindings a ctx begin finish cursor) (name : String) (value : Val)
    (fresh : name ∈ ["c","a","d"]) : Bindings a (ctx.set name value) begin finish cursor := by
  have distinct (key : String) (member : key ∈ ["begin","finish","end","b"]) : key ≠ name := by
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at fresh member
    rcases fresh with rfl | rfl | rfl <;> rcases member with rfl | rfl | rfl | rfl <;> decide
  constructor
  · exact (read_set_other _ _ _ _ (distinct "begin" (by simp))).trans h.first
  · exact (read_set_other _ _ _ _ (distinct "finish" (by simp))).trans h.last
  · exact (read_set_other _ _ _ _ (distinct "end" (by simp))).trans h.cursor
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (distinct "b" (by simp))] using h.buffer

theorem Header.set_aux (h : Header a ir ctx begin finish cursor) (name : String) (value : Val)
    (fresh : name ∈ ["c","a","d"]) : Header a ir (ctx.set name value) begin finish cursor :=
  ⟨h.source,h.bindings.set_aux name value fresh,h.memory,h.initialized,h.bounds⟩

theorem Bindings.set_end (h : Bindings a ctx begin finish cursor) (next : Nat) :
    Bindings a (ctx.set "end" (Val.nat .size next)) begin finish next := by
  constructor
  · exact (read_set_other _ _ _ _ (by decide)).trans h.first
  · exact (read_set_other _ _ _ _ (by decide)).trans h.last
  · exact read_set_scalar _ _ _ _
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "b" ≠ "end")] using h.buffer

theorem Header.set_end (h : Header a ir ctx begin finish cursor) (next : Nat) (lo : begin ≤ next) (hi : next ≤ finish) :
    Header a ir (ctx.set "end" (Val.nat .size next)) begin finish next :=
  ⟨h.source,h.bindings.set_end next,h.memory,h.initialized,lo,hi,h.bounds.2.2⟩

def condition : Surface.Expr := .binary .gt (.var "end") (.var "begin")
def invariant : Surface.Expr := .binary .andThen (.binary .andThen
  (.binary .le (.var "begin") (.var "end")) (.binary .le (.var "end") (.var "finish")))
  (.binary .le (.var "finish") (.len "b"))
def rank : Surface.Expr := .binary .sub (.var "end") (.var "begin")
def body : List Surface.Stmt := match (trimmedEnd.body[1]? : Option Surface.Stmt) with
  | some (.annotatedLoop _ _ _ statements) => statements | _ => []
def threeExpr : Surface.Expr := match (body[3]? : Option Surface.Stmt) with
  | some (.branch _ [_,_,.branch expr _ _] _) => expr | _ => .boolean false

theorem pure_group (path : PureValue (loans := loans) ls p c e v) : PureValue (loans := loans) ls p c (.group e) v :=
  fun readonly => ExprPath.group (path readonly)
theorem pure_newline (path : PureValue (loans := loans) ls p c e v) : PureValue (loans := loans) ls p c (.newline e) v :=
  fun readonly => newline_path (path readonly)

theorem index_path (h : Header a ir ctx begin finish cursor)
    (index : PureValue (loans := loans) fullLayouts fullProgram ctx expr (Val.nat .size i)) (bound : i < a.n+64) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.index "b" expr) (Val.nat .u8 (byteAt a ir.state.mem i)) := by
  intro readonly
  apply ExprPath.byteIndex (index readonly) (nat_value .size i (by have hn : a.n ≤ 16777214 := h.source.1.1.1; change i < 2^64; omega))
  simpa only [h.memory] using full_source_read_field a ctx i h.bindings.buffer bound (source_nowrap h.source)
    (by rw [h.initialized]; exact source_initialized h.source i bound)

theorem sub_index (h : Header a ir ctx begin finish cursor) (off : Nat) (positive : off ≤ cursor) (small : off ≤ 3) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.index "b" (.binary .sub (.var "end") (.num .size off)))
      (Val.nat .u8 (byteAt a ir.state.mem (cursor-off))) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  apply index_path (loans := loans) h
  · exact pure_nat_sub (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor)
      (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by change off ≤ 9007199254740991; omega))
      (by change cursor < 2^64; have hi := h.bounds.2.1; have hf := h.bounds.2.2; omega)
      (by change off < 2^64; omega) positive
  · have hi := h.bounds.2.1; have hf := h.bounds.2.2; omega

theorem condition_path (h : Header a ir ctx begin finish cursor) :
    PureValue (loans := loans) fullLayouts fullProgram ctx condition (.bool (begin < cursor)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,hf⟩ := h.bounds
  intro readonly
  apply ExprPath.binary (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor readonly)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.first readonly) rfl rfl
  simp [checkedBinary,Val.nat,IntTy.signed,IntTy.width,Value.asNat,Width.bits,Surface.lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure,show (IntTy.size != .size) = false from rfl,
    Nat.mod_eq_of_lt (show cursor < 2^64 by omega),Nat.mod_eq_of_lt (show begin < 2^64 by omega)]

theorem invariant_path (h : Header a ir ctx begin finish cursor) :
    PureClauses (loans := loans) fullLayouts fullProgram ctx [invariant] := by
  intro clause member
  have same : clause = invariant := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,hf⟩ := h.bounds
  have first := pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.first)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor) (by change begin < 2^64; omega) (by change cursor < 2^64; omega)
  have last := pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.last) (by change cursor < 2^64; omega) (by change finish < 2^64; omega)
  have length : PureValue (loans := loans) fullLayouts fullProgram ctx (.len "b") (Val.nat .size (a.n+64)) := by
    intro readonly
    apply ExprPath.len (descriptor := sourceBuffer a)
    · simp only [machineRead,LoanFree.clear (loans := loans) (name := "b"),Bool.false_eq_true,↓reduceIte]
      exact buffer_read h.bindings.buffer
    · change a.n+64 ≤ 9007199254740991; omega
  have bound := pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.last) length
    (by change finish < 2^64; omega) (by change a.n+64 < 2^64; omega)
  exact (pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) (pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) first last) bound).trans
    (by simp [lo,hi,show finish ≤ a.n+64 by omega])

theorem rank_path (h : Header a ir ctx begin finish cursor) :
    PureValue (loans := loans) fullLayouts fullProgram ctx rank (Val.nat .size (cursor-begin)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,hf⟩ := h.bounds
  exact pure_nat_sub (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.first)
    (by change cursor < 2^64; omega) (by change begin < 2^64; omega) lo

theorem ascii_path (read : ctx.read "c" = .ok (Val.nat .u8 c)) (small : c < 256) :
    PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .orElse (.binary .eq (.var "c") (.num .u8 32))
        (.binary .andThen (.binary .ge (.var "c") (.num .u8 9)) (.binary .le (.var "c") (.num .u8 13))))
      (.bool (trimAscii c)) := by
  exact pure_orElse (loans := loans) (ls := fullLayouts) (p := fullProgram) (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) read small (by decide) (by decide))
    (pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (pure_nat_ge (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) read) (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide)) small (by decide))
      (pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) read) (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide)) small (by decide)))

theorem gap_path (h : Header a ir ctx begin finish cursor) (off : Nat) (small : off ≤ 3) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.binary .ge (.var "end") (.binary .add (.var "begin") (.num .size off)))
      (.bool (begin+off ≤ cursor)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,hf⟩ := h.bounds
  exact pure_nat_ge (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.cursor)
    (pure_nat_add (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.bindings.first)
      (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by change off ≤ 9007199254740991; omega))
      (by change begin < 2^64; omega) (by change off < 2^64; omega) (by change begin+off ≤ 9007199254740991; omega))
    (by change cursor < 2^64; omega) (by change begin+off < 2^64; omega)

theorem two_path (h : Header a ir ctx begin finish cursor)
    (read : ctx.read "c" = .ok (Val.nat .u8 c)) (small : c < 256) :
    PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .andThen (.binary .andThen
        (.binary .ge (.var "end") (.binary .add (.var "begin") (.num .size 2)))
        (.binary .eq (.index "b" (.binary .sub (.var "end") (.num .size 2))) (.num .u8 194)))
        (.group (.binary .orElse (.binary .eq (.var "c") (.num .u8 133)) (.binary .eq (.var "c") (.num .u8 160)))))
      (.bool (trimTwo a ir.state.mem begin cursor c)) := by
  have test := gap_path (loans := loans) h 2 (by decide)
  have right := pure_group (loans := loans) (ls := fullLayouts) (p := fullProgram) (pure_orElse (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 133) read small (by decide) (by decide))
    (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 160) read small (by decide) (by decide)))
  by_cases gap : begin+2 ≤ cursor
  · exact pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) (pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) test
      (pure_nat_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (sub_index (loans := loans) h 2 (by omega) (by decide))
        (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (k := .u8) (n := 194) (by decide)) (ir.state.mem _).isLt (by decide))) right
  · intro readonly
    have first : ExprPath fullLayouts fullProgram (.binary .andThen
        (.binary .ge (.var "end") (.binary .add (.var "begin") (.num .size 2)))
        (.binary .eq (.index "b" (.binary .sub (.var "end") (.num .size 2))) (.num .u8 194)))
        ⟨ctx,loans,readonly⟩ (.bool false) ⟨ctx,loans,readonly⟩ :=
      ExprPath.shortStop (by simpa only [gap,decide_false] using test readonly) (Or.inl rfl) rfl
    simpa only [trimTwo,gap,decide_false,Bool.false_and] using ExprPath.andThen first (right readonly)

theorem three_path (readA : ctx.read "a" = .ok (Val.nat .u8 x)) (readD : ctx.read "d" = .ok (Val.nat .u8 y))
    (readC : ctx.read "c" = .ok (Val.nat .u8 c)) (hx : x < 256) (hy : y < 256) (hc : c < 256) :
    PureValue (loans := loans) fullLayouts fullProgram ctx threeExpr (.bool (trimThreeBytes x y c)) := by
  unfold trimThreeBytes
  repeat' first
  | apply pure_orElse (loans := loans) (ls := fullLayouts) (p := fullProgram)
  | apply pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
  | apply pure_group (loans := loans) (ls := fullLayouts) (p := fullProgram)
  | apply pure_newline (loans := loans) (ls := fullLayouts) (p := fullProgram)
  | solve | exact pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) readA hx (by decide) (by decide)
  | solve | exact pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) readD hy (by decide) (by decide)
  | solve | exact pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) readC hc (by decide) (by decide)
  | solve | exact pure_nat_ge (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) readC) (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide)) hc (by decide)
  | solve | exact pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) readC) (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide)) hc (by decide)

end S6.Pilot.TrimmedScope
