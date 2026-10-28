import S6.Helpers.Loop
import Validator.Showcase.LexerLeaf.Simple.Declaration

-- @ref LLP 0002.003.001#8-the-s6-pilot — the maximal alphanumeric prefix and complete keyword expression at the actual Scope.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false

structure DeclarationScopeData (a : EntryInput) (ir : Config) (entry : Scope) (start limit : Nat) : Prop where
  source : Source a ir
  memory : ir.state.mem = entry.context.heap.mem
  initialized : ir.state.initialized = entry.context.heap.initialized
  bufferRead : machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a))
  startRead : machineRead entry.context entry.loans "start" = .ok (Val.nat .size start)
  limitRead : machineRead entry.context entry.loans "limit" = .ok (Val.nat .size limit)
  endFree : entry.loans.contains "end" = false
  countFree : entry.loans.contains "count" = false

def declarationScopeAt (entry : Scope) (cursor : Nat) : Scope :=
  {entry with context := entry.context.set "end" (Val.nat .size cursor),readonly := entry.readonly.filter (· != "end")}

def declarationFinal (entry : Scope) (start finish : Nat) : Scope :=
  let scope := declarationScopeAt entry finish
  {scope with
    context := scope.context.set "count" (Val.nat .size (finish-start))
    readonly := "count" :: scope.readonly.filter (· != "count")}

def declarationCondition : Surface.Expr := .binary .andThen (.binary .lt (.var "end") (.var "limit"))
  (.group (.binary .orElse (.call "letter" [.index "b" (.var "end")]) (.call "digit" [.index "b" (.var "end")])))
def declarationInvariant : Surface.Expr := .binary .andThen (.binary .le (.var "end") (.var "limit"))
  (.binary .le (.var "limit") (.len "b"))
def declarationRank : Surface.Expr := .binary .sub (.var "limit") (.var "end")
def declarationBody : List Surface.Stmt := [.addAssign (.local "end") (.num .size 1)]
def declarationKeyword : Surface.Expr := match (Pilot.declaration.body[3]? : Option Surface.Stmt) with | some (.result e) => e | _ => .boolean false

def declarationAdmit (a : EntryInput) (mem : Mem) (cursor limit : Nat) : Bool :=
  (cursor < limit) && (letterByte (byteAt a mem cursor) || digitByte (byteAt a mem cursor))

variable {a : EntryInput} {ir : Config} {entry : Scope} {start limit cursor finish : Nat}

theorem declaration_cursor (data : DeclarationScopeData a ir entry start limit) :
    machineRead (declarationScopeAt entry cursor).context (declarationScopeAt entry cursor).loans "end" =
      .ok (Val.nat .size cursor) := by
  simp only [declarationScopeAt,machineRead,data.endFree,Bool.false_eq_true,↓reduceIte]
  exact read_set_scalar _ _ _ _

theorem declaration_index (data : DeclarationScopeData a ir entry start limit) (hc : cursor ≤ a.n) :
    ExprPath fullLayouts fullProgram (.index "b" (.var "end")) (declarationScopeAt entry cursor)
      (Val.nat .u8 (byteAt a ir.state.mem cursor)) (declarationScopeAt entry cursor) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  apply ExprPath.byteIndex (ExprPath.var (declaration_cursor data)) (nat_value .size cursor (by (try simp only [IntTy.width,Width.bits] at *); omega))
  simpa only [declarationScopeAt,Surface.Context.set,← data.memory] using full_source_read_field a
    (declarationScopeAt entry cursor).context cursor
    (buffer_of_machine_read (by simpa [declarationScopeAt] using data.bufferRead)) (by (try simp only [IntTy.width,Width.bits] at *); omega)
    (source_nowrap data.source) (by simpa only [declarationScopeAt,Surface.Context.set,← data.initialized] using source_initialized data.source cursor (by (try simp only [IntTy.width,Width.bits] at *); omega))

