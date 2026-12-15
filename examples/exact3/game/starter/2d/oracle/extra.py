actual=programs()
assert actual==expected
evidence['matching_program_outputs']=actual
saved_profiles('k')
webgame('k')
assert evidence['webgame']['rust']==evidence['webgame']['k']
assert evidence['saved_markers']['rust']==evidence['saved_markers']['k']
