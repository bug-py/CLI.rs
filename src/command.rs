use std::process;
use std::collections::HashMap;
pub struct Command{
    pub name : &'static str,
    pub help : &'static str,
    pub func : fn(usize,Vec<&str>),
    argc : usize,
    variadic : bool,
}
impl Command{
    pub fn execute(&self,args:Vec<&str>) {
        let argc:usize =args.len()-1;
    
        if self.variadic {
            if self.argc < argc{
                println!("ERROR");
                return;
            }
        }else{
            if self.argc != argc{
                println!("ERROR");
                return;
            }

        }
        (self.func)(argc,args);
    }
}

pub const QUIT:Command=Command { name:"QUIT",help:"QUIT",func : quit,argc:0,variadic:false };
pub const HELP:Command=Command { name:"HELP",help:"HELP",func :help, argc:1,variadic:false};

pub fn command_map() -> HashMap<&'static str,Command> {
    return HashMap::from([
        (QUIT.name, QUIT),
        (HELP.name, HELP)
        ])
}

fn help(_argc:usize,args:Vec<&str>){
    match command_map().get(args[1]){
        Some(command) => println!("{}",command.help),
        None => println!("'Not exist command '{}'",args[1]),
    }
}
fn quit( _argc:usize,_args:Vec<&str>) {
    process::exit(0);
}