theorem declaration_condition_path (data : DeclarationScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath fullLayouts fullProgram declarationCondition (declarationScopeAt entry cursor)
      (.bool (declarationAdmit a ir.state.mem cursor limit)) (declarationScopeAt entry cursor) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have byte := declaration_index data (by omega : cursor ≤ a.n)
  have small : byteAt a ir.state.mem cursor < 256 := (ir.state.mem _).isLt
  apply ExprPath.andThen
  · exact ExprPath.nat_binary (ExprPath.var (declaration_cursor data))
      (ExprPath.var (show machineRead (declarationScopeAt entry cursor).context entry.loans "limit" = .ok (Val.nat .size limit) by
        simpa [declarationScopeAt] using data.limitRead)) rfl rfl (by (try simp only [IntTy.width,Width.bits] at *); omega) (by (try simp only [IntTy.width,Width.bits] at *); omega) rfl
  · exact ExprPath.group (ExprPath.orElse (letter_call_path (by rfl) small byte) (digit_call_path (by rfl) small byte))

theorem declaration_invariant_path (data : DeclarationScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ClausesHold fullLayouts fullProgram [declarationInvariant] (declarationScopeAt entry cursor) := by
  intro clause member
  have same : clause = declarationInvariant := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have lr : machineRead (declarationScopeAt entry cursor).context entry.loans "limit" = .ok (Val.nat .size limit) := by
    simpa [declarationScopeAt] using data.limitRead
  apply ExprPath.andThen (a := true) (b := true)
  · exact ExprPath.nat_binary (ExprPath.var (declaration_cursor data)) (ExprPath.var lr) rfl rfl (by (try simp only [IntTy.width,Width.bits] at *); omega) (by (try simp only [IntTy.width,Width.bits] at *); omega) (by simp [hc])
  · exact ExprPath.nat_binary (ExprPath.var lr)
      (ExprPath.len (by simpa [declarationScopeAt] using data.bufferRead) (by change a.n+64 ≤ 9007199254740991; omega))
      rfl rfl (by (try simp only [IntTy.width,Width.bits] at *); omega) (by change a.n+64 < 2^64; omega) (by simp [sourceBuffer,show limit ≤ a.n+64 by omega])

theorem declaration_rank_path (data : DeclarationScopeData a ir entry start limit) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ExprPath fullLayouts fullProgram declarationRank (declarationScopeAt entry cursor)
      (Val.nat .size (limit-cursor)) (declarationScopeAt entry cursor) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (show machineRead (declarationScopeAt entry cursor).context entry.loans "limit" =
      .ok (Val.nat .size limit) by simpa [declarationScopeAt] using data.limitRead)) (ExprPath.var (declaration_cursor data))
    rfl rfl (by (try simp only [IntTy.width,Width.bits] at *); omega) (by (try simp only [IntTy.width,Width.bits] at *); omega) (by simp [hc])

theorem declaration_increment_path (data : DeclarationScopeData a ir entry start limit) (hc : cursor ≤ a.n) :
    BodyPath fullLayouts fullProgram declarationBody (declarationScopeAt entry cursor) .normal
      (declarationScopeAt entry (cursor+1)) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  apply BodyPath.addLocal (n := "end") (x := Val.nat .size cursor) (y := Val.nat .size 1) (v := Val.nat .size (cursor+1))
  · simp [declarationScopeAt,show "end" ∉ entry.loans by simpa using data.endFree]
  · exact read_set_scalar _ _ _ _
  · exact ExprPath.num (by decide)
  · exact (size_add_range cursor 1 (by (try simp only [IntTy.width,Width.bits] at *); omega) (by decide)).trans
      (by simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega])
  · have same : (declarationScopeAt entry cursor).context.set "end" (Val.nat .size (cursor+1)) =
        (declarationScopeAt entry (cursor+1)).context := by simp [declarationScopeAt,Surface.Context.set,List.filter_filter]
    rw [same]
    exact BodyPath.nil

