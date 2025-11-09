use crossterm::event::{read, Event::Key, KeyCode::Char, KeyModifiers};

mod terminal;

// REPL: Read-eval-print loop
pub fn repl() -> Result<(), std::io::Error> {
    loop {
        let event = read()?;

        if let Key(key_event) = event
            && let Char(letter) = key_event.code {
                terminal::print(letter).unwrap();
                if letter == 'q' && key_event.modifiers == KeyModifiers::CONTROL {
                    break;
                }
            }
    }
    Ok(())
}

pub fn draw_tilde() {
    terminal::move_cursor_to(0, 0).unwrap();

    let (_, rows) = terminal::get_size();
    for _ in 0..rows {
        terminal::print("~\n\r").unwrap();
    }

    terminal::move_cursor_to(0, 0).unwrap();
    terminal::clear_current_line().unwrap();
}

pub fn run() {
    // Initialize
    terminal::enter_alternate_screen().unwrap();
    draw_tilde();

    if let Err(err) = repl() {
        terminal::leave_alternate_screen().unwrap();
        panic!("{err:#?}");
    }

    // Happy exit
    terminal::leave_alternate_screen().unwrap();
    println!("Goodbye! \r");
}
