import S4Shape.Callee.MemorySteps

-- @ref LLP 0002.003#118-s4-the-route — execute the unchanged memory opcodes, rather than assume a target transition.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (exprBuffers DeclaredBuffer)
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P} {b : Buffer}

theorem sync_load (interface : SameInterface q) (regions : PublicRegionFor i b.region b.role)
    (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.load name buffer expr field check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.load name buffer expr field check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer)
    (expression : ∀ name ∈ exprBuffers expr, DeclaredBuffer fn name)
    (address : accessAddress lexerS3 c.frame c.state buffer expr field false = .ok (b,fld,addr,true))
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,false,addr,fld.ty.bytes,check.site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (binding : c.frame.binding name = .ok localBinding)
    (typed : localBinding.decl.ty.accepts (fld.ty.read c.state.mem addr) = true)
    (allowedName : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have addressV := pair.accessAddress interface declared expression allowed role image address
  have values := read_equal_of_public pair.memory fld.ty addr
    (fun j bound => public_access_byte allowed role image j bound)
  obtain ⟨other,bindingV,decl⟩ := pair.binding_match binding
  have first : step lexerS3 c = .next {c with
      state := recordAccess (c.state.setCell localBinding.cell (fld.ty.read c.state.mem addr)) b fld addr false check.site,todo := active ++ i.frozen.todo} := by
    simp only [step,perform,performStmt,todoF,address,Frame.write,binding,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false,ite_true]
  have second : step q d = .next {d with
      state := recordAccess (d.state.setCell other.cell (fld.ty.read c.state.mem addr)) b fld addr false check.site,todo := active ++ i.variant.todo} := by
    simp only [step,perform,performStmt,todoV,addressV,Frame.write,bindingV,decl,← values,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false,ite_true]
  obtain ⟨u,prefix_,related⟩ := sync_read_step regions pair active nonempty supported
    binding bindingV allowedName fld addr _ check.site allowed role image first second
  exact ⟨_,u,first,prefix_,related⟩

theorem sync_store (interface : SameInterface q) (regions : PublicRegionFor i b.region b.role)
    (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.store buffer expr field valueExpr check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.store buffer expr field valueExpr check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer)
    (expression : ∀ name ∈ exprBuffers expr, DeclaredBuffer fn name)
    (valueSupport : ∀ name ∈ exprBuffers valueExpr, DeclaredBuffer fn name)
    (address : accessAddress lexerS3 c.frame c.state buffer expr field true = .ok (b,fld,addr,true))
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,true,addr,fld.ty.bytes,check.site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (valueEval : eval c.frame c.state valueExpr = .ok value) (typed : fld.ty.accepts value = true)
    (covered : ∀ j, j < fld.ty.bytes → writes i.af i.frozen (addr + BitVec.ofNat 64 j)) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have addressV := pair.accessAddress interface declared expression allowed role image address
  have valueV := (pair.expression valueExpr valueSupport).symm.trans valueEval
  have first : step lexerS3 c = .next {c with state := storedState c.state b fld addr value check.site,todo := active ++ i.frozen.todo} := by
    simp only [step,perform,performStmt,todoF,address,valueEval,typed,storedState,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
  have second : step q d = .next {d with state := storedState d.state b fld addr value check.site,todo := active ++ i.variant.todo} := by
    simp only [step,perform,performStmt,todoV,addressV,valueV,typed,storedState,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
  obtain ⟨u,prefix_,related⟩ := sync_store_step regions pair active nonempty supported
    fld addr value check.site typed covered allowed role image first second
  exact ⟨_,u,first,prefix_,related⟩

theorem sync_loadLane (interface : SameInterface q) (regions : PublicRegionFor i b.region b.role)
    (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.loadLane name buffer expr check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.loadLane name buffer expr check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer)
    (expression : ∀ name ∈ exprBuffers expr, DeclaredBuffer fn name)
    (address : laneAddress lexerS3 c.frame c.state buffer expr false = .ok (b,addr,true))
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,false,addr,16,check.site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (binding : c.frame.binding name = .ok localBinding)
    (typed : localBinding.decl.ty.accepts (.lane128 (c.state.mem.readLE addr 16)) = true)
    (allowedName : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have addressV := pair.laneAddress interface declared expression allowed role image address
  have values := read_equal_of_public pair.memory Ty.lane128 addr
    (fun j bound => public_access_byte allowed role image j bound)
  obtain ⟨other,bindingV,decl⟩ := pair.binding_match binding
  have first : step lexerS3 c = .next {c with
      state := recordAccess (c.state.setCell localBinding.cell (.lane128 (c.state.mem.readLE addr 16)))
        b ⟨"$lane",0,.lane128⟩ addr false check.site,todo := active ++ i.frozen.todo} := by
    simp only [step,perform,performStmt,todoF,address,Frame.write,binding,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false,ite_true]
  have second : step q d = .next {d with
      state := recordAccess (d.state.setCell other.cell (.lane128 (c.state.mem.readLE addr 16)))
        b ⟨"$lane",0,.lane128⟩ addr false check.site,todo := active ++ i.variant.todo} := by
    change Ty.lane128.read c.state.mem addr = Ty.lane128.read d.state.mem addr at values
    simp only [Ty.read] at values
    simp only [step,perform,performStmt,todoV,addressV,Frame.write,bindingV,decl,← values,typed,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false,ite_true]
  obtain ⟨u,prefix_,related⟩ := sync_read_step regions pair active nonempty supported binding bindingV
    allowedName ⟨"$lane",0,.lane128⟩ addr _ check.site allowed role image first second
  exact ⟨_,u,first,prefix_,related⟩

theorem sync_storeLane (interface : SameInterface q) (regions : PublicRegionFor i b.region b.role)
    (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.storeLane buffer expr valueExpr check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.storeLane buffer expr valueExpr check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer)
    (expression : ∀ name ∈ exprBuffers expr, DeclaredBuffer fn name)
    (valueSupport : ∀ name ∈ exprBuffers valueExpr, DeclaredBuffer fn name)
    (address : laneAddress lexerS3 c.frame c.state buffer expr true = .ok (b,addr,true))
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨b.region,b.role,true,addr,16,check.site⟩)
    (role : b.role ≠ .frames) (image : b.region ≠ "$image")
    (valueEval : eval c.frame c.state valueExpr = .ok value) (typed : Ty.lane128.accepts value = true)
    (covered : ∀ j, j < 16 → writes i.af i.frozen (addr + BitVec.ofNat 64 j)) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have addressV := pair.laneAddress interface declared expression allowed role image address
  have valueV := (pair.expression valueExpr valueSupport).symm.trans valueEval
  have first : step lexerS3 c = .next {c with
      state := storedState c.state b ⟨"$lane",0,.lane128⟩ addr value check.site,todo := active ++ i.frozen.todo} := by
    simp only [step,perform,performStmt,todoF,address,valueEval,typed,storedState,Ty.bytes,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
  have second : step q d = .next {d with
      state := storedState d.state b ⟨"$lane",0,.lane128⟩ addr value check.site,todo := active ++ i.variant.todo} := by
    simp only [step,perform,performStmt,todoV,addressV,valueV,typed,storedState,Ty.bytes,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
  obtain ⟨u,prefix_,related⟩ := sync_store_step regions pair active nonempty supported
    ⟨"$lane",0,.lane128⟩ addr value check.site typed covered allowed role image first second
  exact ⟨_,u,first,prefix_,related⟩

#print axioms sync_load
#print axioms sync_store
#print axioms sync_loadLane
#print axioms sync_storeLane
end S4Shape.Callee
