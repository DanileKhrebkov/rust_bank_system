use bank_system::transaction::{Deposit, Transaction, Transfer, Withdraw};
use bank_system::{BankError, Name, Result, Storage};
use std::io::{self, BufRead, Write};

fn main() {
    if let Err(e) = run() {
        eprintln!("Ошибка: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut storage = Storage::load_data("balance.csv")?;

    println!("=== Bank CLI Utils ===");
    println!("Команды:");
    println!("  add <name> <balance>        - добавить пользователя");
    println!("  remove <name>               - удалить пользователя");
    println!("  deposit <name> <amount>     - пополнить баланс");
    println!("  withdraw <name> <amount>    - снять со счёта");
    println!("  transfer <from> <to> <amount> - перевести деньги");
    println!("  balance <name>              - показать баланс");
    println!("  list                        - показать всех пользователей");
    println!("  exit                        - выйти");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        stdout.flush().unwrap();

        let mut input = String::new();
        if stdin.lock().read_line(&mut input).unwrap() == 0 {
            break;
        }

        let args: Vec<&str> = input.trim().split_whitespace().collect();
        if args.is_empty() {
            continue;
        }

        match args[0] {
            "add" => {
                if args.len() != 3 {
                    println!("Пример: add John 100");
                    continue;
                }
                let name: Name = args[1].to_string();
                let balance: i64 = match args[2].parse() {
                    Ok(b) => b,
                    Err(_) => {
                        println!("Сумма должна быть числом");
                        continue;
                    }
                };
                match storage.add_user(name.clone()) {
                    Ok(_) => {
                        let deposit = Deposit {
                            account: name.clone(),
                            amount: balance,
                        };
                        if let Err(e) = deposit.apply(&mut storage) {
                            println!("Ошибка при добавлении баланса: {:?}", e);
                        } else {
                            println!("Пользователь {} добавлен с балансом {}", name, balance);
                        }
                        storage.save("balance.csv")?;
                    }
                    Err(BankError::UserNotFound(_)) => {
                        println!("Пользователь {} уже существует", name);
                    }
                    Err(e) => return Err(e),
                }
            }
            "remove" => {
                if args.len() != 2 {
                    println!("Пример: remove John");
                    continue;
                }
                let name = args[1];
                match storage.remove_user(&name.to_string()) {
                    Ok(_) => {
                        println!("Пользователь {} удалён", name);
                        storage.save("balance.csv")?;
                    }
                    Err(BankError::UserNotFound(_)) => {
                        println!("Пользователь {} не найден", name);
                    }
                    Err(e) => return Err(e),
                }
            }
            "deposit" => {
                if args.len() != 3 {
                    println!("Пример: deposit John 100");
                    continue;
                }
                let name = args[1].to_string();
                let amount: i64 = match args[2].parse() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Сумма должна быть числом");
                        continue;
                    }
                };

                let tx = Deposit {
                    account: name.clone(),
                    amount,
                };
                match tx.apply(&mut storage) {
                    Ok(_) => {
                        println!("Транзакция: депозит {} на {}", name, amount);
                        storage.save("balance.csv")?;
                    }
                    Err(e) => println!("Ошибка транзакции: {:?}", e),
                }
            }
            "withdraw" => {
                if args.len() != 3 {
                    println!("Пример: withdraw John 100");
                    continue;
                }
                let name = args[1].to_string();
                let amount: i64 = match args[2].parse() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Сумма должна быть числом");
                        continue;
                    }
                };

                let tx = Withdraw {
                    account: name.clone(),
                    amount,
                };
                match tx.apply(&mut storage) {
                    Ok(_) => {
                        println!("Транзакция: снятие {} со счёта {}", amount, name);
                        storage.save("balance.csv")?;
                    }
                    Err(e) => println!("Ошибка транзакции: {:?}", e),
                }
            }
            "transfer" => {
                if args.len() != 4 {
                    println!("Пример: transfer Alice Bob 100");
                    continue;
                }
                let from = args[1].to_string();
                let to = args[2].to_string();
                let amount: i64 = match args[3].parse() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Сумма должна быть числом");
                        continue;
                    }
                };

                let tx = Transfer {
                    from: from.clone(),
                    to: to.clone(),
                    amount,
                };
                match tx.apply(&mut storage) {
                    Ok(_) => {
                        println!("Транзакция: перевод {} от {} к {}", amount, from, to);
                        storage.save("balance.csv")?;
                    }
                    Err(e) => println!("Ошибка транзакции: {:?}", e),
                }
            }
            "balance" => {
                if args.len() != 2 {
                    println!("Пример: balance John");
                    continue;
                }
                let name = args[1].to_string();
                match storage.get_balance(&name) {
                    Ok(b) => println!("Баланс пользователя {}: {}", name, b),
                    Err(e) => println!("Ошибка: {}", e),
                }
            }
            "list" => {
                let users = storage.get_all();
                if users.is_empty() {
                    println!("Нет пользователей в системе");
                } else {
                    println!("=== Список пользователей ===");
                    for (name, balance) in &users {
                        println!("  {}: {} рублей", name, balance);
                    }
                    println!("===========================");
                    println!("Всего пользователей: {}", users.len());
                }
            }
            "exit" => break,
            _ => println!("Неизвестная команда. Доступные: add, remove, deposit, withdraw, transfer, balance, exit"),
        }
    }

    println!("Выход из CLI, все изменения сохранены.");
    Ok(())
}
