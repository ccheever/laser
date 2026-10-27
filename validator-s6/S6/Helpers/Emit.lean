import S6.Helpers.Memory
import S6.Helpers.Traps
import S6.EmitRefinement

-- @ref LLP 0002.003.001#8-the-s6-pilot — emit retains all State cells and every token byte at arbitrary source scopes.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

structure EmitScopeData (a : EntryInput) (entry : Scope) (s : LexState) (kind first last col : Nat) : Prop where
  tokens : machineRead entry.context entry.loans "toks" = .ok (.buffer (tokenBuffer a))
  stateRead : machineRead entry.context entry.loans "s" = .ok (.record (stateFields s))
  kindRead : machineRead entry.context entry.loans "kind" = .ok (Val.nat .u32 kind)
  firstRead : machineRead entry.context entry.loans "begin" = .ok (Val.nat .size first)
  lastRead : machineRead entry.context entry.loans "end" = .ok (Val.nat .size last)
  colRead : machineRead entry.context entry.loans "col" = .ok (Val.nat .size col)
  writable : entry.readonly.contains "s" = false

def emitStores (entry : Scope) (a : EntryInput) (s : LexState) (kind first last col : Nat) : Scope :=
  tokenStore (tokenStore (tokenStore (tokenStore entry a s.ntok "start" 0 (BitVec.ofNat 32 first))
    a s.ntok "end" 4 (BitVec.ofNat 32 last)) a s.ntok "line" 8 (BitVec.ofNat 32 s.line))
    a s.ntok "col_kind" 12 (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind)

def emitFinal (entry : Scope) (a : EntryInput) (s : LexState) (kind first last col : Nat) : Scope :=
  if s.nref = 0 then
    let stored := emitStores entry a s kind first last col
    {stored with context := stored.context.set "s" (.record (stateFields {s with ntok := s.ntok+1}))}
  else entry

variable {a : EntryInput} {entry : Scope} {s : LexState} {kind first last col : Nat}

