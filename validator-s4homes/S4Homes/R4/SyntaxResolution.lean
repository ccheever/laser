import S4Homes.R4.SyntaxCompiler
import S4Homes.R4.SyntaxFunction
import Std.Data.TreeMap.Raw.Lemmas
import Std.Data.TreeMap.Raw.WF

/-!
[inferred] S3 label/size reasoning transported to the actual allocator item
type. All inputs are successful static builder and resolver computations.
-- @ref LLP 0002.003#118-s4-the-route — resolve the shorter prologue's body boundary.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false

theorem gatherLabels_append (head tail : List Item) (pc : Nat) (labels : Labels) :
    gatherLabels (head++tail) pc labels = (do
      let (next,finish) ← gatherLabels head pc labels
      gatherLabels tail finish next) := by
  induction head generalizing pc labels with
  | nil => rfl
  | cons item head ih =>
    cases item <;> simp only [List.cons_append, gatherLabels]
    all_goals split <;> simp_all [bind, Except.bind]

theorem gatherLabels_append_ok {head : List Item} {pc : Nat} {labels : Labels}
    {next : Labels × Nat} (h : gatherLabels head pc labels = .ok next) (tail : List Item) :
    gatherLabels (head++tail) pc labels = gatherLabels tail next.2 next.1 := by
  rw [gatherLabels_append, h]
  rfl

theorem resolveItems_append (code all : Labels) (head tail : List Item) (pc : Nat) :
    resolveItems code all (head++tail) pc = (do
      let a ← resolveItems code all head pc
      let b ← resolveItems code all tail (pc+itemBytes head)
      return a++b) := by
  induction head generalizing pc with
  | nil =>
    cases h : resolveItems code all tail pc <;>
      simp [resolveItems, itemBytes, h, bind, Except.bind, pure, Except.pure]
  | cons item head ih =>
    cases item with
    | label name =>
      simpa [resolveItems, resolveItem, itemBytes, bind, Except.bind, pure, Except.pure] using ih pc
    | instruction instruction =>
      cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]
    | branch link target | branchCond cond target | compareBranch width nz reg target =>
      cases hr : relativeLabel code pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]
    | adr reg target =>
      cases hr : relativeLabel all pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, Nat.add_assoc, Nat.add_comm 4,
          bind, Except.bind, pure, Except.pure]

theorem resolveItems_append_ok {code all : Labels} {head : List Item} {pc : Nat}
    {instructions : List Arm64.Instr} (h : resolveItems code all head pc = .ok instructions)
    (tail : List Item) :
    resolveItems code all (head++tail) pc = (do
      let rest ← resolveItems code all tail (pc+itemBytes head)
      return instructions++rest) := by
  rw [resolveItems_append, h]
  rfl

theorem gather_properties (items : List Item) (pc : Nat) (labels output : Labels) (finish : Nat)
    (hw : labels.WF) (h : gatherLabels items pc labels = .ok (output,finish)) :
    output.WF ∧ finish = pc+itemBytes items ∧
      ∀ name off, labels.get? name = some off → output.get? name = some off := by
  induction items generalizing pc labels with
  | nil =>
    have he : (labels,pc) = (output,finish) := Except.ok.inj h
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj he
    exact ⟨hw,rfl,fun _ _ h => h⟩
  | cons item items ih =>
    cases item with
    | label label =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      next hn =>
        obtain ⟨hwo, hfinish, hp⟩ := ih pc (labels.insert label pc) hw.insert h
        refine ⟨hwo, hfinish, ?_⟩
        intro name off hget
        apply hp
        have hne : label ≠ name := by
          intro he
          subst label
          have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hw (a := name)
          change labels.contains name = (labels.get? name).isSome at hc
          rw [hget] at hc
          exact hn hc
        change (labels.insert label pc)[name]? = some off
        rw [Std.TreeMap.Raw.getElem?_insert hw]
        have hcmp : Ord.compare label name ≠ .eq := fun h => hne (Std.compare_eq_eq_iff_eq.mp h)
        rw [if_neg hcmp]
        exact hget
    | _ =>
      simp only [gatherLabels] at h
      split at h
      next =>
        obtain ⟨hwo, hfinish, hp⟩ := ih (pc+4) labels hw h
        exact ⟨hwo, by simp only [itemBytes]; omega, hp⟩
      next => contradiction

