use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, enable_raw_mode, disable_raw_mode, size};
use crossterm::style::{Print};
use std::io;
use std::fmt::Display;


pub fn enter_alternate_screen() -> Result<(), std::io::Error>{
    enable_raw_mode().unwrap();
    execute!(io::stdout(), EnterAlternateScreen)?;
    Ok(())
}

pub fn leave_alternate_screen() -> Result<(), std::io::Error>{
    disable_raw_mode().unwrap();
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}

pub fn clear_current_line() -> Result<(), std::io::Error> {
    execute!(io::stdout(), Clear(ClearType::CurrentLine))?;
    Ok(())
}

pub fn move_cursor_to(row: u16, column: u16) -> Result<(), std::io::Error> {
    execute!(io::stdout(), MoveTo(column, row))?;
    Ok(())
}

pub fn get_size() -> (u16, u16) {
    size().unwrap()
}

pub fn print<T: Display>(input_str: T) -> Result<(), std::io::Error> {
    execute!(io::stdout(), Print(input_str))?;
    Ok(())
}
