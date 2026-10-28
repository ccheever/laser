import SInline.Ident.ReadExec
import SInline.ControlEmbed

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — one read/lookahead alpha rule serves the identifier loop at every iteration.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

theorem read_alpha (names : Name → Name) (locals targetLocals : List Local)
    (readonly targetReadonly : List Name) (a : EntryInput) (m : Mem)
    (arg dst : Name) (site : Site) (fetch : Fetch)
    (injective : Function.Injective names)
    (declarations : ∀ n d, locals.find? (·.name == n) = some d →
      ∃ e, targetLocals.find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly)
    (s t : Hoare.Symbolic.Env) (paired : Alpha.EnvRelation names s t)
    (run : Primitive.rangeReadAtom locals readonly a m arg dst site fetch s stmt = .ok (s',out)) :
    ∃ t', Primitive.rangeReadAtom targetLocals targetReadonly a m (names arg) (names dst) site fetch t
        (Alpha.statement names id stmt) = .ok (t',out) ∧ Alpha.EnvRelation names s' t' := by
  classical
  unfold Primitive.rangeReadAtom at run
  split at run
  next equal =>
    subst stmt
    obtain ⟨v,read,step1⟩ := bind_ok.mp run
    cases v with
    | bits width i =>
      cases width <;> try contradiction
      obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
      have declared : locals.find? (·.name == dst) = some decl := by
        cases h : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
      obtain ⟨targetDecl,targetFound,ty⟩ := declarations dst decl declared
      by_cases protected_ : dst ∈ readonly
      · simp only [protected_,↓reduceIte] at step2; contradiction
      · by_cases typed : decl.ty = .int .w8 .unsigned .machine
        · simp only [protected_,typed,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at step2
          rcases step2 with ⟨rfl,rfl⟩
          refine ⟨(names dst,Showcase.FragmentV1.Lexer.u8
            (if Primitive.nextIndex i < a.n+64 then Showcase.FragmentV1.Lexer.byteAt a m (Primitive.nextIndex i) else 0))::t,?_,paired.cons injective⟩
          simp only [Primitive.rangeReadAtom,Alpha.statement,_root_.mapStmt,Alpha.expr,
            List.map_cons,List.map_nil,id_eq,↓reduceIte,paired arg _ read,targetFound,Option.toExcept,
            writable dst protected_,ty,typed,Bind.bind,Except.bind]
          rfl
        · simp only [protected_,typed,↓reduceIte] at step2; contradiction
    | _ => contradiction
  next different =>
    cases stmt with
    | load loadDst buffer index field check =>
      obtain ⟨vi,value,step1⟩ := bind_ok.mp run
      obtain ⟨i,natural,step2⟩ := bind_ok.mp step1
      obtain ⟨v,fetched,step3⟩ := bind_ok.mp step2
      obtain ⟨decl,found,step4⟩ := bind_ok.mp step3
      have declared : locals.find? (·.name == loadDst) = some decl := by
        cases h : locals.find? (·.name == loadDst) <;> simp_all [Option.toExcept]
      obtain ⟨targetDecl,targetFound,ty⟩ := declarations loadDst decl declared
      by_cases protected_ : loadDst ∈ readonly
      · simp only [protected_,↓reduceIte] at step4; contradiction
      · by_cases typed : decl.ty.accepts v = true
        · simp only [protected_,typed,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at step4
          rcases step4 with ⟨rfl,rfl⟩
          have targetValue := Alpha.symbolic_eval (buffers := id) paired (fun _ => Sound.refl _) index vi value
          refine ⟨(names loadDst,v)::t,?_,paired.cons injective⟩
          simp only [Primitive.rangeReadAtom,Alpha.statement,_root_.mapStmt,id_eq,
            Stmt.noConfusion,↓reduceIte,controlReadAtom,targetValue,natural,fetched,targetFound,
            Option.toExcept,writable loadDst protected_,ty,typed,Bind.bind,Except.bind]
          rfl
        · simp only [protected_,typed,↓reduceIte] at step4; contradiction
    | _ => contradiction

#print axioms read_alpha

theorem lifted_read_alpha (names : Name → Name) (locals targetLocals : List Local)
    (readonly targetReadonly : List Name) (a : EntryInput) (m : Mem)
    (arg dst : Name) (site : Site) (fetch : Fetch)
    (injective : Function.Injective names)
    (declarations : ∀ n d, locals.find? (·.name == n) = some d →
      ∃ e, targetLocals.find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly)
    (s t : Hoare.Symbolic.Env × Unit) (paired : Alpha.TrackedRelation names Eq s t)
    (run : ControlEmbed.lift (Primitive.rangeReadAtom locals readonly a m arg dst site fetch) s stmt = .ok (s',out)) :
    ∃ t', ControlEmbed.lift (Primitive.rangeReadAtom targetLocals targetReadonly a m (names arg) (names dst) site fetch) t
        (Alpha.statement names id stmt) = .ok (t',out) ∧ Alpha.TrackedRelation names Eq s' t' := by
  rcases s with ⟨s,⟨⟩⟩
  rcases t with ⟨t,⟨⟩⟩
  obtain ⟨⟨env,flow⟩,executed,equal⟩ := bind_ok.mp run
  clear run
  cases equal
  obtain ⟨target,run',related⟩ := read_alpha names locals targetLocals readonly targetReadonly a m arg dst site fetch
    injective declarations writable s t paired.1 executed
  exact ⟨(target,()),by simp only [ControlEmbed.lift,run',Bind.bind,Except.bind]; rfl,related,rfl⟩

end SInline.Ident
