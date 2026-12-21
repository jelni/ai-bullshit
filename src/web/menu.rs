use crate::game::{Game, MENU_ENTRIES, MenuAction, MenuEntry};

#[must_use]
pub fn playable_menu_entries() -> Vec<(usize, &'static MenuEntry)> {
    MENU_ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches!(entry.action, MenuAction::Mode(_)))
        .collect()
}

pub const fn select_next_playable_menu_entry(game: &mut Game) {
    let len = MENU_ENTRIES.len();
    if len == 0 {
        game.menu_selection = 0;
        return;
    }
    let current = if game.menu_selection < len {
        game.menu_selection
    } else {
        len - 1
    };
    let mut offset = 1;
    while offset <= len {
        let index = (current + offset) % len;
        if matches!(MENU_ENTRIES[index].action, MenuAction::Mode(_)) {
            game.menu_selection = index;
            return;
        }
        offset += 1;
    }
}

pub const fn select_previous_playable_menu_entry(game: &mut Game) {
    let len = MENU_ENTRIES.len();
    if len == 0 {
        game.menu_selection = 0;
        return;
    }
    let current = if game.menu_selection < len {
        game.menu_selection
    } else {
        len - 1
    };
    let mut offset = 1;
    while offset <= len {
        let index = (current + len - offset) % len;
        if matches!(MENU_ENTRIES[index].action, MenuAction::Mode(_)) {
            game.menu_selection = index;
            return;
        }
        offset += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Difficulty, Theme, menu_window_start_for_len};

    fn make_game() -> Game {
        Game::new(60, 60, false, 'x', Theme::Classic, Difficulty::Normal)
    }

    #[test]
    fn playable_navigation_skips_non_mode_actions_and_bounds_the_window() {
        let entries = playable_menu_entries();
        assert_ne!(entries, []);
        assert!(entries.len() < MENU_ENTRIES.len());
        assert!(entries.iter().all(|(_, entry)| matches!(entry.action, MenuAction::Mode(_))));

        let first_non_mode = MENU_ENTRIES
            .iter()
            .position(|entry| !matches!(entry.action, MenuAction::Mode(_)))
            .expect("non-mode actions should exist");
        let next_mode = entries
            .iter()
            .find(|(index, _)| *index > first_non_mode)
            .map(|(index, _)| *index)
            .expect("a mode should follow the non-mode block");
        let mut game = make_game();
        game.menu_selection = first_non_mode - 1;
        select_next_playable_menu_entry(&mut game);
        assert_eq!(game.menu_selection, next_mode);
        select_previous_playable_menu_entry(&mut game);
        assert_eq!(game.menu_selection, first_non_mode - 1);

        let last_playable = entries.last().map(|(index, _)| *index).unwrap_or(0);
        game.menu_selection = last_playable;
        select_next_playable_menu_entry(&mut game);
        assert_eq!(game.menu_selection, 0);
        select_previous_playable_menu_entry(&mut game);
        assert_eq!(game.menu_selection, last_playable);

        let selected_position = entries.len() - 1;
        let start = menu_window_start_for_len(selected_position, 9, entries.len());
        assert!(start <= selected_position);
        assert!(selected_position < start + 9);
        assert_eq!(menu_window_start_for_len(0, 0, entries.len()), 0);
        assert_eq!(menu_window_start_for_len(0, 9, 0), 0);
    }
}