theorem declaration_keyword_path (data : DeclarationScopeData a ir entry start limit)
    (hs : start ≤ finish) (hf : finish ≤ limit) (hl : limit ≤ a.n) :
    ExprPath fullLayouts fullProgram declarationKeyword (declarationFinal entry start finish)
      (.bool (keywordCode a ir.state.mem start finish)) (declarationFinal entry start finish) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have countRead : machineRead (declarationFinal entry start finish).context entry.loans "count" = .ok (Val.nat .size (finish-start)) := by
    simp only [declarationFinal,declarationScopeAt,machineRead,data.countFree,Bool.false_eq_true,↓reduceIte]
    exact read_set_scalar _ _ _ _
  have startRead : machineRead (declarationFinal entry start finish).context entry.loans "start" = .ok (Val.nat .size start) := by
    simpa [declarationFinal,declarationScopeAt] using data.startRead
  have countEq (n : Nat) (small : n < 2^64) (literal : n ≤ IntTy.size.max) :
      ExprPath fullLayouts fullProgram (.binary .eq (.var "count") (.num .size n)) (declarationFinal entry start finish)
        (.bool (finish-start == n)) (declarationFinal entry start finish) :=
    ExprPath.nat_binary (ExprPath.var countRead) (ExprPath.num literal) rfl rfl (by (try simp only [IntTy.width,Width.bits] at *); omega) small rfl
  have byteEq (off value : Nat) (ho : off < 9) (hv : value < 256) :
      ExprPath fullLayouts fullProgram (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size off))) (.num .u8 value))
        (declarationFinal entry start finish) (.bool (byteAt a ir.state.mem (start+off) == value))
        (declarationFinal entry start finish) := by
    have index : ExprPath fullLayouts fullProgram (.index "b" (.binary .add (.var "start") (.num .size off)))
        (declarationFinal entry start finish) (Val.nat .u8 (byteAt a ir.state.mem (start+off))) (declarationFinal entry start finish) := by
      apply ExprPath.byteIndex
        (ExprPath.nat_binary (ExprPath.var startRead) (ExprPath.num (by change off ≤ 9007199254740991; omega)) rfl rfl
          (by (try simp only [IntTy.width,Width.bits] at *); omega) (by (try simp only [IntTy.width,Width.bits] at *); omega) (by simp [IntTy.max,show start+off ≤ 9007199254740991 by omega])) (nat_value .size (start+off) (by (try simp only [IntTy.width,Width.bits] at *); omega))
      simpa only [declarationFinal,declarationScopeAt,Surface.Context.set,← data.memory] using
        full_source_read_field a (declarationFinal entry start finish).context (start+off)
          (buffer_of_machine_read (by simpa [declarationFinal,declarationScopeAt] using data.bufferRead)) (by (try simp only [IntTy.width,Width.bits] at *); omega)
          (source_nowrap data.source) (by simpa only [declarationFinal,declarationScopeAt,Surface.Context.set,← data.initialized] using source_initialized data.source (start+off) (by (try simp only [IntTy.width,Width.bits] at *); omega))
    exact ExprPath.nat_binary index (ExprPath.num (by change value ≤ 255; omega)) rfl rfl (ir.state.mem _).isLt hv rfl
  unfold keywordCode
  repeat' first
  | apply ExprPath.orElse
  | apply ExprPath.andThen
  | apply ExprPath.group
  | apply newline_path
  | solve | exact countEq _ (by decide) (by decide)
  | solve | exact byteEq _ _ (by decide) (by decide)

