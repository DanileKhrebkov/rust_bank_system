use bank_system::{analytics::Analytics, Balance, OpKind, Storage};

fn main() {
    let mut storage = Storage::new();
    
    let mut dad_balance = Balance::new();
    dad_balance.last_ops = vec![
        OpKind::Deposit(200000),
        OpKind::Withdraw(100000),
        OpKind::Deposit(50000),
    ];
    dad_balance.amount = 150000;
    
    let mut mom_balance = Balance::new();
    mom_balance.last_ops = vec![
        OpKind::Deposit(120000),
        OpKind::Withdraw(50000),
        OpKind::Withdraw(20000),
        OpKind::Deposit(30000),
    ];
    mom_balance.amount = 80000;
    
    let mut son_balance = Balance::new();
    son_balance.last_ops = vec![
        OpKind::Deposit(5000),
        OpKind::Withdraw(500),
        OpKind::Withdraw(1000),
        OpKind::Withdraw(700),
        OpKind::Deposit(2000),
    ];
    son_balance.amount = 4800;
    
    storage.accounts.insert("Dad".to_string(), dad_balance);
    storage.accounts.insert("Mom".to_string(), mom_balance);
    storage.accounts.insert("Son".to_string(), son_balance);
    
    println!("=== Банковская аналитика ===");
    
    match Analytics::find_best_profit_ratio(&storage) {
        Ok((name, factor)) => println!("Лучший коэффициент прибыли: {} с показателем {:.2}", name, factor),
        Err(e) => println!("Ошибка при поиске лучшего коэффициента: {}", e),
    }
    
    match Analytics::find_worst_profit_ratio(&storage) {
        Ok((name, factor)) => println!("Худший коэффициент прибыли: {} с показателем {:.2}", name, factor),
        Err(e) => println!("Ошибка при поиске худшего коэффициента: {}", e),
    }
    
    println!("Общий баланс всех пользователей: {}", Analytics::get_total_balance(&storage));
    println!("Средний баланс: {:.2}", Analytics::get_average_balance(&storage));
    
    if let Some((name, count)) = Analytics::get_most_active_user(&storage) {
        println!("Самый активный пользователь: {} ({} операций)", name, count);
    }
    
    let negative_users = Analytics::get_users_with_negative_flow(&storage);
    if !negative_users.is_empty() {
        println!("Пользователи с отрицательным денежным потоком:");
        for (name, flow) in negative_users {
            println!("  {}: {} рублей", name, flow);
        }
    }
}