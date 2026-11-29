use std::process;
use std::collections::HashMap;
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
    
        if self.variadic {
            if self.argc > argc{
                println!("ERROR");
                return;
            }
        }else{
            if self.argc != argc{
                println!("ERROR");
                return;
            }

        }
        (self.func)(args);
    }
}

pub const QUIT:Command=Command { name:"QUIT",help:"QUIT",func : quit,argc:0,variadic:false };
pub const HELP:Command=Command { name:"HELP",help:"HELP",func :help, argc:1,variadic:false};
pub const CALC:Command=Command {name:"CALC",help:"CALC",func : calc,argc:1,variadic:true};
pub fn command_map() -> HashMap<&'static str,Command> {
    return HashMap::from([
        (QUIT.name, QUIT),
        (HELP.name, HELP),
        (CALC.name,CALC)
        ])
}
fn calc(args:Vec<&str>){
    let argc=args.len();
    if argc%2==0 {
        println!("PARSING ERROR");
        return;
    }
    let mut acc :f64= match args[0].parse() {
        Ok(number) => number,
        Err(_) =>{
            println!("PARSING ERROR");
            return;
        },
    };
    for i in 0..(argc-1)/2 {
        let operand=args[2*i+2];

        let number:f64 = match operand.parse(){
            Ok(n) => n,
            Err(_) =>{
                println!("PARSING ERROR");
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
                    println!("Error division zero");
                    return;
                }
                acc%=number
            },
            _ => {
                println!("Operator invalid");
                return;
            },
        };
       
    }
    println!("RESULT : {}",acc);

}
fn help(args:Vec<&str>){
    match command_map().get(args[0]){
        Some(command) => println!("{}",command.help),
        None => println!("'Not exist command '{}'",args[1]),
    }
}
fn quit(_args:Vec<&str>) {
    process::exit(0);
}
