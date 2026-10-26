import S4Shape.Callee.Memory
import S4Shape.Callee.SyncSteps

-- @ref LLP 0002.003#118-s4-the-route — replay the actual checked address, including initialized-read tests.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P} {buffer : Name}

theorem accessAddress_replay
    (layouts : p.layouts = q.layouts)
    (buffers : f.buffer buffer = g.buffer buffer)
    (index : eval f s expr = eval g t expr)
    (initialized : initializedRange s addr fld.ty.bytes = initializedRange t addr fld.ty.bytes)
    (address : accessAddress p f s buffer expr field write = .ok (b,fld,addr,ok)) :
    accessAddress q g t buffer expr field write = .ok (b,fld,addr,ok) := by
  unfold accessAddress at address ⊢
  obtain ⟨actual,hb,address⟩ := bind_ok.mp address
  rw [← buffers,hb]
  simp only [Bind.bind,Except.bind]
  obtain ⟨layout,hl,address⟩ := bind_ok.mp address
  have hlq : q.layout actual.layout = .ok layout := by
    simpa only [Program.layout,← layouts] using hl
  rw [hlq]
  simp only [Bind.bind,Except.bind]
  by_cases invalid : (!layout.valid) = true
  · simp only [invalid,ite_true] at address
    cases address
  · simp only [invalid,Bool.false_eq_true,ite_false] at address ⊢
    obtain ⟨actualField,hf,address⟩ := bind_ok.mp address
    rw [hf]
    simp only [Bind.bind,Except.bind]
    obtain ⟨value,hv,address⟩ := bind_ok.mp address
    rw [← index,hv]
    simp only [Bind.bind,Except.bind]
    obtain ⟨offset,hi,address⟩ := bind_ok.mp address
    rw [hi]
    simp only [Bind.bind,Except.bind]
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at address
    obtain ⟨rfl,rfl,rfl,rfl⟩ := address
    simp only [initialized,Pure.pure,Except.pure]

theorem laneAddress_replay
    (layouts : p.layouts = q.layouts)
    (buffers : f.buffer buffer = g.buffer buffer)
    (index : eval f s expr = eval g t expr)
    (initialized : initializedRange s addr 16 = initializedRange t addr 16)
    (address : laneAddress p f s buffer expr write = .ok (b,addr,ok)) :
    laneAddress q g t buffer expr write = .ok (b,addr,ok) := by
  unfold laneAddress at address ⊢
  obtain ⟨actual,hb,address⟩ := bind_ok.mp address
  rw [← buffers,hb]
  simp only [Bind.bind,Except.bind]
  obtain ⟨layout,hl,address⟩ := bind_ok.mp address
  have hlq : q.layout actual.layout = .ok layout := by
    simpa only [Program.layout,← layouts] using hl
  rw [hlq]
  simp only [Bind.bind,Except.bind]
  by_cases invalid : (!layout.valid) = true
  · simp only [invalid,ite_true] at address
    cases address
  · simp only [invalid,Bool.false_eq_true,ite_false] at address ⊢
    obtain ⟨value,hv,address⟩ := bind_ok.mp address
    rw [← index,hv]
    simp only [Bind.bind,Except.bind]
    obtain ⟨offset,hi,address⟩ := bind_ok.mp address
    rw [hi]
    simp only [Bind.bind,Except.bind]
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at address
    obtain ⟨rfl,rfl,rfl⟩ := address
    simp only [initialized,Pure.pure,Except.pure]

theorem Sync.expression (pair : Sync writes mutable i c d) (expr : Expr)
    (supported : ∀ buffer ∈ V2.ScanValues.exprBuffers expr,
      V2.ScanValues.DeclaredBuffer fn buffer) :
    eval c.frame c.state expr = eval d.frame d.state expr := by
  apply eval_supported_congr _ _ _ _ pair.reads
  intro buffer member
  have equal := entry_declared_lengths i.entries buffer (supported buffer member)
  simpa only [eval,pair.frozenEffect.1,pair.variantEffect.1] using equal

theorem Sync.bufferEqual (pair : Sync writes mutable i c d)
    (declared : V2.ScanValues.DeclaredBuffer fn buffer) :
    c.frame.buffer buffer = d.frame.buffer buffer := by
  rw [pair.frozenEffect.1,pair.variantEffect.1]
  exact V2.ScanValues.entry_buffer_equal i.entries declared

theorem Sync.accessAddress (interface : SameInterface q)
    (pair : Sync writes mutable i c d)
    (declared : V2.ScanValues.DeclaredBuffer fn buffer)
    (supported : ∀ name ∈ V2.ScanValues.exprBuffers expr,
      V2.ScanValues.DeclaredBuffer fn name)
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,write,addr,fld.ty.bytes,site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (address : accessAddress lexerS3 c.frame c.state buffer expr field write = .ok (b,fld,addr,ok)) :
    accessAddress q d.frame d.state buffer expr field write = .ok (b,fld,addr,ok) := by
  apply accessAddress_replay interface.layouts.symm (pair.bufferEqual declared)
    (pair.expression expr supported) _ address
  exact initializedRange_equal_of_public pair.memory addr fld.ty.bytes
    (fun j bound => public_access_byte allowed role image j bound)

theorem Sync.laneAddress (interface : SameInterface q)
    (pair : Sync writes mutable i c d)
    (declared : V2.ScanValues.DeclaredBuffer fn buffer)
    (supported : ∀ name ∈ V2.ScanValues.exprBuffers expr,
      V2.ScanValues.DeclaredBuffer fn name)
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,write,addr,16,site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (address : laneAddress lexerS3 c.frame c.state buffer expr write = .ok (b,addr,ok)) :
    laneAddress q d.frame d.state buffer expr write = .ok (b,addr,ok) := by
  apply laneAddress_replay interface.layouts.symm (pair.bufferEqual declared)
    (pair.expression expr supported) _ address
  exact initializedRange_equal_of_public pair.memory addr 16
    (fun j bound => public_access_byte allowed role image j bound)

#print axioms accessAddress_replay
#print axioms laneAddress_replay
#print axioms Sync.accessAddress
#print axioms Sync.laneAddress
end S4Shape.Callee
