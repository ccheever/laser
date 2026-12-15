        match crate::gc::gs_listed_slot(&self.bases, R::LIST.0, R::INDEX).unwrap() {
            4294967296 => {
                let name = exact_game_data::shown(type_name::<R>());
                panic!("`{name}` belongs to a list this game does not register; add its crate's `list()` to the game's registration")
            }
            4294967297 => panic!("attempt to add with overflow"),
            index => index as usize,
        }
