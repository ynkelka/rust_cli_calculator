// https://doc.rust-lang.org/book/title-page.html

use std::io;
fn main() {
    println!("Enter a number, an operator (+,-,/,*) and another number separated by spaces\n ex:\n 1 + 3");
    let mut cmd: String = String::new();
    io::stdin().read_line(&mut cmd).expect("Failed to read line");
    println!("You typed {cmd}");
    let iter: Vec<&str> = cmd.trim().split(" ").collect();
    if iter.len() != 3{
        println!("Invalid format");
        return;
    }

    let first: f64 = match (*iter[0]).parse() {
        Ok(num) => num,
        Err(_) => { 
            println!("Invalid first number");
            return;
        }
    };

    let operator = iter[1];

    let second: f64 = match (*iter[2]).parse(){
        Ok(num) => num,
        Err(_) => {
            println!("Invalid second number");
            return;
        }
    };

    match operator {
        "+" => {
            let result = first + second;
            println!("result is {result}");
        },
        "-" => {
            let result = first - second;
            println!("result is {result}");
        },
        "*" => {
            let result = first * second;
            println!("result is {result}");
        },
        "/" => {
            let result = first / second;
            println!("result is {result}");
        }
        _ => {
            println!("Invalid operator");
        }
    }
}

