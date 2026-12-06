use std::io::{self,Write};
use chrono::{DateTime, Utc};
struct Account {
        id : u32 ,
        balance : f64 ,
        name : String,
        createAt : DateTime<Utc> ,
    }

    struct Bank {
        accounts : Vec<Account>,
    }
fn main(){
    let mut cihBank = Bank{
        accounts : Vec::new(),
    };


    let mut input = String::new();
    let mut id:u32 = 0;
    println!("Welcome to CIH Bank ! ");
    loop {
        input.clear();
    println!("1-) Create an account \n2-) Show your balance\n3-) Add amount to your account\n4-) Withdraw amount from your account\n5-) Exit");
    print!("Enter your choice : ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let choice = input.trim().parse().expect("Not a number");
    match choice {
        1 => {
            id+=1;
            create_account(&mut cihBank, id);
        }
        2 => {
            input.clear();
            print!("Enter your account ID : ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input)
            .expect("Failed to read line");
            let id : u32 = input.trim().parse().expect("Not a number");
            show_balance(&cihBank, id);
        }
        3 => {
            input.clear();
            print!("Enter your account ID : ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input).expect("Failed to read line");
            let id : u32 = input.trim().parse().expect("Not a number");
            input.clear();
            print!("Enter the amount to add : ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input).expect("Failed to read line");
            let ammount : f64 = input.trim().parse().expect("Not a number");
            add_ammount(&mut cihBank, id, ammount);
            input.clear();
        }
        4 => {
            input.clear();
            print!("Enter your account ID : ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input).expect("Failed to read line");
            let id : u32 = input.trim().parse().expect("Not a number");
            input.clear();
            print!("Enter the amount to withdraw : ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut input).expect("Failed to read line");
            let ammount : f64 = input.trim().parse().expect("Not a number");
            withdraw_ammount(&mut cihBank, id, ammount);
            input.clear();
        }
        5 => {
            println!("Thank you for using CIH Bank !");
            break;
        }
        _ => {
            println!("Invalid choice !");
        }
    }}
    
 
}

fn create_account(bank : &mut Bank, id: u32){
    let mut input = String::new();
            print!("Enter your name : ");

        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let  name : String = input.trim().to_string();
        let  account  = Account{
            id : id,
            balance : 0.0,
            name : name,
            createAt : Utc::now(),
        };
        bank.accounts.push(account);
        println!("Account created successfully !");

        for account in & bank.accounts {
            println!("Account ID: {}, Name: {}, Balance: {}, Created At: {}", account.id, account.name, account.balance, account.createAt);
        }
        input.clear();
}

fn show_balance(bank:&Bank, id:u32){
    let  balance : f64;
    for account in &bank.accounts {
        if account.id ==id{
            balance = account.balance;
            println!("Your balance is : {}",balance);
            break;
        }
    }
}

fn add_ammount(bank:&mut Bank, id:u32, ammount:f64){
    if ammount <= 0.0 {
        println!("Ammount must be greater than 0 !");
        return;
    }
    for account in &mut bank.accounts {
        if account.id == id{
            account.balance += ammount;
            println!("Ammount added successfully !");
            break;
        }
    }
}

fn withdraw_ammount(bank:&mut Bank, id:u32, ammount:f64){
    if ammount <= 0.0 {
        println!("Ammount must be greater than 0 !");
        return;
    }

    for account in &mut bank.accounts {
        if account.id == id {
            if account.balance < ammount {
                println!("Insufficient balance !");
                break;
            }else{
                account.balance -= ammount;
                println!("Ammount withdrawn successfully !");
                break;
            }
        }
    }
}