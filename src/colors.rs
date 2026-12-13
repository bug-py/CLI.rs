use std::io::{stdout,Write};
pub enum Color{
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Purple,
    Cyan,
    White,
    Default,
}
impl Color{
    pub fn str_to_color(color:&str) -> Result<Color,()>{
        let color = match color.to_uppercase().as_str() {
            "BLACK" | "0" => Color::Black,
            "RED" | "1" => Color::Red,
            "GREEN" | "2" =>Color::Green,
            "YELLOW" | "3" =>Color::Yellow,
            "BLUE" | "4" => Color::Blue,
            "PURPLE" | "5" => Color::Purple,
            "CYAN" | "6" => Color::Cyan,
            "WHITE" | "7" => Color::White,
            "DEFAULT" => Color::Default,
            _ => return Err(()),
        };
        Ok(color)
    }

    pub fn fg_color(&self){
        let fg =match self {
            Color::Black => "\x1b[30m",
            Color::Red => "\x1b[31m",
            Color::Green => "\x1b[32m",
            Color::Yellow => "\x1b[33m",
            Color::Blue => "\x1b[34m",
            Color::Purple => "\x1b[35m",
            Color::Cyan => "\x1b[36m",
            Color::White  | Color::Default => "\x1b[37m",
            

        };
        print!("{}",fg);
        stdout()
            .flush()
            .expect("Failed to flush");
    }
    pub fn bg_color(&self){
        let bg=match self{
            Color::Black | Color::Default => "\x1b[40m",
            Color::Red => "\x1b[41m",
            Color::Green => "\x1b[42m",
            Color::Yellow => "\x1b[43m",
            Color::Blue => "\x1b[44m",
            Color::Purple => "\x1b[45m",
            Color::Cyan => "\x1b[46m",
            Color::White => "\x1b[47m",
        };
        print!("{}",bg);
        stdout()
            .flush()
            .expect("Failed to flush");
    }
    

}
pub enum TerminalCommand{
    ResetColor,
    Clear,
}

impl TerminalCommand{
    pub fn execute(&self){
        let command = match self {
            TerminalCommand::ResetColor => "\x1b[m",
            TerminalCommand::Clear => "\x1b[2J\x1b[3J\x1b[H",
        };
        print!("{}",command);
        stdout()
            .flush()
            .expect("Failed to flush");
    }
}