theorem declaration_scope_path (data : DeclarationScopeData a ir entry start limit)
    (maximal : MaximalAlpha a ir.state.mem start limit finish) (hl : limit ≤ a.n) :
    BodyPath fullLayouts fullProgram Pilot.declaration.body entry (.returned (.bool (keywordCode a ir.state.mem start finish)))
      (declarationFinal entry start finish) := by
  have hn : a.n ≤ 16777214 := data.source.1.1.1
  have history : Prefix (fun i => declarationAdmit a ir.state.mem i limit) start finish :=
    prefix_from_interval (by
      intro i lo hi
      have alpha := maximal.2.2.1 i lo hi
      simp only [declarationAdmit,Bool.and_eq_true,decide_eq_true_eq,Bool.or_eq_true]
      exact ⟨by have h := maximal.2.1; (try simp only [IntTy.width,Width.bits] at *); omega,alpha⟩) maximal.1
  have stop : declarationAdmit a ir.state.mem finish limit = false := by
    by_cases eq : finish = limit
    · simp [declarationAdmit,eq]
    · have no := maximal.2.2.2 (by have h := maximal.2.1; (try simp only [IntTy.width,Width.bits] at *); omega)
      simpa [declarationAdmit,Alpha,Bool.or_eq_false_iff] using (fun (_ : finish < limit) => no)
  have tail : BodyPath fullLayouts fullProgram [.binding false "count" none (.binary .sub (.var "end") (.var "start")),.result declarationKeyword]
      (declarationScopeAt entry finish) (.returned (.bool (keywordCode a ir.state.mem start finish))) (declarationFinal entry start finish) := by
    apply BodyPath.binding (v := Val.nat .size (finish-start))
    · exact ExprPath.nat_binary (ExprPath.var (declaration_cursor data))
        (ExprPath.var (show machineRead (declarationScopeAt entry finish).context entry.loans "start" = .ok (Val.nat .size start) by
          simpa [declarationScopeAt] using data.startRead)) rfl rfl (by have h := maximal.2.1; (try simp only [IntTy.width,Width.bits] at *); omega)
        (by have h := maximal.1; have h' := maximal.2.1; (try simp only [IntTy.width,Width.bits] at *); omega) (by simp [maximal.1])
    · exact BodyPath.result (declaration_keyword_path data maximal.1 maximal.2.1 hl)
  apply BodyPath.letMut (ExprPath.var data.startRead)
  change BodyPath fullLayouts fullProgram (.annotatedLoop declarationCondition [declarationInvariant] declarationRank declarationBody :: _) _ _ _
  apply BodyPath.annotatedLoop (declaration_invariant_path data (by have h:=maximal.1; have h':=maximal.2.1; omega) hl)
  exact increasing_loop_history (declarationScopeAt entry) history
    (fun i lo hi => declaration_condition_path data (by have h:=maximal.2.1; omega) hl)
    (fun i lo hi => declaration_invariant_path data (by have h:=maximal.2.1; omega) hl)
    (fun i lo hi => declaration_rank_path data (by have h:=maximal.2.1; omega) hl)
    (fun i lo hi => declaration_increment_path data (by have h:=maximal.2.1; omega))
    maximal.2.1 (by (try simp only [IntTy.width,Width.bits] at *); omega) stop tail

theorem declaration_normal : Joint.Normal LaserFragment.fn_948 declaration Joint.Entry.declaration := by
  intro a c entry ready contract
  obtain ⟨start,limit,source,hs,hl,inputs,bufRead,startRead,limitRead,available,mem,init⟩ := contract
  let data : DeclarationScopeData a c entry start limit :=
    ⟨source,mem,init,bufRead,startRead,limitRead,available "end" (by decide),available "count" (by decide)⟩
  obtain ⟨finish,maximal⟩ := maximalAlpha_exists a c.state.mem start limit hs
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    Simple.declaration a c start limit LaserFragment.fn_948 rfl c ⟨ready.1,⟨rfl,ready⟩,source,hs,hl,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨⟨result,rfl,meaning⟩,effect⟩ := post
  have codeMeaning : keywordCode a c.state.mem start finish = true ↔ DeclarationAt a c.state.mem start limit := by
    rw [keyword_code_iff,declarationAt_iff hs]
    rw [maximalAlpha_unique maximal (declarationEnd_spec (a := a) (m := c.state.mem) hs)]
  have same : result = keywordCode a c.state.mem start finish := by
    cases result <;> cases code : keywordCode a c.state.mem start finish <;> simp_all
  refine ⟨[.bool result],t,.bool result,declarationFinal entry start finish,⟨count,segment,safe,immutable⟩,
    effect.1,effect.2.1,?_,?_,rfl,?_,?_,?_⟩
  · simpa only [same,Joint.bodyFlow,Pilot.declaration] using declaration_scope_path data maximal hl
  · simp [declaration]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans init
  · simp [InoutsAgree,LaserFragment.fn_948]

theorem declaration_trap : Joint.Trap LaserFragment.fn_948 declaration Joint.Entry.declaration := Joint.trap_of_normal declaration_normal

#print axioms declaration_cursor
#print axioms declaration_index
#print axioms declaration_condition_path
#print axioms declaration_invariant_path
#print axioms declaration_rank_path
#print axioms declaration_increment_path
#print axioms declaration_keyword_path
#print axioms declaration_scope_path
#print axioms declaration_normal
#print axioms declaration_trap
end S6.Pilot