theorem gather_label_offset (prefix_ suffix_ : List Item) (pc : Nat) (labels output : Labels)
    (name : Label) (finish : Nat) (hw : labels.WF)
    (h : gatherLabels (prefix_ ++ .label name :: suffix_) pc labels = .ok (output,finish)) :
    labelOffset output name = .ok (pc+itemBytes prefix_) := by
  rw [gatherLabels_append] at h
  cases hp : gatherLabels prefix_ pc labels with
  | error e => simp [hp, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨middle,position⟩
    have hg := gather_properties prefix_ pc labels middle position hw hp
    simp only [hp, bind, Except.bind, gatherLabels] at h
    split at h
    · contradiction
    next =>
      have htail := gather_properties suffix_ position (middle.insert name position)
        output finish hg.1.insert h
      have hget : output.get? name = some position := by
        apply htail.2.2
        exact Std.TreeMap.Raw.getElem?_insert_self hg.1
      simpa only [labelOffset, hget, requireSome, hg.2.1] using (rfl :
        Except.ok (pc+itemBytes prefix_) = Except.ok (pc+itemBytes prefix_))

theorem resolve_instructionItems (code all : FragmentV1Alloc.Labels)
    (instructions : List Arm64.Instr) (pc : Nat) :
    FragmentV1Alloc.resolveItems code all (instructions.map Encode.Item.instruction) pc = .ok instructions := by
  induction instructions generalizing pc with
  | nil => rfl
  | cons i instructions ih =>
    simp [FragmentV1Alloc.resolveItems, FragmentV1Alloc.resolveItem, ih, bind, Except.bind, pure, Except.pure]

theorem itemBytes_instructionItems (instructions : List Arm64.Instr) :
    FragmentV1Alloc.itemBytes (instructions.map Encode.Item.instruction) = 4*instructions.length := by
  induction instructions with
  | nil => rfl
  | cons i instructions ih => simp [FragmentV1Alloc.itemBytes, ih, Nat.mul_add, Nat.add_comm]

theorem resolve_instruction_prefix (code all : FragmentV1Alloc.Labels)
    (prefix_ : List Arm64.Instr) (tail : List Encode.Item) (pc : Nat)
    (output : List Arm64.Instr)
    (h : FragmentV1Alloc.resolveItems code all
      (prefix_.map Encode.Item.instruction ++ tail) pc = .ok output) :
    ∃ suffix_, FragmentV1Alloc.resolveItems code all tail (pc+4*prefix_.length) = .ok suffix_ ∧
      output = prefix_++suffix_ := by
  rw [FragmentV1Alloc.resolveItems_append_ok (resolve_instructionItems code all prefix_ pc) tail,
    itemBytes_instructionItems] at h
  cases ht : FragmentV1Alloc.resolveItems code all tail (pc+4*prefix_.length) with
  | error e => simp [ht, bind, Except.bind] at h
  | ok suffix_ =>
    refine ⟨suffix_, rfl, ?_⟩
    symm
    simpa [ht, bind, Except.bind, pure, Except.pure] using h

theorem itemBytes_append (xs ys : List Item) : itemBytes (xs++ys) = itemBytes xs+itemBytes ys := by
  induction xs with
  | nil => simp [itemBytes]
  | cons item xs ih => cases item <;> simp [itemBytes,ih,Nat.add_assoc]

theorem itemBytes_aligned (items : List Item) : itemBytes items % 4 = 0 := by
  induction items with
  | nil => rfl
  | cons item items ih => cases item <;> simp [itemBytes,Nat.add_mod,ih]

theorem resolveItem_size (code all : Labels) (item : Item) (pc : Nat)
    (value : Option Arm64.Instr) (items : List Item)
    (h : resolveItem code all pc item = .ok value) :
    itemBytes (item::items) = (if value.isSome then 4 else 0)+itemBytes items := by
  cases item with
  | label name => cases (Except.ok.inj h); simp [itemBytes]
  | instruction i => cases (Except.ok.inj h); rfl
  | branch link target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.branch link off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | branchCond cond target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.branchCond cond off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | compareBranch width nz reg target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.compareBranch width nz reg off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | adr reg target =>
    cases hr : relativeLabel all pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.adr false reg off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl

theorem resolveItems_size (code all : Labels) (items : List Item) (pc : Nat)
    (instructions : List Arm64.Instr) (h : resolveItems code all items pc = .ok instructions) :
    itemBytes items = 4*instructions.length := by
  induction items generalizing pc instructions with
  | nil =>
    have he : instructions = [] := (Except.ok.inj h).symm
    subst instructions
    rfl
  | cons item items ih =>
    rw [resolveItems] at h
    cases hi : resolveItem code all pc item with
    | error e => simp [hi,bind,Except.bind] at h
    | ok value =>
      have hs := resolveItem_size code all item pc value items hi
      cases value with
      | none =>
        simp only [hi,bind,Except.bind] at h
        simp only [Option.isSome_none,Bool.false_eq_true,ite_false,Nat.zero_add] at hs
        exact hs.trans (ih pc instructions h)
      | some i =>
        cases ht : resolveItems code all items (pc+4) with
        | error e => simp [hi,ht,bind,Except.bind] at h
        | ok rest =>
          have he : i::rest = instructions := by simpa [hi,ht,bind,Except.bind,pure,Except.pure] using h
          subst instructions
          simp only [Option.isSome_some,ite_true] at hs
          rw [hs,ih (pc+4) rest ht]
          simp [Nat.mul_add,Nat.add_comm]

private theorem label_zero : "L"++toString (0 : Nat) = "L0" := by decide +kernel
private theorem label_one : "L"++toString (1 : Nat) = "L1" := by decide +kernel

def rootNode (ctx : Context) : SymbolicNode :=
  ⟨ctx.fn.name,[],.statement ctx.fn.body,"L0","L1",returnLabel ctx.fn.name,
    returnLabel ctx.fn.name,returnLabel ctx.fn.name⟩

theorem prepared_root_parts (ctx : Context) (code : List Arm64.Instr) (output : BuildState)
    (h : Extends (markedStatement ctx [] (rootExits ctx.fn.name) ctx.fn.body
      {items := code.reverse.map Item.instruction ++ [.label (functionLabel ctx.fn.name)]}) output) :
    (∃ rest, output.items.reverse = [.label (functionLabel ctx.fn.name)] ++
      code.map Item.instruction ++ .label "L0" :: rest) ∧ rootNode ctx ∈ output.nodes := by
  constructor
  · obtain ⟨items,he⟩ := h.items
    refine ⟨items.reverse, ?_⟩
    rw [← he]
    simp only [markedStatement, List.reverse_append, List.reverse_cons, ← List.map_reverse,
      List.reverse_reverse, List.reverse_singleton, List.reverse_nil, List.nil_append,
      List.append_assoc, label_zero]
    rfl
  · obtain ⟨nodes,he⟩ := h.nodes
    rw [← he]
    exact List.mem_append_right nodes (by simp only [markedStatement,rootNode,rootExits,label_zero,label_one,List.mem_cons,List.not_mem_nil,or_false]; rfl)

theorem resolveNode_properties (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (h : resolveNode labels source = .ok node) :
    node.function = source.function ∧ node.path = source.path ∧ node.source = source.source ∧
      ∃ start, labelOffset labels source.startLabel = .ok start ∧ node.code.startByte = start := by
  unfold resolveNode at h
  cases hs : labelOffset labels source.startLabel with
  | error e => simp [hs,bind,Except.bind] at h
  | ok start =>
    simp only [hs,bind,Except.bind] at h
    repeat' (split at h <;> try { simp only [bind,Except.bind,pure,Except.pure] at h } <;> try { contradiction })
    all_goals
      have he := Except.ok.inj h
      subst node
      exact ⟨rfl,rfl,rfl,start,rfl,rfl⟩

structure ResolvedSyntax (p : Program) (candidate : AllocationCandidate) (image : Image) where
  symbolic : BuildState
  lowered : S4Homes.lowerProgram nozeroWide p candidate = .ok symbolic
  labels : Labels
  finish : Nat
  all : Labels
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels,finish)
  pooled : withPools labels image.poolOffsets = .ok all
  instructions : resolveItems labels all symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls
  entry : image.entryOffset = 0

theorem compiled_resolution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    Nonempty (ResolvedSyntax p candidate image) := by
  obtain ⟨symbolic,resolved,lowered,resolution,entry,instructions,nodes,calls,pools,hp,offsets⟩ :=
    compiled_parts p candidate image compiled
  unfold resolveSymbolic at resolution
  obtain ⟨⟨labels,finish⟩,gathered,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualPools,placed,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨all,pooled,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualInstructions,ins,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualNodes,ns,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualCalls,cs,resolution⟩ := bind_ok _ _ _ resolution
  have same := Except.ok.inj resolution
  subst resolved
  dsimp only at instructions nodes calls hp
  have extent : finish = 4*actualInstructions.length := by
    have total := (gather_properties symbolic.items 0 {} labels finish Std.TreeMap.Raw.WF.empty gathered).2.1
    rw [Nat.zero_add,resolveItems_size labels all symbolic.items 0 actualInstructions ins] at total
    exact total
  rw [extent] at placed
  have samePools : actualPools = pools := Except.ok.inj (placed.symm.trans hp)
  subst actualPools
  refine ⟨⟨symbolic,lowered,labels,finish,all,gathered,?_,?_,?_,?_,entry⟩⟩
  · simpa only [offsets] using pooled
  · simpa only [instructions] using ins
  · simpa only [nodes] using ns
  · simpa only [calls] using cs

theorem resolved_entry_prefix (ctx : S4Homes.Context) (p : Program) (candidate : AllocationCandidate)
    (image : Image) (resolvedSyntax : ResolvedSyntax p candidate image) (code : List Arm64.Instr)
    (hitems : ∃ rest, resolvedSyntax.symbolic.items = [.label (functionLabel ctx.fn.name)] ++
      code.map Item.instruction ++ .label "L0" :: rest)
    (hnode : rootNode ctx ∈ resolvedSyntax.symbolic.nodes) :
    ∃ rest node, image.intentions = code++rest ∧ node ∈ image.nodes ∧
      node.function = ctx.fn.name ∧ node.path = [] ∧ node.source = .statement ctx.fn.body ∧
      node.code.startByte = 4*code.length := by
  obtain ⟨rest,hitems⟩ := hitems
  have hg := resolvedSyntax.gathered
  have hi := resolvedSyntax.instructions
  have hlabel : labelOffset resolvedSyntax.labels "L0" = .ok (4*code.length) := by
    rw [hitems] at hg
    have hl := gather_label_offset ([.label (functionLabel ctx.fn.name)] ++ code.map Item.instruction)
      rest 0 {} resolvedSyntax.labels "L0" resolvedSyntax.finish Std.TreeMap.Raw.WF.empty hg
    simpa only [List.singleton_append,itemBytes,itemBytes_instructionItems,Nat.zero_add] using hl
  rw [hitems] at hi
  simp only [List.singleton_append, resolveItems, resolveItem, bind, Except.bind] at hi
  obtain ⟨instructions,_,hprefix⟩ := resolve_instruction_prefix resolvedSyntax.labels resolvedSyntax.all code (.label "L0"::rest) 0 _ hi
  obtain ⟨node,hm,hr⟩ := Simulation.Boundary.mapM_source_member _ _ _ resolvedSyntax.nodes _ hnode
  obtain ⟨hf,hpath,hsource,start,hs,hstart⟩ := resolveNode_properties resolvedSyntax.labels (rootNode ctx) node hr
  have he : start = 4*code.length := Except.ok.inj (hs.symm.trans hlabel)
  exact ⟨instructions,node,hprefix,hm,hf,hpath,hsource,hstart.trans he⟩

#print axioms compiled_resolution
#print axioms resolved_entry_prefix
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