theorem emit_packed_scope (data : EmitScopeData a entry s kind first last col) (hc : col ≤ 16777215) :
    ExprPath fullLayouts fullProgram (.binary .bitOr (.binary .shl (conversion "col") (.num .i53 8)) (.var "kind"))
      entry (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind))) entry := by
  apply ExprPath.binary (x := Val.nat .u32 (256*col)) (y := Val.nat .u32 kind)
  · exact ExprPath.binary (conversion_path entry "col" col data.colRead (by omega) (by omega))
      (ExprPath.num (by decide)) rfl rfl
      ((u32_shift8_range col (by omega)).trans (by simp [show col*256 ≤ 4294967295 by omega]))
  · exact ExprPath.var data.kindRead
  · rfl
  · rfl
  · have hpack := (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind).isLt
    have hpack' : 256*col % 4294967296 ||| kind % 4294967296 ≤ 4294967295 := by
      simp only [BitVec.toNat_or,BitVec.toNat_ofNat,Nat.reducePow] at hpack
      omega
    simp [checkedBinary,IntTy.signed,Val.nat,Value.asNat,Surface.lift,Except.mapError,
      Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.width,IntTy.max,Width.bits,
      unsigned_or32,hpack',show (IntTy.u32 != .u32) = false from rfl]

theorem emit_data_store (data : EmitScopeData a entry s kind first last col) :
    EmitScopeData a (tokenStore entry a index field off value) s kind first last col :=
  ⟨data.tokens,data.stateRead,data.kindRead,data.firstRead,data.lastRead,data.colRead,data.writable⟩

theorem emit_increment_scope (data : EmitScopeData a entry s kind first last col)
    (hsize : s.ntok+1 ≤ 9007199254740991) :
    BodyPath fullLayouts fullProgram [.addAssign (.field "s" "ntok") (.num .size 1)] entry .normal
      {entry with context := entry.context.set "s" (.record (stateFields {s with ntok := s.ntok+1}))} := by
  have notLoan : entry.loans.contains "s" = false := by
    have stateRead := data.stateRead
    unfold machineRead at stateRead
    split at stateRead
    · cases stateRead
    · rename_i clear; exact Bool.eq_false_iff.mpr clear
  have read : entry.context.read "s" = .ok (.record (stateFields s)) := context_read_of_machine_read data.stateRead
  apply BodyPath.addField (after_ := entry.context.set "s" (.record (stateFields {s with ntok := s.ntok+1}))) (x := Val.nat .size s.ntok) (y := Val.nat .size 1) (v := Val.nat .size (s.ntok+1))
  · simp only [data.writable,notLoan,Bool.or_self]
  · simp [data.stateRead,getField,stateFields,Surface.lift,Except.mapError,Option.toExcept,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [Target.read,read,getField,stateFields,Surface.lift,Except.mapError,Option.toExcept,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact ExprPath.num (by decide)
  · exact (size_add_range s.ntok 1 (by omega) (by decide)).trans (by simp [IntTy.max,hsize])
  · simp [Target.write,read,stateFields,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact BodyPath.nil

theorem emit_scope_path (data : EmitScopeData a entry s kind first last col)
    (hnref : s.nref < 2^64) (hsize : s.ntok+1 ≤ 9007199254740991)
    (hindex : s.nref = 0 → s.ntok < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (hfirst : first ≤ 4294967295) (hlast : last ≤ 4294967295) (hcol : col ≤ 16777215) :
    BodyPath fullLayouts fullProgram emit.body entry .normal (emitFinal entry a s kind first last col) := by
  have stateField (name : String) :
      (do getField (← machineRead entry.context entry.loans "s") name) = getField (.record (stateFields s)) name := by
    simp [data.stateRead,Bind.bind,Except.bind]
  have test : checkedBinary .eq (Val.nat .size s.nref) (Val.nat .size 0) = .ok (.bool (s.nref == 0)) := by
    simp [checkedBinary,IntTy.signed,Val.nat,Value.asNat,IntTy.width,IntTy.max,Width.bits,
      lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
      show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hnref]
  apply BodyPath.branch (ExprPath.binary (ExprPath.field (by rw [stateField]; rfl)) (ExprPath.num (by decide)) rfl rfl test)
  by_cases hz : s.nref = 0
  · simp only [hz,beq_self_eq_true,↓reduceIte,List.append_nil,emitBody]
    apply token_store_scope_path (field := "start") (off := 0) (value := BitVec.ofNat 32 first)
      (integer := ExprPath.field (by rw [stateField]; rfl)) (buf := buffer_of_machine_read data.tokens)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := conversion_path _ "begin" first data.firstRead (by omega) hfirst)
    apply token_store_scope_path (field := "end") (off := 4) (value := BitVec.ofNat 32 last)
      (integer := ExprPath.field (by simp only [tokenStore_read]; rw [stateField]; rfl))
      (buf := by simpa using buffer_of_machine_read data.tokens)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := conversion_path _ "end" last (by simpa using data.lastRead) (by omega) hlast)
    apply token_store_scope_path (field := "line") (off := 8) (value := BitVec.ofNat 32 s.line)
      (integer := ExprPath.field (by simp only [tokenStore_read]; rw [stateField]; rfl))
      (buf := by simpa using buffer_of_machine_read data.tokens)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := ExprPath.field (by simp only [tokenStore_read]; rw [stateField]; rfl))
    apply token_store_scope_path (field := "col_kind") (off := 12)
      (value := BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind)
      (integer := ExprPath.field (by simp only [tokenStore_read]; rw [stateField]; rfl))
      (buf := by simpa using buffer_of_machine_read data.tokens)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := emit_packed_scope (emit_data_store (emit_data_store (emit_data_store data))) hcol)
    change BodyPath fullLayouts fullProgram [.addAssign (.field "s" "ntok") (.num .size 1)]
      (emitStores entry a s kind first last col) .normal (emitFinal entry a s kind first last col)
    simpa only [emitFinal,emitStores,stateFields,hz,ite_true] using emit_increment_scope
      (emit_data_store (emit_data_store (emit_data_store (emit_data_store data)))) hsize
  · simp only [hz,beq_iff_eq,↓reduceIte,List.append_nil,emitFinal]
    exact BodyPath.nil

theorem emit_scope_memory (mem : ir.mem = entry.context.heap.mem) (init : ir.initialized = entry.context.heap.initialized) :
    (emitModel a ir s kind first last col).mem = (emitFinal entry a s kind first last col).context.heap.mem ∧
    (emitModel a ir s kind first last col).initialized = (emitFinal entry a s kind first last col).context.heap.initialized := by
  by_cases hz : s.nref = 0 <;> constructor <;>
    simp only [emitModel,emitFinal,hz,ite_true,ite_false,emitStores,tokenStore,storeToken,emittedToken,
      storedState,recordAccess,Surface.Context.set,State.markInitialized,tokenField,Ty.bytes,Width.bits,mem,init] <;> rfl

theorem emit_scope_state (data : EmitScopeData a entry s kind first last col) :
    (emitFinal entry a s kind first last col).context.read "s" =
      .ok (.record (stateFields {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)})) := by
  by_cases hz : s.nref = 0
  · simp only [emitFinal,hz,ite_true]
    simp [Surface.Context.set,Surface.Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simpa only [emitFinal,hz,ite_false,Nat.add_zero] using context_read_of_machine_read data.stateRead

theorem emit_state_inouts {ctx : Surface.Context} {irAfter : Config} (read : ctx.read "s" = .ok (.record (stateFields s)))
    (frame : irAfter.frame = entryFrame) (inputs : Inputs irAfter (s.values "s@989")) :
    InoutsAgree LaserFragment.fn_933 entryFrame irAfter.state ctx := by
  intro param member names equal name belongs
  simp only [LaserFragment.fn_933,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> cases equal
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at belongs
  rcases belongs with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · refine ⟨u64 s.ntok,?_,?_⟩
    · have root : (("s@989.ntok".splitOn "@").head?).getD "s@989.ntok" = "s" := by cbv
      have parts : "s@989.ntok".splitOn "." = ["s@989","ntok"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "ntok" >>= scalarValue) = .ok (u64 s.ntok)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.ntok", u64 s.ntok) (by simp [LexState.values])
  · refine ⟨u64 s.nref,?_,?_⟩
    · have root : (("s@989.nref".splitOn "@").head?).getD "s@989.nref" = "s" := by cbv
      have parts : "s@989.nref".splitOn "." = ["s@989","nref"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "nref" >>= scalarValue) = .ok (u64 s.nref)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.nref", u64 s.nref) (by simp [LexState.values])
  · refine ⟨u64 s.depth,?_,?_⟩
    · have root : (("s@989.depth".splitOn "@").head?).getD "s@989.depth" = "s" := by cbv
      have parts : "s@989.depth".splitOn "." = ["s@989","depth"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "depth" >>= scalarValue) = .ok (u64 s.depth)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.depth", u64 s.depth) (by simp [LexState.values])
  · refine ⟨u32 s.line,?_,?_⟩
    · have root : (("s@989.line".splitOn "@").head?).getD "s@989.line" = "s" := by cbv
      have parts : "s@989.line".splitOn "." = ["s@989","line"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "line" >>= scalarValue) = .ok (u32 s.line)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.line", u32 s.line) (by simp [LexState.values])
  · refine ⟨u64 s.base,?_,?_⟩
    · have root : (("s@989.base".splitOn "@").head?).getD "s@989.base" = "s" := by cbv
      have parts : "s@989.base".splitOn "." = ["s@989","base"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "base" >>= scalarValue) = .ok (u64 s.base)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.base", u64 s.base) (by simp [LexState.values])
  · refine ⟨u64 s.seen,?_,?_⟩
    · have root : (("s@989.seen".splitOn "@").head?).getD "s@989.seen" = "s" := by cbv
      have parts : "s@989.seen".splitOn "." = ["s@989","seen"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "seen" >>= scalarValue) = .ok (u64 s.seen)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.seen", u64 s.seen) (by simp [LexState.values])
  · refine ⟨u32 s.first,?_,?_⟩
    · have root : (("s@989.first".splitOn "@").head?).getD "s@989.first" = "s" := by cbv
      have parts : "s@989.first".splitOn "." = ["s@989","first"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "first" >>= scalarValue) = .ok (u32 s.first)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.first", u32 s.first) (by simp [LexState.values])
  · refine ⟨u32 s.second,?_,?_⟩
    · have root : (("s@989.second".splitOn "@").head?).getD "s@989.second" = "s" := by cbv
      have parts : "s@989.second".splitOn "." = ["s@989","second"] := by cbv
      simp only [scalarizedValue,root,parts]
      change (ctx.read "s" >>= fun v => getField v "second" >>= scalarValue) = .ok (u32 s.second)
      rw [read]
      rfl
    · rw [← frame]
      exact inputs ("s@989.second", u32 s.second) (by simp [LexState.values])

theorem emit_normal : Joint.Normal LaserFragment.fn_933 emit Joint.Entry.emit := by
  intro a c entry ready contract
  obtain ⟨s,kind,first,last,col,available,tokens,bounded,prefixTokens,credit,hk,hb,hf,hc,hcol,availableIf,
    inputs,tokRead,stateRead,kindRead,firstRead,lastRead,colRead,writable,mem,init⟩ := contract
  let data : EmitScopeData a entry s kind first last col :=
    ⟨tokRead,stateRead,kindRead,firstRead,lastRead,colRead,writable⟩
  obtain ⟨after,checked,hframe,memory,initialized,stateInputs⟩ := emit_joint a c s kind first last col available
    ready tokens bounded credit hk hb hf hc hcol availableIf inputs
  have hn : a.n ≤ 16777214 := tokens.1.1.1
  have hnref : s.nref < 2^64 := by have bound := bounded.2.1; omega
  have hsize : s.ntok+1 ≤ 9007199254740991 := by have bound := credit.1; omega
  have hindex : s.nref = 0 → s.ntok < a.tokenCapacity := by
    intro hz; have h := availableIf hz; have h0 := credit.1; have h1 := credit.2; omega
  obtain ⟨modelMem,modelInit⟩ := emit_scope_memory (a := a) (s := s) (kind := kind) (first := first) (last := last) (col := col) mem init
  refine ⟨[],after,.unit,emitFinal entry a s kind first last col,checked,hframe,checked_callers checked,
    emit_scope_path data hnref hsize hindex (token_nowrap tokens)
      ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2) (by omega) (by omega) (by omega),
    (fun _ => rfl),rfl,memory.trans modelMem,initialized.trans modelInit,
    emit_state_inouts (emit_scope_state data) hframe stateInputs⟩

theorem emit_trap : Joint.Trap LaserFragment.fn_933 emit Joint.Entry.emit := Joint.trap_of_normal emit_normal

#print axioms emit_packed_scope
#print axioms emit_data_store
#print axioms emit_increment_scope
#print axioms emit_scope_path
#print axioms emit_scope_memory
#print axioms emit_scope_state
#print axioms emit_state_inouts
#print axioms emit_normal
#print axioms emit_trap
end S6.Pilot
