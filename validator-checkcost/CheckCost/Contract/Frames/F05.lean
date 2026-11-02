import CheckCost.Contract.Frames.F05.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F05
theorem names_eq : fn_948.locals.map (·.name) = ks36.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_948.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_948.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1826578812986540958660176, 1792133321127946076831548, 24443091956014197836610526494470, 26616462978524819544, 1284423493538, 1284525341097, 27408105571057557808795118153357508120955640, 1810277964862780635713108758911111782758577044975]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [84831549783681401, 370089816826026312166890986, 7895820162143274229274192096830653123469914007812378245964, 1284423493545, 1284525341104, 7043883131761792356860345365412879587085599015, 465241436969734623378268951040155728168954300557854, 330096837839317]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [330123012661724, 7043883131761792356860345365412879587085599019, 465241436969734623378268951040155728168954300557858, 330096837839321, 330123012661728, 7043883131761792356860345365412879587085599023, 465241436969734623378268951040155728168954300557862, 330096837839572]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [330123012661979, 7043883131761792356860345365412879587085599274, 465241436969734623378268951040155728168954300558113, 21801708294406119339, 95113082924288762226890982428, 2029225781670821476923467368885477852731767900007781209211518, 330096837839579, 330123012661986]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [7043883131761792356860345365412879587085599281, 465241436969734623378268951040155728168954300558367, 330096837839830, 330123012662237, 414878657837218568599618539331819792357, 414867776532086950764889986999425775106, 330096837839834, 330123012662241]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
def nk05 : List Nat := [6281874632695648844008905309079617, 1748229056542826643482176, 1614356686065124257657072353508533912, 414889668318736934217869328161320948749, 7043883131761792356860345365412879587085599786, 465241436969734623378268951040155728168954300558625, 330096837840088, 330123012662495]
theorem keys_append05 : ks05.map KeyBinding.nameKey = (ks04.map KeyBinding.nameKey) ++ nk05 := by rfl
theorem keys_chunk05 : nk05.Nodup := by decide +kernel
theorem keys_sep05 : ((ks04.map KeyBinding.nameKey).all fun a => nk05.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd05 : (ks05.map KeyBinding.nameKey).Nodup := by
  rw [keys_append05]; exact nodup_append_checks (ks04.map KeyBinding.nameKey) nk05 keys_nd04 keys_chunk05 keys_sep05
def nk06 : List Nat := [21801708294406119853, 95113082924288762226890982942, 1614356686065124257657072353508534167, 414889668318736934217869328161320949004, 7043883131761792356860345365412879587085599794, 465241436969734623378268951040155728168954300558633, 330096837840343, 330123012662750]
theorem keys_append06 : ks06.map KeyBinding.nameKey = (ks05.map KeyBinding.nameKey) ++ nk06 := by rfl
theorem keys_chunk06 : nk06.Nodup := by decide +kernel
theorem keys_sep06 : ((ks05.map KeyBinding.nameKey).all fun a => nk06.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd06 : (ks06.map KeyBinding.nameKey).Nodup := by
  rw [keys_append06]; exact nodup_append_checks (ks05.map KeyBinding.nameKey) nk06 keys_nd05 keys_chunk06 keys_sep06
def nk07 : List Nat := [21801708294406120108, 95113082924288762226890983197, 1614356686065124257657072353508534422, 414889668318736934217869328161320949259, 7043883131761792356860345365412879587085600049, 465241436969734623378268951040155728168954300558888, 330096837840351, 330123012662758]
theorem keys_append07 : ks07.map KeyBinding.nameKey = (ks06.map KeyBinding.nameKey) ++ nk07 := by rfl
theorem keys_chunk07 : nk07.Nodup := by decide +kernel
theorem keys_sep07 : ((ks06.map KeyBinding.nameKey).all fun a => nk07.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd07 : (ks07.map KeyBinding.nameKey).Nodup := by
  rw [keys_append07]; exact nodup_append_checks (ks06.map KeyBinding.nameKey) nk07 keys_nd06 keys_chunk07 keys_sep07
def nk08 : List Nat := [21801708294406120363, 95113082924288762226890983452, 1614356686065124257657072353508534677, 414889668318736934217869328161320949514, 7043883131761792356860345365412879587085600304, 465241436969734623378268951040155728168954300559143, 330096837840606, 330123012663013]
theorem keys_append08 : ks08.map KeyBinding.nameKey = (ks07.map KeyBinding.nameKey) ++ nk08 := by rfl
theorem keys_chunk08 : nk08.Nodup := by decide +kernel
theorem keys_sep08 : ((ks07.map KeyBinding.nameKey).all fun a => nk08.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd08 : (ks08.map KeyBinding.nameKey).Nodup := by
  rw [keys_append08]; exact nodup_append_checks (ks07.map KeyBinding.nameKey) nk08 keys_nd07 keys_chunk08 keys_sep08
def nk09 : List Nat := [21801708294406120371, 95113082924288762226890983460, 1614356686065124257657072353508534932, 414889668318736934217869328161320949769, 7043883131761792356860345365412879587085600559, 465241436969734623378268951040155728168954300559398, 330096837840861, 330123012663268]
theorem keys_append09 : ks09.map KeyBinding.nameKey = (ks08.map KeyBinding.nameKey) ++ nk09 := by rfl
theorem keys_chunk09 : nk09.Nodup := by decide +kernel
theorem keys_sep09 : ((ks08.map KeyBinding.nameKey).all fun a => nk09.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd09 : (ks09.map KeyBinding.nameKey).Nodup := by
  rw [keys_append09]; exact nodup_append_checks (ks08.map KeyBinding.nameKey) nk09 keys_nd08 keys_chunk09 keys_sep09
def nk10 : List Nat := [21801708294406120626, 95113082924288762226890983715, 1614356686065124257657072353508534940, 414889668318736934217869328161320949777, 7043883131761792356860345365412879587085600814, 465241436969734623378268951040155728168954300559653, 330096837841116, 330123012663523]
theorem keys_append10 : ks10.map KeyBinding.nameKey = (ks09.map KeyBinding.nameKey) ++ nk10 := by rfl
theorem keys_chunk10 : nk10.Nodup := by decide +kernel
theorem keys_sep10 : ((ks09.map KeyBinding.nameKey).all fun a => nk10.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd10 : (ks10.map KeyBinding.nameKey).Nodup := by
  rw [keys_append10]; exact nodup_append_checks (ks09.map KeyBinding.nameKey) nk10 keys_nd09 keys_chunk10 keys_sep10
def nk11 : List Nat := [21801708294406120881, 95113082924288762226890983970, 1614356686065124257657072353508535195, 414889668318736934217869328161320950032, 7043883131761792356860345365412879587085600822, 465241436969734623378268951040155728168954300559661, 330096837841371, 330123012663778]
theorem keys_append11 : ks11.map KeyBinding.nameKey = (ks10.map KeyBinding.nameKey) ++ nk11 := by rfl
theorem keys_chunk11 : nk11.Nodup := by decide +kernel
theorem keys_sep11 : ((ks10.map KeyBinding.nameKey).all fun a => nk11.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd11 : (ks11.map KeyBinding.nameKey).Nodup := by
  rw [keys_append11]; exact nodup_append_checks (ks10.map KeyBinding.nameKey) nk11 keys_nd10 keys_chunk11 keys_sep11
def nk12 : List Nat := [21801708294406121136, 95113082924288762226890984225, 1614356686065124257657072353508535450, 414889668318736934217869328161320950287, 7043883131761792356860345365412879587085601077, 465241436969734623378268951040155728168954300559916, 330096837841379, 330123012663786]
theorem keys_append12 : ks12.map KeyBinding.nameKey = (ks11.map KeyBinding.nameKey) ++ nk12 := by rfl
theorem keys_chunk12 : nk12.Nodup := by decide +kernel
theorem keys_sep12 : ((ks11.map KeyBinding.nameKey).all fun a => nk12.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd12 : (ks12.map KeyBinding.nameKey).Nodup := by
  rw [keys_append12]; exact nodup_append_checks (ks11.map KeyBinding.nameKey) nk12 keys_nd11 keys_chunk12 keys_sep12
def nk13 : List Nat := [5603039031662372603095, 24444062311542211892310982416712, 414889668318736934217867594851693081281, 106626644757915392093992417337459483694134, 1810277964862780635713108758911110053880998946908, 119567049301221798208215120417320022139421255243368275, 84834887324704010, 84841614254062353]
theorem keys_append13 : ks13.map KeyBinding.nameKey = (ks12.map KeyBinding.nameKey) ++ nk13 := by rfl
theorem keys_chunk13 : nk13.Nodup := by decide +kernel
theorem keys_sep13 : ((ks12.map KeyBinding.nameKey).all fun a => nk13.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd13 : (ks13.map KeyBinding.nameKey).Nodup := by
  rw [keys_append13]; exact nodup_append_checks (ks12.map KeyBinding.nameKey) nk13 keys_nd12 keys_chunk13 keys_sep13
def nk14 : List Nat := [5603039031662372603103, 24444062311542211892310982416720, 414889668318736934217867594851693081536, 106626644757915392093992417337459483694389, 1810277964862780635713108758911110053880998947163, 119567049301221798208215120417320022139421255243368530, 414889668318736934217867594851693081540, 106626644757915392093992417337459483694393]
theorem keys_append14 : ks14.map KeyBinding.nameKey = (ks13.map KeyBinding.nameKey) ++ nk14 := by rfl
theorem keys_chunk14 : nk14.Nodup := by decide +kernel
theorem keys_sep14 : ((ks13.map KeyBinding.nameKey).all fun a => nk14.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd14 : (ks14.map KeyBinding.nameKey).Nodup := by
  rw [keys_append14]; exact nodup_append_checks (ks13.map KeyBinding.nameKey) nk14 keys_nd13 keys_chunk14 keys_sep14
def nk15 : List Nat := [1810277964862780635713108758911110053880998947167, 119567049301221798208215120417320022139421255243368534, 84834887324704269, 84841614254062612, 5603039031662372603609, 24444062311542211892310982417226, 414889668318736934217867594851693081795, 106626644757915392093992417337459483694648]
theorem keys_append15 : ks15.map KeyBinding.nameKey = (ks14.map KeyBinding.nameKey) ++ nk15 := by rfl
theorem keys_chunk15 : nk15.Nodup := by decide +kernel
theorem keys_sep15 : ((ks14.map KeyBinding.nameKey).all fun a => nk15.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd15 : (ks15.map KeyBinding.nameKey).Nodup := by
  rw [keys_append15]; exact nodup_append_checks (ks14.map KeyBinding.nameKey) nk15 keys_nd14 keys_chunk15 keys_sep15
def nk16 : List Nat := [1810277964862780635713108758911110053880998947422, 119567049301221798208215120417320022139421255243368789, 84834887324704524, 84841614254062867, 5603039031662372603617, 24444062311542211892310982417234, 414889668318736934217867594851693082050, 106626644757915392093992417337459483694903]
theorem keys_append16 : ks16.map KeyBinding.nameKey = (ks15.map KeyBinding.nameKey) ++ nk16 := by rfl
theorem keys_chunk16 : nk16.Nodup := by decide +kernel
theorem keys_sep16 : ((ks15.map KeyBinding.nameKey).all fun a => nk16.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd16 : (ks16.map KeyBinding.nameKey).Nodup := by
  rw [keys_append16]; exact nodup_append_checks (ks15.map KeyBinding.nameKey) nk16 keys_nd15 keys_chunk16 keys_sep16
def nk17 : List Nat := [1810277964862780635713108758911110053880998947677, 119567049301221798208215120417320022139421255243369044, 84834887324704779, 84841614254063122, 5603039031662372603872, 24444062311542211892310982417489, 414889668318736934217867594851693082058, 106626644757915392093992417337459483694911]
theorem keys_append17 : ks17.map KeyBinding.nameKey = (ks16.map KeyBinding.nameKey) ++ nk17 := by rfl
theorem keys_chunk17 : nk17.Nodup := by decide +kernel
theorem keys_sep17 : ((ks16.map KeyBinding.nameKey).all fun a => nk17.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd17 : (ks17.map KeyBinding.nameKey).Nodup := by
  rw [keys_append17]; exact nodup_append_checks (ks16.map KeyBinding.nameKey) nk17 keys_nd16 keys_chunk17 keys_sep17
def nk18 : List Nat := [1810277964862780635713108758911110053880998947932, 119567049301221798208215120417320022139421255243369299, 84834887324705034, 84841614254063377, 5603039031662372604127, 24444062311542211892310982417744, 414889668318736934217867594851693082313, 106626644757915392093992417337459483695166]
theorem keys_append18 : ks18.map KeyBinding.nameKey = (ks17.map KeyBinding.nameKey) ++ nk18 := by rfl
theorem keys_chunk18 : nk18.Nodup := by decide +kernel
theorem keys_sep18 : ((ks17.map KeyBinding.nameKey).all fun a => nk18.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd18 : (ks18.map KeyBinding.nameKey).Nodup := by
  rw [keys_append18]; exact nodup_append_checks (ks17.map KeyBinding.nameKey) nk18 keys_nd17 keys_chunk18 keys_sep18
def nk19 : List Nat := [1810277964862780635713108758911110053880998947940, 119567049301221798208215120417320022139421255243369307, 414889668318736934217867594851693082564, 106626644757915392093992417337459483695417, 1810277964862780635713108758911110053880998948191, 119567049301221798208215120417320022139421255243369558, 84834887324705293, 84841614254063636]
theorem keys_append19 : ks19.map KeyBinding.nameKey = (ks18.map KeyBinding.nameKey) ++ nk19 := by rfl
theorem keys_chunk19 : nk19.Nodup := by decide +kernel
theorem keys_sep19 : ((ks18.map KeyBinding.nameKey).all fun a => nk19.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd19 : (ks19.map KeyBinding.nameKey).Nodup := by
  rw [keys_append19]; exact nodup_append_checks (ks18.map KeyBinding.nameKey) nk19 keys_nd18 keys_chunk19 keys_sep19
def nk20 : List Nat := [5603039031662372604386, 24444062311542211892310982418003, 414889668318736934217867594851693082572, 106626644757915392093992417337459483695425, 1810277964862780635713108758911110053880998948446, 119567049301221798208215120417320022139421255243369813, 84834887324705548, 84841614254063891]
theorem keys_append20 : ks20.map KeyBinding.nameKey = (ks19.map KeyBinding.nameKey) ++ nk20 := by rfl
theorem keys_chunk20 : nk20.Nodup := by decide +kernel
theorem keys_sep20 : ((ks19.map KeyBinding.nameKey).all fun a => nk20.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd20 : (ks20.map KeyBinding.nameKey).Nodup := by
  rw [keys_append20]; exact nodup_append_checks (ks19.map KeyBinding.nameKey) nk20 keys_nd19 keys_chunk20 keys_sep20
def nk21 : List Nat := [5603039031662372604641, 24444062311542211892310982418258, 414889668318736934217867594851693082827, 106626644757915392093992417337459483695680, 1810277964862780635713108758911110053880998948454, 119567049301221798208215120417320022139421255243369821, 84834887324705803, 84841614254064146]
theorem keys_append21 : ks21.map KeyBinding.nameKey = (ks20.map KeyBinding.nameKey) ++ nk21 := by rfl
theorem keys_chunk21 : nk21.Nodup := by decide +kernel
theorem keys_sep21 : ((ks20.map KeyBinding.nameKey).all fun a => nk21.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd21 : (ks21.map KeyBinding.nameKey).Nodup := by
  rw [keys_append21]; exact nodup_append_checks (ks20.map KeyBinding.nameKey) nk21 keys_nd20 keys_chunk21 keys_sep21
def nk22 : List Nat := [5603039031662372604896, 24444062311542211892310982418513, 414889668318736934217867594851693083082, 106626644757915392093992417337459483695935, 1810277964862780635713108758911110053880998948709, 119567049301221798208215120417320022139421255243370076, 84834887324705811, 84841614254064154]
theorem keys_append22 : ks22.map KeyBinding.nameKey = (ks21.map KeyBinding.nameKey) ++ nk22 := by rfl
theorem keys_chunk22 : nk22.Nodup := by decide +kernel
theorem keys_sep22 : ((ks21.map KeyBinding.nameKey).all fun a => nk22.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd22 : (ks22.map KeyBinding.nameKey).Nodup := by
  rw [keys_append22]; exact nodup_append_checks (ks21.map KeyBinding.nameKey) nk22 keys_nd21 keys_chunk22 keys_sep22
def nk23 : List Nat := [5603039031662372605151, 24444062311542211892310982418768, 414889668318736934217867594851693083337, 106626644757915392093992417337459483696190, 1810277964862780635713108758911110053880998948964, 119567049301221798208215120417320022139421255243370331, 84834887324706066, 84841614254064409]
theorem keys_append23 : ks23.map KeyBinding.nameKey = (ks22.map KeyBinding.nameKey) ++ nk23 := by rfl
theorem keys_chunk23 : nk23.Nodup := by decide +kernel
theorem keys_sep23 : ((ks22.map KeyBinding.nameKey).all fun a => nk23.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd23 : (ks23.map KeyBinding.nameKey).Nodup := by
  rw [keys_append23]; exact nodup_append_checks (ks22.map KeyBinding.nameKey) nk23 keys_nd22 keys_chunk23 keys_sep23
def nk24 : List Nat := [5603039031662372605159, 24444062311542211892310982418776, 414889668318736934217867594851693083592, 106626644757915392093992417337459483696445, 1810277964862780635713108758911110053880998949219, 119567049301221798208215120417320022139421255243370586, 414889668318736934217867594851693083596, 106626644757915392093992417337459483696449]
theorem keys_append24 : ks24.map KeyBinding.nameKey = (ks23.map KeyBinding.nameKey) ++ nk24 := by rfl
theorem keys_chunk24 : nk24.Nodup := by decide +kernel
theorem keys_sep24 : ((ks23.map KeyBinding.nameKey).all fun a => nk24.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd24 : (ks24.map KeyBinding.nameKey).Nodup := by
  rw [keys_append24]; exact nodup_append_checks (ks23.map KeyBinding.nameKey) nk24 keys_nd23 keys_chunk24 keys_sep24
def nk25 : List Nat := [1810277964862780635713108758911110053880998949223, 119567049301221798208215120417320022139421255243370590, 84834887324706325, 84841614254064668, 5603039031662372669144, 24444062311542211892310982482761, 414889668318736934217867594851693147330, 106626644757915392093992417337459483760183]
theorem keys_append25 : ks25.map KeyBinding.nameKey = (ks24.map KeyBinding.nameKey) ++ nk25 := by rfl
theorem keys_chunk25 : nk25.Nodup := by decide +kernel
theorem keys_sep25 : ((ks24.map KeyBinding.nameKey).all fun a => nk25.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd25 : (ks25.map KeyBinding.nameKey).Nodup := by
  rw [keys_append25]; exact nodup_append_checks (ks24.map KeyBinding.nameKey) nk25 keys_nd24 keys_chunk25 keys_sep25
def nk26 : List Nat := [1810277964862780635713108758911110053880999012957, 119567049301221798208215120417320022139421255243434324, 84834887324770059, 84841614254128402, 5603039031662372669152, 24444062311542211892310982482769, 414889668318736934217867594851693147585, 106626644757915392093992417337459483760438]
theorem keys_append26 : ks26.map KeyBinding.nameKey = (ks25.map KeyBinding.nameKey) ++ nk26 := by rfl
theorem keys_chunk26 : nk26.Nodup := by decide +kernel
theorem keys_sep26 : ((ks25.map KeyBinding.nameKey).all fun a => nk26.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd26 : (ks26.map KeyBinding.nameKey).Nodup := by
  rw [keys_append26]; exact nodup_append_checks (ks25.map KeyBinding.nameKey) nk26 keys_nd25 keys_chunk26 keys_sep26
def nk27 : List Nat := [1810277964862780635713108758911110053880999013212, 119567049301221798208215120417320022139421255243434579, 84834887324770314, 84841614254128657, 5603039031662372669407, 24444062311542211892310982483024, 414889668318736934217867594851693147593, 106626644757915392093992417337459483760446]
theorem keys_append27 : ks27.map KeyBinding.nameKey = (ks26.map KeyBinding.nameKey) ++ nk27 := by rfl
theorem keys_chunk27 : nk27.Nodup := by decide +kernel
theorem keys_sep27 : ((ks26.map KeyBinding.nameKey).all fun a => nk27.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd27 : (ks27.map KeyBinding.nameKey).Nodup := by
  rw [keys_append27]; exact nodup_append_checks (ks26.map KeyBinding.nameKey) nk27 keys_nd26 keys_chunk27 keys_sep27
def nk28 : List Nat := [1810277964862780635713108758911110053880999013467, 119567049301221798208215120417320022139421255243434834, 84834887324770569, 84841614254128912, 5603039031662372669662, 24444062311542211892310982483279, 414889668318736934217867594851693147848, 106626644757915392093992417337459483760701]
theorem keys_append28 : ks28.map KeyBinding.nameKey = (ks27.map KeyBinding.nameKey) ++ nk28 := by rfl
theorem keys_chunk28 : nk28.Nodup := by decide +kernel
theorem keys_sep28 : ((ks27.map KeyBinding.nameKey).all fun a => nk28.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd28 : (ks28.map KeyBinding.nameKey).Nodup := by
  rw [keys_append28]; exact nodup_append_checks (ks27.map KeyBinding.nameKey) nk28 keys_nd27 keys_chunk28 keys_sep28
def nk29 : List Nat := [1810277964862780635713108758911110053880999013475, 119567049301221798208215120417320022139421255243434842, 84834887324770824, 84841614254129167, 5603039031662372669917, 24444062311542211892310982483534, 414889668318736934217867594851693148103, 106626644757915392093992417337459483760956]
theorem keys_append29 : ks29.map KeyBinding.nameKey = (ks28.map KeyBinding.nameKey) ++ nk29 := by rfl
theorem keys_chunk29 : nk29.Nodup := by decide +kernel
theorem keys_sep29 : ((ks28.map KeyBinding.nameKey).all fun a => nk29.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd29 : (ks29.map KeyBinding.nameKey).Nodup := by
  rw [keys_append29]; exact nodup_append_checks (ks28.map KeyBinding.nameKey) nk29 keys_nd28 keys_chunk29 keys_sep29
def nk30 : List Nat := [1810277964862780635713108758911110053880999013730, 119567049301221798208215120417320022139421255243435097, 414889668318736934217867594851693148107, 106626644757915392093992417337459483760960, 1810277964862780635713108758911110053880999013981, 119567049301221798208215120417320022139421255243435348, 84834887324771083, 84841614254129426]
theorem keys_append30 : ks30.map KeyBinding.nameKey = (ks29.map KeyBinding.nameKey) ++ nk30 := by rfl
theorem keys_chunk30 : nk30.Nodup := by decide +kernel
theorem keys_sep30 : ((ks29.map KeyBinding.nameKey).all fun a => nk30.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd30 : (ks30.map KeyBinding.nameKey).Nodup := by
  rw [keys_append30]; exact nodup_append_checks (ks29.map KeyBinding.nameKey) nk30 keys_nd29 keys_chunk30 keys_sep30
def nk31 : List Nat := [5603039031662372670176, 24444062311542211892310982483793, 414889668318736934217867594851693148362, 106626644757915392093992417337459483761215, 1810277964862780635713108758911110053880999013989, 119567049301221798208215120417320022139421255243435356, 84834887324771338, 84841614254129681]
theorem keys_append31 : ks31.map KeyBinding.nameKey = (ks30.map KeyBinding.nameKey) ++ nk31 := by rfl
theorem keys_chunk31 : nk31.Nodup := by decide +kernel
theorem keys_sep31 : ((ks30.map KeyBinding.nameKey).all fun a => nk31.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd31 : (ks31.map KeyBinding.nameKey).Nodup := by
  rw [keys_append31]; exact nodup_append_checks (ks30.map KeyBinding.nameKey) nk31 keys_nd30 keys_chunk31 keys_sep31
def nk32 : List Nat := [5603039031662372670431, 24444062311542211892310982484048, 414889668318736934217867594851693148617, 106626644757915392093992417337459483761470, 1810277964862780635713108758911110053880999014244, 119567049301221798208215120417320022139421255243435611, 414889668318736934217867594851693148621, 106626644757915392093992417337459483761474]
theorem keys_append32 : ks32.map KeyBinding.nameKey = (ks31.map KeyBinding.nameKey) ++ nk32 := by rfl
theorem keys_chunk32 : nk32.Nodup := by decide +kernel
theorem keys_sep32 : ((ks31.map KeyBinding.nameKey).all fun a => nk32.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd32 : (ks32.map KeyBinding.nameKey).Nodup := by
  rw [keys_append32]; exact nodup_append_checks (ks31.map KeyBinding.nameKey) nk32 keys_nd31 keys_chunk32 keys_sep32
def nk33 : List Nat := [1810277964862780635713108758911110053880999014495, 119567049301221798208215120417320022139421255243435862, 84834887324771597, 84841614254129940, 5603039031662372670690, 24444062311542211892310982484307, 414889668318736934217867594851693148876, 106626644757915392093992417337459483761729]
theorem keys_append33 : ks33.map KeyBinding.nameKey = (ks32.map KeyBinding.nameKey) ++ nk33 := by rfl
theorem keys_chunk33 : nk33.Nodup := by decide +kernel
theorem keys_sep33 : ((ks32.map KeyBinding.nameKey).all fun a => nk33.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd33 : (ks33.map KeyBinding.nameKey).Nodup := by
  rw [keys_append33]; exact nodup_append_checks (ks32.map KeyBinding.nameKey) nk33 keys_nd32 keys_chunk33 keys_sep33
def nk34 : List Nat := [1810277964862780635713108758911110053880999014503, 119567049301221798208215120417320022139421255243435870, 84834887324771852, 84841614254130195, 5603039031662372670945, 24444062311542211892310982484562, 414889668318736934217867594851693149131, 106626644757915392093992417337459483761984]
theorem keys_append34 : ks34.map KeyBinding.nameKey = (ks33.map KeyBinding.nameKey) ++ nk34 := by rfl
theorem keys_chunk34 : nk34.Nodup := by decide +kernel
theorem keys_sep34 : ((ks33.map KeyBinding.nameKey).all fun a => nk34.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd34 : (ks34.map KeyBinding.nameKey).Nodup := by
  rw [keys_append34]; exact nodup_append_checks (ks33.map KeyBinding.nameKey) nk34 keys_nd33 keys_chunk34 keys_sep34
def nk35 : List Nat := [1810277964862780635713108758911110053880999014758, 119567049301221798208215120417320022139421255243436125, 84834887324771860, 84841614254130203, 5603039031662372671200, 24444062311542211892310982484817, 414889668318736934217867594851693149386, 106626644757915392093992417337459483762239]
theorem keys_append35 : ks35.map KeyBinding.nameKey = (ks34.map KeyBinding.nameKey) ++ nk35 := by rfl
theorem keys_chunk35 : nk35.Nodup := by decide +kernel
theorem keys_sep35 : ((ks34.map KeyBinding.nameKey).all fun a => nk35.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd35 : (ks35.map KeyBinding.nameKey).Nodup := by
  rw [keys_append35]; exact nodup_append_checks (ks34.map KeyBinding.nameKey) nk35 keys_nd34 keys_chunk35 keys_sep35
def nk36 : List Nat := [1810277964862780635713108758911110053880999015013, 119567049301221798208215120417320022139421255243436380, 84834887324772115, 84841614254130458, 5603039031662372671208, 24444062311542211892310982484825, 414889668318736934217867594851693149641, 106626644757915392093992417337459483762494]
theorem keys_append36 : ks36.map KeyBinding.nameKey = (ks35.map KeyBinding.nameKey) ++ nk36 := by rfl
theorem keys_chunk36 : nk36.Nodup := by decide +kernel
theorem keys_sep36 : ((ks35.map KeyBinding.nameKey).all fun a => nk36.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd36 : (ks36.map KeyBinding.nameKey).Nodup := by
  rw [keys_append36]; exact nodup_append_checks (ks35.map KeyBinding.nameKey) nk36 keys_nd35 keys_chunk36 keys_sep36
theorem keys_nodup : (ks36.map KeyBinding.nameKey).Nodup := keys_nd36
theorem names_distinct : distinct (fn_948.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_948 (ks36.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_948 = .ok frame :=
  staticFrame_eq_of program fn_948 (ks36.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "declaration" = .ok fn_948 := by rfl
theorem preflight_ok : preflight program fn_948 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_948 = .ok () := by decide +kernel
theorem get000 : frame.binding "start@2849" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "start@2849" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k000 (by rfl))
theorem get001 : frame.binding "limit@2862" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "limit@2862" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k001 (by rfl))
theorem get002 : frame.binding "$initializer0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k002 (by rfl))
theorem get003 : frame.binding "end@2895" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "end@2895" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k003 (by rfl))
theorem get004 : frame.binding "$lhs1" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs1" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k004 (by rfl))
theorem get005 : frame.binding "$rhs2" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs2" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k005 (by rfl))
theorem get006 : frame.binding "$shortCircuitLeft3" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft3" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k006 (by rfl))
theorem get007 : frame.binding "$shortCircuitResult4" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult4" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k007 (by rfl))
theorem get008 : frame.binding "$index5" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index5" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k008 (by rfl))
theorem get009 : frame.binding "$loadField6" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField6" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k009 (by rfl))
theorem get010 : frame.binding "$eagerPredicateArgument7" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument7" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k010 (by rfl))
theorem get011 : frame.binding "$lhs8" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs8" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k011 (by rfl))
theorem get012 : frame.binding "$rhs9" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs9" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k012 (by rfl))
theorem get013 : frame.binding "$shortCircuitLeft10" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft10" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k013 (by rfl))
theorem get014 : frame.binding "$shortCircuitResult11" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult11" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k014 (by rfl))
theorem get015 : frame.binding "$lhs12" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs12" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k015 (by rfl))
theorem get016 : frame.binding "$rhs13" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs13" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k016 (by rfl))
theorem get017 : frame.binding "$shortCircuitLeft14" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft14" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k017 (by rfl))
theorem get018 : frame.binding "$shortCircuitResult15" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult15" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k018 (by rfl))
theorem get019 : frame.binding "$lhs16" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs16" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k019 (by rfl))
theorem get020 : frame.binding "$rhs17" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs17" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k020 (by rfl))
theorem get021 : frame.binding "$shortCircuitLeft18" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft18" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k021 (by rfl))
theorem get022 : frame.binding "$shortCircuitResult19" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult19" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k022 (by rfl))
theorem get023 : frame.binding "$lhs20" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs20" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k023 (by rfl))
theorem get024 : frame.binding "$rhs21" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs21" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k024 (by rfl))
theorem get025 : frame.binding "$shortCircuitLeft22" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft22" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k025 (by rfl))
theorem get026 : frame.binding "$shortCircuitResult23" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult23" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k026 (by rfl))
theorem get027 : frame.binding "$index24" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index24" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k027 (by rfl))
theorem get028 : frame.binding "$loadField25" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField25" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k028 (by rfl))
theorem get029 : frame.binding "$eagerPredicateArgument26" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument26" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k029 (by rfl))
theorem get030 : frame.binding "$lhs27" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs27" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k030 (by rfl))
theorem get031 : frame.binding "$rhs28" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs28" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k031 (by rfl))
theorem get032 : frame.binding "$shortCircuitLeft29" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft29" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k032 (by rfl))
theorem get033 : frame.binding "$shortCircuitResult30" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult30" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k033 (by rfl))
theorem get034 : frame.binding "$lhs31" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs31" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k034 (by rfl))
theorem get035 : frame.binding "$rhs32" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs32" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k035 (by rfl))
theorem get036 : frame.binding "$compoundPlace33" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace33" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k036 (by rfl))
theorem get037 : frame.binding "$assignmentRhs34" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs34" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k037 (by rfl))
theorem get038 : frame.binding "$lhs35" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs35" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k038 (by rfl))
theorem get039 : frame.binding "$rhs36" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs36" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k039 (by rfl))
theorem get040 : frame.binding "$initializer37" = .ok k040.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer37" = k040.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k040 (by rfl))
theorem get041 : frame.binding "count@3054" = .ok k041.value :=
  (congrArg (fun name : Name => frame.binding name) (show "count@3054" = k041.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k041 (by rfl))
theorem get042 : frame.binding "$equalityLeft38" = .ok k042.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft38" = k042.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k042 (by rfl))
theorem get043 : frame.binding "$equalityRight39" = .ok k043.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight39" = k043.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k043 (by rfl))
theorem get044 : frame.binding "$shortCircuitLeft40" = .ok k044.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft40" = k044.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k044 (by rfl))
theorem get045 : frame.binding "$shortCircuitResult41" = .ok k045.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult41" = k045.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k045 (by rfl))
theorem get046 : frame.binding "$lhs42" = .ok k046.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs42" = k046.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k046 (by rfl))
theorem get047 : frame.binding "$rhs43" = .ok k047.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs43" = k047.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k047 (by rfl))
theorem get048 : frame.binding "$index44" = .ok k048.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index44" = k048.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k048 (by rfl))
theorem get049 : frame.binding "$loadField45" = .ok k049.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField45" = k049.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k049 (by rfl))
theorem get050 : frame.binding "$equalityLeft46" = .ok k050.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft46" = k050.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k050 (by rfl))
theorem get051 : frame.binding "$equalityRight47" = .ok k051.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight47" = k051.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k051 (by rfl))
theorem get052 : frame.binding "$shortCircuitLeft48" = .ok k052.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft48" = k052.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k052 (by rfl))
theorem get053 : frame.binding "$shortCircuitResult49" = .ok k053.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult49" = k053.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k053 (by rfl))
theorem get054 : frame.binding "$lhs50" = .ok k054.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs50" = k054.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k054 (by rfl))
theorem get055 : frame.binding "$rhs51" = .ok k055.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs51" = k055.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k055 (by rfl))
theorem get056 : frame.binding "$index52" = .ok k056.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index52" = k056.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k056 (by rfl))
theorem get057 : frame.binding "$loadField53" = .ok k057.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField53" = k057.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k057 (by rfl))
theorem get058 : frame.binding "$equalityLeft54" = .ok k058.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft54" = k058.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k058 (by rfl))
theorem get059 : frame.binding "$equalityRight55" = .ok k059.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight55" = k059.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k059 (by rfl))
theorem get060 : frame.binding "$shortCircuitLeft56" = .ok k060.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft56" = k060.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k060 (by rfl))
theorem get061 : frame.binding "$shortCircuitResult57" = .ok k061.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult57" = k061.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k061 (by rfl))
theorem get062 : frame.binding "$lhs58" = .ok k062.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs58" = k062.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k062 (by rfl))
theorem get063 : frame.binding "$rhs59" = .ok k063.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs59" = k063.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k063 (by rfl))
theorem get064 : frame.binding "$index60" = .ok k064.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index60" = k064.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k064 (by rfl))
theorem get065 : frame.binding "$loadField61" = .ok k065.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField61" = k065.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k065 (by rfl))
theorem get066 : frame.binding "$equalityLeft62" = .ok k066.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft62" = k066.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k066 (by rfl))
theorem get067 : frame.binding "$equalityRight63" = .ok k067.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight63" = k067.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k067 (by rfl))
theorem get068 : frame.binding "$shortCircuitLeft64" = .ok k068.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft64" = k068.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k068 (by rfl))
theorem get069 : frame.binding "$shortCircuitResult65" = .ok k069.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult65" = k069.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k069 (by rfl))
theorem get070 : frame.binding "$lhs66" = .ok k070.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs66" = k070.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k070 (by rfl))
theorem get071 : frame.binding "$rhs67" = .ok k071.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs67" = k071.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k071 (by rfl))
theorem get072 : frame.binding "$index68" = .ok k072.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index68" = k072.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k072 (by rfl))
theorem get073 : frame.binding "$loadField69" = .ok k073.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField69" = k073.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k073 (by rfl))
theorem get074 : frame.binding "$equalityLeft70" = .ok k074.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft70" = k074.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k074 (by rfl))
theorem get075 : frame.binding "$equalityRight71" = .ok k075.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight71" = k075.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k075 (by rfl))
theorem get076 : frame.binding "$shortCircuitLeft72" = .ok k076.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft72" = k076.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k076 (by rfl))
theorem get077 : frame.binding "$shortCircuitResult73" = .ok k077.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult73" = k077.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k077 (by rfl))
theorem get078 : frame.binding "$lhs74" = .ok k078.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs74" = k078.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k078 (by rfl))
theorem get079 : frame.binding "$rhs75" = .ok k079.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs75" = k079.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k079 (by rfl))
theorem get080 : frame.binding "$index76" = .ok k080.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index76" = k080.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k080 (by rfl))
theorem get081 : frame.binding "$loadField77" = .ok k081.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField77" = k081.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k081 (by rfl))
theorem get082 : frame.binding "$equalityLeft78" = .ok k082.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft78" = k082.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k082 (by rfl))
theorem get083 : frame.binding "$equalityRight79" = .ok k083.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight79" = k083.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k083 (by rfl))
theorem get084 : frame.binding "$shortCircuitLeft80" = .ok k084.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft80" = k084.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k084 (by rfl))
theorem get085 : frame.binding "$shortCircuitResult81" = .ok k085.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult81" = k085.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k085 (by rfl))
theorem get086 : frame.binding "$lhs82" = .ok k086.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs82" = k086.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k086 (by rfl))
theorem get087 : frame.binding "$rhs83" = .ok k087.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs83" = k087.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k087 (by rfl))
theorem get088 : frame.binding "$index84" = .ok k088.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index84" = k088.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k088 (by rfl))
theorem get089 : frame.binding "$loadField85" = .ok k089.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField85" = k089.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k089 (by rfl))
theorem get090 : frame.binding "$equalityLeft86" = .ok k090.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft86" = k090.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k090 (by rfl))
theorem get091 : frame.binding "$equalityRight87" = .ok k091.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight87" = k091.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k091 (by rfl))
theorem get092 : frame.binding "$shortCircuitLeft88" = .ok k092.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft88" = k092.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k092 (by rfl))
theorem get093 : frame.binding "$shortCircuitResult89" = .ok k093.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult89" = k093.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k093 (by rfl))
theorem get094 : frame.binding "$lhs90" = .ok k094.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs90" = k094.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k094 (by rfl))
theorem get095 : frame.binding "$rhs91" = .ok k095.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs91" = k095.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k095 (by rfl))
theorem get096 : frame.binding "$index92" = .ok k096.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index92" = k096.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k096 (by rfl))
theorem get097 : frame.binding "$loadField93" = .ok k097.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField93" = k097.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k097 (by rfl))
theorem get098 : frame.binding "$equalityLeft94" = .ok k098.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft94" = k098.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k098 (by rfl))
theorem get099 : frame.binding "$equalityRight95" = .ok k099.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight95" = k099.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k099 (by rfl))
theorem get100 : frame.binding "$shortCircuitLeft96" = .ok k100.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft96" = k100.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k100 (by rfl))
theorem get101 : frame.binding "$shortCircuitResult97" = .ok k101.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult97" = k101.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k101 (by rfl))
theorem get102 : frame.binding "$lhs98" = .ok k102.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs98" = k102.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k102 (by rfl))
theorem get103 : frame.binding "$rhs99" = .ok k103.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs99" = k103.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k103 (by rfl))
theorem get104 : frame.binding "$index100" = .ok k104.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index100" = k104.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k104 (by rfl))
theorem get105 : frame.binding "$loadField101" = .ok k105.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField101" = k105.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k105 (by rfl))
theorem get106 : frame.binding "$equalityLeft102" = .ok k106.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft102" = k106.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k106 (by rfl))
theorem get107 : frame.binding "$equalityRight103" = .ok k107.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight103" = k107.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k107 (by rfl))
theorem get108 : frame.binding "$shortCircuitLeft104" = .ok k108.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft104" = k108.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k108 (by rfl))
theorem get109 : frame.binding "$shortCircuitResult105" = .ok k109.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult105" = k109.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k109 (by rfl))
theorem get110 : frame.binding "$lhs106" = .ok k110.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs106" = k110.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k110 (by rfl))
theorem get111 : frame.binding "$rhs107" = .ok k111.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs107" = k111.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k111 (by rfl))
theorem get112 : frame.binding "$index108" = .ok k112.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index108" = k112.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k112 (by rfl))
theorem get113 : frame.binding "$loadField109" = .ok k113.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField109" = k113.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k113 (by rfl))
theorem get114 : frame.binding "$equalityLeft110" = .ok k114.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft110" = k114.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k114 (by rfl))
theorem get115 : frame.binding "$equalityRight111" = .ok k115.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight111" = k115.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k115 (by rfl))
theorem get116 : frame.binding "$shortCircuitLeft112" = .ok k116.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft112" = k116.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k116 (by rfl))
theorem get117 : frame.binding "$shortCircuitResult113" = .ok k117.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult113" = k117.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k117 (by rfl))
theorem get118 : frame.binding "$equalityLeft114" = .ok k118.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft114" = k118.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k118 (by rfl))
theorem get119 : frame.binding "$equalityRight115" = .ok k119.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight115" = k119.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k119 (by rfl))
theorem get120 : frame.binding "$shortCircuitLeft116" = .ok k120.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft116" = k120.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k120 (by rfl))
theorem get121 : frame.binding "$shortCircuitResult117" = .ok k121.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult117" = k121.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k121 (by rfl))
theorem get122 : frame.binding "$lhs118" = .ok k122.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs118" = k122.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k122 (by rfl))
theorem get123 : frame.binding "$rhs119" = .ok k123.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs119" = k123.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k123 (by rfl))
theorem get124 : frame.binding "$index120" = .ok k124.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index120" = k124.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k124 (by rfl))
theorem get125 : frame.binding "$loadField121" = .ok k125.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField121" = k125.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k125 (by rfl))
theorem get126 : frame.binding "$equalityLeft122" = .ok k126.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft122" = k126.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k126 (by rfl))
theorem get127 : frame.binding "$equalityRight123" = .ok k127.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight123" = k127.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k127 (by rfl))
theorem get128 : frame.binding "$shortCircuitLeft124" = .ok k128.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft124" = k128.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k128 (by rfl))
theorem get129 : frame.binding "$shortCircuitResult125" = .ok k129.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult125" = k129.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k129 (by rfl))
theorem get130 : frame.binding "$lhs126" = .ok k130.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs126" = k130.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k130 (by rfl))
theorem get131 : frame.binding "$rhs127" = .ok k131.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs127" = k131.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k131 (by rfl))
theorem get132 : frame.binding "$index128" = .ok k132.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index128" = k132.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k132 (by rfl))
theorem get133 : frame.binding "$loadField129" = .ok k133.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField129" = k133.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k133 (by rfl))
theorem get134 : frame.binding "$equalityLeft130" = .ok k134.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft130" = k134.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k134 (by rfl))
theorem get135 : frame.binding "$equalityRight131" = .ok k135.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight131" = k135.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k135 (by rfl))
theorem get136 : frame.binding "$shortCircuitLeft132" = .ok k136.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft132" = k136.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k136 (by rfl))
theorem get137 : frame.binding "$shortCircuitResult133" = .ok k137.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult133" = k137.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k137 (by rfl))
theorem get138 : frame.binding "$lhs134" = .ok k138.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs134" = k138.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k138 (by rfl))
theorem get139 : frame.binding "$rhs135" = .ok k139.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs135" = k139.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k139 (by rfl))
theorem get140 : frame.binding "$index136" = .ok k140.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index136" = k140.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k140 (by rfl))
theorem get141 : frame.binding "$loadField137" = .ok k141.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField137" = k141.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k141 (by rfl))
theorem get142 : frame.binding "$equalityLeft138" = .ok k142.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft138" = k142.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k142 (by rfl))
theorem get143 : frame.binding "$equalityRight139" = .ok k143.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight139" = k143.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k143 (by rfl))
theorem get144 : frame.binding "$shortCircuitLeft140" = .ok k144.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft140" = k144.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k144 (by rfl))
theorem get145 : frame.binding "$shortCircuitResult141" = .ok k145.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult141" = k145.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k145 (by rfl))
theorem get146 : frame.binding "$lhs142" = .ok k146.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs142" = k146.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k146 (by rfl))
theorem get147 : frame.binding "$rhs143" = .ok k147.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs143" = k147.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k147 (by rfl))
theorem get148 : frame.binding "$index144" = .ok k148.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index144" = k148.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k148 (by rfl))
theorem get149 : frame.binding "$loadField145" = .ok k149.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField145" = k149.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k149 (by rfl))
theorem get150 : frame.binding "$equalityLeft146" = .ok k150.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft146" = k150.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k150 (by rfl))
theorem get151 : frame.binding "$equalityRight147" = .ok k151.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight147" = k151.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k151 (by rfl))
theorem get152 : frame.binding "$shortCircuitLeft148" = .ok k152.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft148" = k152.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k152 (by rfl))
theorem get153 : frame.binding "$shortCircuitResult149" = .ok k153.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult149" = k153.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k153 (by rfl))
theorem get154 : frame.binding "$equalityLeft150" = .ok k154.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft150" = k154.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k154 (by rfl))
theorem get155 : frame.binding "$equalityRight151" = .ok k155.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight151" = k155.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k155 (by rfl))
theorem get156 : frame.binding "$shortCircuitLeft152" = .ok k156.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft152" = k156.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k156 (by rfl))
theorem get157 : frame.binding "$shortCircuitResult153" = .ok k157.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult153" = k157.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k157 (by rfl))
theorem get158 : frame.binding "$lhs154" = .ok k158.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs154" = k158.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k158 (by rfl))
theorem get159 : frame.binding "$rhs155" = .ok k159.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs155" = k159.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k159 (by rfl))
theorem get160 : frame.binding "$index156" = .ok k160.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index156" = k160.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k160 (by rfl))
theorem get161 : frame.binding "$loadField157" = .ok k161.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField157" = k161.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k161 (by rfl))
theorem get162 : frame.binding "$equalityLeft158" = .ok k162.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft158" = k162.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k162 (by rfl))
theorem get163 : frame.binding "$equalityRight159" = .ok k163.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight159" = k163.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k163 (by rfl))
theorem get164 : frame.binding "$shortCircuitLeft160" = .ok k164.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft160" = k164.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k164 (by rfl))
theorem get165 : frame.binding "$shortCircuitResult161" = .ok k165.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult161" = k165.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k165 (by rfl))
theorem get166 : frame.binding "$lhs162" = .ok k166.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs162" = k166.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k166 (by rfl))
theorem get167 : frame.binding "$rhs163" = .ok k167.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs163" = k167.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k167 (by rfl))
theorem get168 : frame.binding "$index164" = .ok k168.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index164" = k168.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k168 (by rfl))
theorem get169 : frame.binding "$loadField165" = .ok k169.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField165" = k169.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k169 (by rfl))
theorem get170 : frame.binding "$equalityLeft166" = .ok k170.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft166" = k170.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k170 (by rfl))
theorem get171 : frame.binding "$equalityRight167" = .ok k171.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight167" = k171.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k171 (by rfl))
theorem get172 : frame.binding "$shortCircuitLeft168" = .ok k172.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft168" = k172.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k172 (by rfl))
theorem get173 : frame.binding "$shortCircuitResult169" = .ok k173.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult169" = k173.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k173 (by rfl))
theorem get174 : frame.binding "$lhs170" = .ok k174.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs170" = k174.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k174 (by rfl))
theorem get175 : frame.binding "$rhs171" = .ok k175.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs171" = k175.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k175 (by rfl))
theorem get176 : frame.binding "$index172" = .ok k176.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index172" = k176.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k176 (by rfl))
theorem get177 : frame.binding "$loadField173" = .ok k177.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField173" = k177.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k177 (by rfl))
theorem get178 : frame.binding "$equalityLeft174" = .ok k178.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft174" = k178.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k178 (by rfl))
theorem get179 : frame.binding "$equalityRight175" = .ok k179.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight175" = k179.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k179 (by rfl))
theorem get180 : frame.binding "$shortCircuitLeft176" = .ok k180.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft176" = k180.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k180 (by rfl))
theorem get181 : frame.binding "$shortCircuitResult177" = .ok k181.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult177" = k181.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k181 (by rfl))
theorem get182 : frame.binding "$lhs178" = .ok k182.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs178" = k182.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k182 (by rfl))
theorem get183 : frame.binding "$rhs179" = .ok k183.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs179" = k183.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k183 (by rfl))
theorem get184 : frame.binding "$index180" = .ok k184.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index180" = k184.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k184 (by rfl))
theorem get185 : frame.binding "$loadField181" = .ok k185.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField181" = k185.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k185 (by rfl))
theorem get186 : frame.binding "$equalityLeft182" = .ok k186.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft182" = k186.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k186 (by rfl))
theorem get187 : frame.binding "$equalityRight183" = .ok k187.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight183" = k187.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k187 (by rfl))
theorem get188 : frame.binding "$shortCircuitLeft184" = .ok k188.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft184" = k188.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k188 (by rfl))
theorem get189 : frame.binding "$shortCircuitResult185" = .ok k189.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult185" = k189.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k189 (by rfl))
theorem get190 : frame.binding "$lhs186" = .ok k190.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs186" = k190.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k190 (by rfl))
theorem get191 : frame.binding "$rhs187" = .ok k191.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs187" = k191.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k191 (by rfl))
theorem get192 : frame.binding "$index188" = .ok k192.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index188" = k192.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k192 (by rfl))
theorem get193 : frame.binding "$loadField189" = .ok k193.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField189" = k193.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k193 (by rfl))
theorem get194 : frame.binding "$equalityLeft190" = .ok k194.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft190" = k194.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k194 (by rfl))
theorem get195 : frame.binding "$equalityRight191" = .ok k195.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight191" = k195.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k195 (by rfl))
theorem get196 : frame.binding "$shortCircuitLeft192" = .ok k196.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft192" = k196.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k196 (by rfl))
theorem get197 : frame.binding "$shortCircuitResult193" = .ok k197.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult193" = k197.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k197 (by rfl))
theorem get198 : frame.binding "$equalityLeft194" = .ok k198.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft194" = k198.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k198 (by rfl))
theorem get199 : frame.binding "$equalityRight195" = .ok k199.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight195" = k199.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k199 (by rfl))
theorem get200 : frame.binding "$shortCircuitLeft196" = .ok k200.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft196" = k200.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k200 (by rfl))
theorem get201 : frame.binding "$shortCircuitResult197" = .ok k201.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult197" = k201.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k201 (by rfl))
theorem get202 : frame.binding "$lhs198" = .ok k202.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs198" = k202.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k202 (by rfl))
theorem get203 : frame.binding "$rhs199" = .ok k203.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs199" = k203.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k203 (by rfl))
theorem get204 : frame.binding "$index200" = .ok k204.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index200" = k204.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k204 (by rfl))
theorem get205 : frame.binding "$loadField201" = .ok k205.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField201" = k205.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k205 (by rfl))
theorem get206 : frame.binding "$equalityLeft202" = .ok k206.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft202" = k206.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k206 (by rfl))
theorem get207 : frame.binding "$equalityRight203" = .ok k207.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight203" = k207.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k207 (by rfl))
theorem get208 : frame.binding "$shortCircuitLeft204" = .ok k208.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft204" = k208.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k208 (by rfl))
theorem get209 : frame.binding "$shortCircuitResult205" = .ok k209.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult205" = k209.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k209 (by rfl))
theorem get210 : frame.binding "$lhs206" = .ok k210.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs206" = k210.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k210 (by rfl))
theorem get211 : frame.binding "$rhs207" = .ok k211.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs207" = k211.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k211 (by rfl))
theorem get212 : frame.binding "$index208" = .ok k212.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index208" = k212.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k212 (by rfl))
theorem get213 : frame.binding "$loadField209" = .ok k213.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField209" = k213.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k213 (by rfl))
theorem get214 : frame.binding "$equalityLeft210" = .ok k214.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft210" = k214.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k214 (by rfl))
theorem get215 : frame.binding "$equalityRight211" = .ok k215.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight211" = k215.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k215 (by rfl))
theorem get216 : frame.binding "$shortCircuitLeft212" = .ok k216.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft212" = k216.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k216 (by rfl))
theorem get217 : frame.binding "$shortCircuitResult213" = .ok k217.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult213" = k217.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k217 (by rfl))
theorem get218 : frame.binding "$lhs214" = .ok k218.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs214" = k218.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k218 (by rfl))
theorem get219 : frame.binding "$rhs215" = .ok k219.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs215" = k219.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k219 (by rfl))
theorem get220 : frame.binding "$index216" = .ok k220.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index216" = k220.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k220 (by rfl))
theorem get221 : frame.binding "$loadField217" = .ok k221.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField217" = k221.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k221 (by rfl))
theorem get222 : frame.binding "$equalityLeft218" = .ok k222.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft218" = k222.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k222 (by rfl))
theorem get223 : frame.binding "$equalityRight219" = .ok k223.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight219" = k223.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k223 (by rfl))
theorem get224 : frame.binding "$shortCircuitLeft220" = .ok k224.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft220" = k224.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k224 (by rfl))
theorem get225 : frame.binding "$shortCircuitResult221" = .ok k225.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult221" = k225.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k225 (by rfl))
theorem get226 : frame.binding "$lhs222" = .ok k226.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs222" = k226.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k226 (by rfl))
theorem get227 : frame.binding "$rhs223" = .ok k227.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs223" = k227.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k227 (by rfl))
theorem get228 : frame.binding "$index224" = .ok k228.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index224" = k228.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k228 (by rfl))
theorem get229 : frame.binding "$loadField225" = .ok k229.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField225" = k229.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k229 (by rfl))
theorem get230 : frame.binding "$equalityLeft226" = .ok k230.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft226" = k230.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k230 (by rfl))
theorem get231 : frame.binding "$equalityRight227" = .ok k231.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight227" = k231.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k231 (by rfl))
theorem get232 : frame.binding "$shortCircuitLeft228" = .ok k232.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft228" = k232.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k232 (by rfl))
theorem get233 : frame.binding "$shortCircuitResult229" = .ok k233.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult229" = k233.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k233 (by rfl))
theorem get234 : frame.binding "$lhs230" = .ok k234.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs230" = k234.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k234 (by rfl))
theorem get235 : frame.binding "$rhs231" = .ok k235.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs231" = k235.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k235 (by rfl))
theorem get236 : frame.binding "$index232" = .ok k236.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index232" = k236.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k236 (by rfl))
theorem get237 : frame.binding "$loadField233" = .ok k237.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField233" = k237.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k237 (by rfl))
theorem get238 : frame.binding "$equalityLeft234" = .ok k238.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft234" = k238.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k238 (by rfl))
theorem get239 : frame.binding "$equalityRight235" = .ok k239.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight235" = k239.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k239 (by rfl))
theorem get240 : frame.binding "$shortCircuitLeft236" = .ok k240.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft236" = k240.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k240 (by rfl))
theorem get241 : frame.binding "$shortCircuitResult237" = .ok k241.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult237" = k241.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k241 (by rfl))
theorem get242 : frame.binding "$equalityLeft238" = .ok k242.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft238" = k242.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k242 (by rfl))
theorem get243 : frame.binding "$equalityRight239" = .ok k243.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight239" = k243.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k243 (by rfl))
theorem get244 : frame.binding "$shortCircuitLeft240" = .ok k244.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft240" = k244.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k244 (by rfl))
theorem get245 : frame.binding "$shortCircuitResult241" = .ok k245.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult241" = k245.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k245 (by rfl))
theorem get246 : frame.binding "$lhs242" = .ok k246.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs242" = k246.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k246 (by rfl))
theorem get247 : frame.binding "$rhs243" = .ok k247.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs243" = k247.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k247 (by rfl))
theorem get248 : frame.binding "$index244" = .ok k248.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index244" = k248.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k248 (by rfl))
theorem get249 : frame.binding "$loadField245" = .ok k249.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField245" = k249.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k249 (by rfl))
theorem get250 : frame.binding "$equalityLeft246" = .ok k250.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft246" = k250.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k250 (by rfl))
theorem get251 : frame.binding "$equalityRight247" = .ok k251.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight247" = k251.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k251 (by rfl))
theorem get252 : frame.binding "$shortCircuitLeft248" = .ok k252.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft248" = k252.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k252 (by rfl))
theorem get253 : frame.binding "$shortCircuitResult249" = .ok k253.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult249" = k253.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k253 (by rfl))
theorem get254 : frame.binding "$lhs250" = .ok k254.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs250" = k254.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k254 (by rfl))
theorem get255 : frame.binding "$rhs251" = .ok k255.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs251" = k255.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k255 (by rfl))
theorem get256 : frame.binding "$index252" = .ok k256.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index252" = k256.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k256 (by rfl))
theorem get257 : frame.binding "$loadField253" = .ok k257.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField253" = k257.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k257 (by rfl))
theorem get258 : frame.binding "$equalityLeft254" = .ok k258.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft254" = k258.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k258 (by rfl))
theorem get259 : frame.binding "$equalityRight255" = .ok k259.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight255" = k259.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k259 (by rfl))
theorem get260 : frame.binding "$shortCircuitLeft256" = .ok k260.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft256" = k260.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k260 (by rfl))
theorem get261 : frame.binding "$shortCircuitResult257" = .ok k261.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult257" = k261.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k261 (by rfl))
theorem get262 : frame.binding "$equalityLeft258" = .ok k262.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft258" = k262.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k262 (by rfl))
theorem get263 : frame.binding "$equalityRight259" = .ok k263.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight259" = k263.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k263 (by rfl))
theorem get264 : frame.binding "$shortCircuitLeft260" = .ok k264.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft260" = k264.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k264 (by rfl))
theorem get265 : frame.binding "$shortCircuitResult261" = .ok k265.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult261" = k265.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k265 (by rfl))
theorem get266 : frame.binding "$lhs262" = .ok k266.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs262" = k266.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k266 (by rfl))
theorem get267 : frame.binding "$rhs263" = .ok k267.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs263" = k267.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k267 (by rfl))
theorem get268 : frame.binding "$index264" = .ok k268.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index264" = k268.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k268 (by rfl))
theorem get269 : frame.binding "$loadField265" = .ok k269.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField265" = k269.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k269 (by rfl))
theorem get270 : frame.binding "$equalityLeft266" = .ok k270.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft266" = k270.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k270 (by rfl))
theorem get271 : frame.binding "$equalityRight267" = .ok k271.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight267" = k271.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k271 (by rfl))
theorem get272 : frame.binding "$shortCircuitLeft268" = .ok k272.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft268" = k272.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k272 (by rfl))
theorem get273 : frame.binding "$shortCircuitResult269" = .ok k273.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult269" = k273.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k273 (by rfl))
theorem get274 : frame.binding "$lhs270" = .ok k274.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs270" = k274.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k274 (by rfl))
theorem get275 : frame.binding "$rhs271" = .ok k275.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs271" = k275.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k275 (by rfl))
theorem get276 : frame.binding "$index272" = .ok k276.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index272" = k276.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k276 (by rfl))
theorem get277 : frame.binding "$loadField273" = .ok k277.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField273" = k277.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k277 (by rfl))
theorem get278 : frame.binding "$equalityLeft274" = .ok k278.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft274" = k278.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k278 (by rfl))
theorem get279 : frame.binding "$equalityRight275" = .ok k279.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight275" = k279.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k279 (by rfl))
theorem get280 : frame.binding "$shortCircuitLeft276" = .ok k280.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft276" = k280.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k280 (by rfl))
theorem get281 : frame.binding "$shortCircuitResult277" = .ok k281.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult277" = k281.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k281 (by rfl))
theorem get282 : frame.binding "$lhs278" = .ok k282.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs278" = k282.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k282 (by rfl))
theorem get283 : frame.binding "$rhs279" = .ok k283.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs279" = k283.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k283 (by rfl))
theorem get284 : frame.binding "$index280" = .ok k284.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index280" = k284.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k284 (by rfl))
theorem get285 : frame.binding "$loadField281" = .ok k285.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField281" = k285.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k285 (by rfl))
theorem get286 : frame.binding "$equalityLeft282" = .ok k286.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft282" = k286.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k286 (by rfl))
theorem get287 : frame.binding "$equalityRight283" = .ok k287.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight283" = k287.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k287 (by rfl))
theorem get288 : frame.binding "$shortCircuitLeft284" = .ok k288.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft284" = k288.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k288 (by rfl))
theorem get289 : frame.binding "$shortCircuitResult285" = .ok k289.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult285" = k289.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k289 (by rfl))
theorem get290 : frame.binding "$lhs286" = .ok k290.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs286" = k290.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k290 (by rfl))
theorem get291 : frame.binding "$rhs287" = .ok k291.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs287" = k291.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k291 (by rfl))
theorem get292 : frame.binding "$index288" = .ok k292.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index288" = k292.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k292 (by rfl))
theorem get293 : frame.binding "$loadField289" = .ok k293.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField289" = k293.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k293 (by rfl))
theorem get294 : frame.binding "$equalityLeft290" = .ok k294.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft290" = k294.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k294 (by rfl))
theorem get295 : frame.binding "$equalityRight291" = .ok k295.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight291" = k295.value.decl.name from rfl)).trans (binding_by_key frame ks36 rfl k295 (by rfl))
end CheckCost.Contract.Frames.F05
