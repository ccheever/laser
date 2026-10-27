import S6.Helpers.TemplateCalls

-- @ref LLP 0002.003.001#8-the-s6-pilot — token reads in the full layout environment.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
theorem token_start_surface (a : EntryInput) (ctx : Surface.Context) (i : Nat)
    (buf : ctx.buffer "toks" = .ok (tokenBuffer a)) (hi : i < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (initialized : ∀ off, off < 16 → ctx.heap.initialized (a.tokens+BitVec.ofNat 64 (16*i+off)) = true) :
    address layouts ctx "toks" i "start" false =
      .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0) := by
  have ix : i < 2^64 := by omega
  have range : initializedRange ctx.heap (tokenAddress a i 0) 4 = true := by
    apply List.all_eq_true.mpr
    intro j hj
    have he : tokenAddress a i 0+BitVec.ofNat 64 j = a.tokens+BitVec.ofNat 64 (16*i+j) := by
      rw [token_address_base]
      simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [he]
    exact initialized j (by have := List.mem_range.mp hj; omega)
  have bound : a.tokens.toNat+i*16+4 ≤ 2^64 := by omega
  simp only [address,buf,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have layout : (memoryProgram layouts).layout "Token" = .ok tokenLayout := rfl
  have fbuf : (Frame.mk "" [] [{tokenBuffer a with name := "toks"}] []).buffer "toks" = .ok (tokenBuffer a) := rfl
  unfold accessAddress
  rw [fbuf]
  simp only [Bind.bind,Except.bind]
  rw [show (tokenBuffer a).layout = "Token" from rfl,layout]
  simp only [show tokenLayout.valid = true from rfl,
    Bool.not_true,Bool.false_eq_true,↓reduceIte,
    show tokenLayout.fields.find? (·.name == "start") = some (tokenField "start" 0) from rfl,
    Option.toExcept,Validator.Showcase.FragmentV1.eval,Value.asNat,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt ix,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  have rg : initializedRange ctx.heap (BitVec.ofNat 64 (a.tokens.toNat+i*16)) 4 = true := by
    simpa only [tokenAddress,Nat.add_zero] using range
  simp [tokenLayout,tokenField,tokenBuffer,Ty.bytes,Width.bits,Nat.add_zero,
    hi,nowrap,align,bound,rg,decide_true,Bool.true_and,beq_self_eq_true,tokenAddress,↓reduceIte]


#print axioms token_start_surface
end S6.Pilot.ScopeTemplate
