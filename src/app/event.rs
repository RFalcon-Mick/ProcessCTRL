use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::app::state::{App, Mode, SortKey, SIGNAL_OPTIONS};

impl App {
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        // Ctrl+C always quits
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return true;
        }

        match self.mode {
            Mode::List => self.handle_list_key(key),
            Mode::Detail => self.handle_detail_key(key),
            Mode::Search => self.handle_search_key(key),
            Mode::Signal => self.handle_signal_key(key),
        }

        self.should_quit
    }

    fn handle_list_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::PageUp => self.page_up(),
            KeyCode::PageDown => self.page_down(),
            KeyCode::Home => self.selected_index = 0,
            KeyCode::End => {
                if !self.filtered_indices.is_empty() {
                    self.selected_index = self.filtered_indices.len() - 1;
                }
            }
            KeyCode::Enter => self.enter_detail(),
            KeyCode::Char('/') => self.enter_search(),
            KeyCode::Char('1') => self.cycle_sort(SortKey::Cpu),
            KeyCode::Char('2') => self.cycle_sort(SortKey::Mem),
            KeyCode::Char('3') => self.cycle_sort(SortKey::IoRead),
            KeyCode::Char('4') => self.cycle_sort(SortKey::Pid),
            KeyCode::Char('K') => self.enter_signal(),
            KeyCode::Char('r') => { /* next tick refreshes */ }
            _ => {}
        }
    }

    fn handle_detail_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.exit_detail(),
            KeyCode::Up => self.detail_focus = self.detail_focus.prev(),
            KeyCode::Down => self.detail_focus = self.detail_focus.next(),
            KeyCode::Left => self.detail_adjust_left(),
            KeyCode::Right => self.detail_adjust_right(),
            KeyCode::Enter => self.detail_apply(),
            KeyCode::Char('K') => self.enter_signal(),
            _ => {}
        }
    }

    fn handle_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.exit_search(),
            KeyCode::Enter => self.apply_search(),
            KeyCode::Backspace => {
                self.search_query.pop();
                self.update_filter();
                self.selected_index = 0;
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.update_filter();
                self.selected_index = 0;
            }
            _ => {}
        }
    }

    fn handle_signal_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.exit_signal(),
            KeyCode::Up => {
                if self.signal_index > 0 {
                    self.signal_index -= 1;
                }
            }
            KeyCode::Down => {
                if self.signal_index < SIGNAL_OPTIONS.len() - 1 {
                    self.signal_index += 1;
                }
            }
            KeyCode::Enter => self.send_selected_signal(),
            _ => {}
        }
    }
}
