import S6.Joint

-- @ref LLP 0002.003.001#8-the-s6-pilot — arbitrary source scopes retain descriptors and permissions through token stores.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem buffer_of_machine_read (read : machineRead ctx loans name = .ok (.buffer descriptor)) :
    ctx.buffer name = .ok descriptor := by
  simp [Surface.Context.buffer,context_read_of_machine_read read,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem full_token_address (a : EntryInput) (ctx : Surface.Context) (i : Nat)
    (field : String) (fld : Field) (buf : ctx.buffer "toks" = .ok (tokenBuffer a))
    (lookup : tokenLayout.fields.find? (·.name == field) = some fld)
    (hi : i < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) :
    address fullLayouts ctx "toks" i field true = .ok (tokenBuffer a,fld,tokenAddress a i fld.offset) := by
  have env : address fullLayouts ctx "toks" i field true = address layouts ctx "toks" i field true := by
    simp only [address,buf]
    rfl
  rw [env]
  exact token_address_surface a ctx i field fld buf lookup hi nowrap align

def tokenStore (scope : Scope) (a : EntryInput) (index : Nat) (field : String) (off : Nat)
    (value : BitVec 32) : Scope :=
  {scope with context := {scope.context with heap :=
    ({scope.context.heap with mem := (Value.bits .w32 value).write scope.context.heap.mem (tokenAddress a index off)}).markInitialized (tokenAddress a index off) 4}}

@[simp] theorem tokenStore_read :
    machineRead (tokenStore scope a index field off value).context
      (tokenStore scope a index field off value).loans name = machineRead scope.context scope.loans name := rfl

@[simp] theorem tokenStore_buffer :
    (tokenStore scope a index field off value).context.buffer name = scope.context.buffer name := rfl

theorem token_store_scope_path (scope : Scope) (a : EntryInput) (index : Nat)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32)
    (integer : ExprPath fullLayouts fullProgram indexExpr scope (Val.nat .size index) scope)
    (buf : scope.context.buffer "toks" = .ok (tokenBuffer a))
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsPath : ExprPath fullLayouts fullProgram rhs scope (.scalar .u32 (.bits .w32 value)) scope)
    (rest : BodyPath fullLayouts fullProgram ss (tokenStore scope a index field off value) flow final) :
    BodyPath fullLayouts fullProgram (.set (.element "toks" indexExpr field) rhs :: ss) scope flow final := by
  apply BodyPath.setElement integer (nat_value .size index (by change index < 2^64; omega))
    (full_token_address a scope.context index field _ buf lookup hi nowrap align) rhsPath
    (by rfl) rest

#print axioms buffer_of_machine_read
#print axioms full_token_address
#print axioms tokenStore_read
#print axioms tokenStore_buffer
#print axioms token_store_scope_path
end S6.Pilot
