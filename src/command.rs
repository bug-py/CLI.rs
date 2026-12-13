use std::process;
use std::collections::HashMap;
use crate::colors;
pub struct Command{
    pub name : &'static str,
    pub help : &'static str,
    pub func : fn(Vec<&str>),
    argc : usize,
    variadic : bool,
}
impl Command{
    pub fn execute(&self,args:Vec<&str>) {
        let argc=args.len();
        println!("");
        if self.variadic {
            if self.argc > argc{
                println!("{} requires a minimum of {} arguments",self.name,self.argc);
                println!("You have provided {}\n",argc);
                return;
            }
        }else{
            if self.argc != argc{
                println!("{} expects exactly  {} arguments",self.name,self.argc);
                println!("You have provided {}\n",argc);
                return;
            }

        }
        (self.func)(args);
        println!("");
    }
}

pub const QUIT:Command=Command { name:"QUIT",help:"QUIT",func : quit,argc:0,variadic: true };
pub const HELP:Command=Command { name:"HELP",help:"HELP",func :help, argc:1,variadic:false};
pub const CALC:Command=Command {name:"CALC",help:"CALC",func : calc,argc:1,variadic:true};
pub const CLEAR:Command=Command {name:"CLEAR", help:"CLEAR",func :clear,argc:0,variadic:false};
pub const COLOR:Command=Command {name:"COLOR", help:"CLEAR",func:color,argc:0,variadic:true};
pub fn command_map() -> HashMap<&'static str,Command> {
    return HashMap::from([
        (QUIT.name, QUIT),
        (HELP.name, HELP),
        (CALC.name,CALC),
        (CLEAR.name,CLEAR),
        (COLOR.name,COLOR),
        ])
}
fn calc(args:Vec<&str>){
    let argc=args.len();
    if argc%2==0 {
        println!("Incomplete arguments");
        return;
    }
    let mut acc :f64= match args[0].parse() {
        Ok(number) => number,
        Err(_) =>{
            println!("Parsing error number : {}",args[0]);
            return;
        },
    };
    for i in 0..(argc-1)/2 {
        let operand=args[2*i+2];

        let number:f64 = match operand.parse(){
            Ok(n) => n,
            Err(_) =>{
                println!("Parsing error number : {}",operand);
                return;
            }
        };

        let operator=args[2*i+1];
        match operator {
            "+" => acc+=number,
            "-" => acc-=number,
            "*" => acc*=number,
            "/" => {
                if number==0.0 {
                    println!("Error division zero");
                    return;
                } 
                acc/=number; 
            },
            "%" => {
                if number==0.0 {
                    println!("Error modulo zero");
                    return;
                }
                acc%=number
            },
            _ => {
                println!("Operator invalid {}",operator);
                println!("The valid operators are : + - * / %");
                return;
            },

        };
       
    }
    println!("RESULT : {}",acc);

}
fn help(args:Vec<&str>){
    let command : &str =&args[0].to_uppercase();
    match command_map().get(command){
        Some(command) => println!("{}",command.help),
        None => println!("Not exist command : {}",args[0]),
    }
}
fn color(args:Vec<&str>){
    if args.len()==0{
        colors::TerminalCommand::ResetColor.execute();
    }
    if args.len()>0{
        match colors::Color::str_to_color(args[0]){
            Ok(color) => color.fg_color(),
            Err(_) => {
                println!("colorfg not valid {}",args[0]);
                return;
            },
        };
    }
    if args.len()>1{
        match colors::Color::str_to_color(args[1]){
            Ok(color) => color.bg_color(),
            Err(_) => {
                println!("colorbg not valid {}",args[1]);
                return;
            },
        };
    }
    
}
fn clear(_args:Vec<&str>){
    colors::TerminalCommand::Clear.execute();
}
fn quit(_args:Vec<&str>) {
    process::exit(0);
}
