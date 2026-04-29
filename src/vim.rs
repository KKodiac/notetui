use tui_textarea::{CursorMove, Input, Key, TextArea};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VimMode {
    #[default]
    Normal,
    Insert,
    Visual,
    Operator(char),
    Command,
}

#[derive(Debug)]
pub enum Transition {
    Nop,
    Mode(VimMode),
    Save,
    Quit,
}

pub struct Vim {
    pub mode: VimMode,
    pub cmd_buf: String,
}

impl Vim {
    pub fn new(mode: VimMode) -> Self {
        Self { mode, cmd_buf: String::new() }
    }

    pub fn transition(&mut self, input: Input, textarea: &mut TextArea<'_>) -> Transition {
        if input.key == Key::Null {
            return Transition::Nop;
        }

        let t = match self.mode {
            VimMode::Normal => self.normal(input, textarea),
            VimMode::Insert => self.insert(input, textarea),
            VimMode::Visual => self.visual(input, textarea),
            VimMode::Operator(op) => self.operator(op, input, textarea),
            VimMode::Command => self.command(input),
        };

        if let Transition::Mode(mode) = &t {
            self.mode = *mode;
        }

        t
    }

    fn normal(&mut self, input: Input, textarea: &mut TextArea<'_>) -> Transition {
        match input {
            // movement
            Input { key: Key::Char('h'), .. } | Input { key: Key::Left, .. } => {
                textarea.move_cursor(CursorMove::Back);
            }
            Input { key: Key::Char('j'), .. } | Input { key: Key::Down, .. } => {
                textarea.move_cursor(CursorMove::Down);
            }
            Input { key: Key::Char('k'), .. } | Input { key: Key::Up, .. } => {
                textarea.move_cursor(CursorMove::Up);
            }
            Input { key: Key::Char('l'), .. } | Input { key: Key::Right, .. } => {
                textarea.move_cursor(CursorMove::Forward);
            }
            Input { key: Key::Char('w'), .. } => textarea.move_cursor(CursorMove::WordForward),
            Input { key: Key::Char('b'), .. } => textarea.move_cursor(CursorMove::WordBack),
            Input { key: Key::Char('e'), ctrl: false, .. } => {
                textarea.move_cursor(CursorMove::WordEnd)
            }
            Input { key: Key::Char('0'), .. } => textarea.move_cursor(CursorMove::Head),
            Input { key: Key::Char('^'), .. } => textarea.move_cursor(CursorMove::Head),
            Input { key: Key::Char('$'), .. } => textarea.move_cursor(CursorMove::End),
            Input { key: Key::Char('G'), .. } => textarea.move_cursor(CursorMove::Bottom),
            Input { key: Key::Char('g'), .. } => {
                // gg — handled by entering Operator('g') state
                self.mode = VimMode::Operator('g');
                return Transition::Nop;
            }

            // enter insert
            Input { key: Key::Char('i'), .. } => return Transition::Mode(VimMode::Insert),
            Input { key: Key::Char('I'), .. } => {
                textarea.move_cursor(CursorMove::Head);
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('a'), .. } => {
                textarea.move_cursor(CursorMove::Forward);
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('A'), .. } => {
                textarea.move_cursor(CursorMove::End);
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('o'), .. } => {
                textarea.move_cursor(CursorMove::End);
                textarea.insert_newline();
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('O'), .. } => {
                textarea.move_cursor(CursorMove::Head);
                textarea.insert_newline();
                textarea.move_cursor(CursorMove::Up);
                return Transition::Mode(VimMode::Insert);
            }

            // enter visual
            Input { key: Key::Char('v'), .. } => {
                textarea.start_selection();
                return Transition::Mode(VimMode::Visual);
            }
            Input { key: Key::Char('V'), .. } => {
                textarea.move_cursor(CursorMove::Head);
                textarea.start_selection();
                textarea.move_cursor(CursorMove::End);
                return Transition::Mode(VimMode::Visual);
            }

            // edit
            Input { key: Key::Char('x'), .. } => {
                textarea.delete_next_char();
            }
            Input { key: Key::Char('X'), .. } => {
                textarea.delete_char();
            }
            Input { key: Key::Char('D'), .. } => {
                textarea.delete_line_by_end();
            }
            Input { key: Key::Char('C'), .. } => {
                textarea.delete_line_by_end();
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('s'), .. } => {
                textarea.delete_next_char();
                return Transition::Mode(VimMode::Insert);
            }
            Input { key: Key::Char('d'), ctrl: false, .. } => {
                self.mode = VimMode::Operator('d');
                return Transition::Nop;
            }
            Input { key: Key::Char('y'), ctrl: false, .. } => {
                self.mode = VimMode::Operator('y');
                return Transition::Nop;
            }
            Input { key: Key::Char('c'), ctrl: false, .. } => {
                self.mode = VimMode::Operator('c');
                return Transition::Nop;
            }
            Input { key: Key::Char('p'), .. } => {
                textarea.paste();
            }
            Input { key: Key::Char('P'), .. } => {
                textarea.move_cursor(CursorMove::Back);
                textarea.paste();
            }

            // undo/redo
            Input { key: Key::Char('u'), ctrl: false, .. } => {
                textarea.undo();
            }
            Input { key: Key::Char('r'), ctrl: true, .. } => {
                textarea.redo();
            }

            // command-line mode
            Input { key: Key::Char(':'), .. } => {
                self.cmd_buf.clear();
                self.mode = VimMode::Command;
                return Transition::Mode(VimMode::Command);
            }

            // quit — ZZ
            Input { key: Key::Char('Z'), .. } => {
                self.mode = VimMode::Operator('Z');
                return Transition::Nop;
            }

            _ => {}
        }
        Transition::Nop
    }

