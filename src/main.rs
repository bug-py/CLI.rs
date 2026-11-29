mod command;
use std::io::{stdout,stdin,Write};

fn main() {
    let mut input=String::new();
    loop{
        print!("    >> ");

        stdout()
            .flush()
            .expect("Failed to flush");

        input.clear();

        stdin()
            .read_line(&mut input)
            .expect("Failed to read");
        
        let mut line :Vec<&str>=input.trim().split_whitespace().collect();
        if line.len()==0 { continue; }

        match command::command_map().get(line.remove(0)){
            Some(command) => command.execute(line),
            None => println!("Command not found"),
        }
        
    }

}