    fn insert(&mut self, input: Input, textarea: &mut TextArea<'_>) -> Transition {
        match input {
            Input { key: Key::Esc, .. }
            | Input { key: Key::Char('['), ctrl: true, .. }
            | Input { key: Key::Char('c'), ctrl: true, .. } => {
                textarea.move_cursor(CursorMove::Back);
                return Transition::Mode(VimMode::Normal);
            }
            input => {
                textarea.input(input);
            }
        }
        Transition::Nop
    }

    fn visual(&mut self, input: Input, textarea: &mut TextArea<'_>) -> Transition {
        match input {
            Input { key: Key::Esc, .. } | Input { key: Key::Char('['), ctrl: true, .. } => {
                textarea.cancel_selection();
                return Transition::Mode(VimMode::Normal);
            }
            // movement extends selection
            Input { key: Key::Char('h'), .. } | Input { key: Key::Left, .. } => {
                textarea.move_cursor(CursorMove::Back);
            }
            Input { key: Key::Char('j'), .. } | Input { key: Key::Down, .. } => {
                textarea.move_cursor(CursorMove::Down);
            }
            Input { key: Key::Char('k'), .. } | Input { key: Key::Up, .. } => {
                textarea.move_cursor(CursorMove::Up);
            }
            Input { key: Key::Char('l'), .. } | Input { key: Key::Right, .. } => {
                textarea.move_cursor(CursorMove::Forward);
            }
            Input { key: Key::Char('w'), .. } => textarea.move_cursor(CursorMove::WordForward),
            Input { key: Key::Char('b'), .. } => textarea.move_cursor(CursorMove::WordBack),
            Input { key: Key::Char('e'), .. } => textarea.move_cursor(CursorMove::WordEnd),
            Input { key: Key::Char('0'), .. } | Input { key: Key::Char('^'), .. } => {
                textarea.move_cursor(CursorMove::Head)
            }
            Input { key: Key::Char('$'), .. } => textarea.move_cursor(CursorMove::End),
            Input { key: Key::Char('G'), .. } => textarea.move_cursor(CursorMove::Bottom),
            // operators on selection
            Input { key: Key::Char('d'), .. } | Input { key: Key::Char('x'), .. } => {
                textarea.cut();
                return Transition::Mode(VimMode::Normal);
            }
            Input { key: Key::Char('y'), .. } => {
                textarea.copy();
                return Transition::Mode(VimMode::Normal);
            }
            Input { key: Key::Char('c'), .. } => {
                textarea.cut();
                return Transition::Mode(VimMode::Insert);
            }
            _ => {}
        }
        Transition::Nop
    }

    fn operator(&mut self, op: char, input: Input, textarea: &mut TextArea<'_>) -> Transition {
        self.mode = VimMode::Normal;
        match (op, input) {
            // gg — go to top
            ('g', Input { key: Key::Char('g'), .. }) => {
                textarea.move_cursor(CursorMove::Top);
            }
            // dd — delete line
            ('d', Input { key: Key::Char('d'), .. }) => {
                textarea.move_cursor(CursorMove::Head);
                textarea.delete_line_by_end();
                textarea.delete_next_char(); // remove newline
            }
            // yy — yank line
            ('y', Input { key: Key::Char('y'), .. }) => {
                textarea.move_cursor(CursorMove::Head);
                textarea.start_selection();
                textarea.move_cursor(CursorMove::End);
                textarea.copy();
                textarea.cancel_selection();
            }
            // cc — change line
            ('c', Input { key: Key::Char('c'), .. }) => {
                textarea.move_cursor(CursorMove::Head);
                textarea.delete_line_by_end();
                return Transition::Mode(VimMode::Insert);
            }
            // ZZ — save and quit
            ('Z', Input { key: Key::Char('Z'), .. }) => {
                return Transition::Quit;
            }
            // dw, de, db
            ('d', Input { key: Key::Char('w'), .. }) => {
                textarea.start_selection();
                textarea.move_cursor(CursorMove::WordForward);
                textarea.cut();
                textarea.cancel_selection();
            }
            ('d', Input { key: Key::Char('e'), .. }) => {
                textarea.start_selection();
                textarea.move_cursor(CursorMove::WordEnd);
                textarea.move_cursor(CursorMove::Forward);
                textarea.cut();
                textarea.cancel_selection();
            }
            // cw
            ('c', Input { key: Key::Char('w'), .. }) => {
                textarea.start_selection();
                textarea.move_cursor(CursorMove::WordForward);
                textarea.cut();
                textarea.cancel_selection();
                return Transition::Mode(VimMode::Insert);
            }
            _ => {}
        }
        Transition::Nop
    }

    fn command(&mut self, input: Input) -> Transition {
        match input {
            Input { key: Key::Esc, .. } => {
                self.cmd_buf.clear();
                self.mode = VimMode::Normal;
                return Transition::Mode(VimMode::Normal);
            }
            Input { key: Key::Enter, .. } => {
                let cmd = self.cmd_buf.trim().to_string();
                self.cmd_buf.clear();
                self.mode = VimMode::Normal;
                return match cmd.as_str() {
                    "w" => Transition::Save,
                    "wq" | "wq!" | "x" => Transition::Quit,
                    "q" | "q!" => Transition::Quit,
                    _ => Transition::Mode(VimMode::Normal),
                };
            }
            Input { key: Key::Backspace, .. } => {
                self.cmd_buf.pop();
                if self.cmd_buf.is_empty() {
                    self.mode = VimMode::Normal;
                    return Transition::Mode(VimMode::Normal);
                }
            }
            Input { key: Key::Char(c), .. } => {
                self.cmd_buf.push(c);
            }
            _ => {}
        }
        Transition::Nop
    }
}
