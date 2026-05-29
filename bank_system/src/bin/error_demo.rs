use bank_system::{analytics::Analytics, Storage};

fn main() {
    println!("=== Демонстрация обработки ошибок ===\n");
    
    println!("1. Использование if let для безопасной обработки:");
    let empty_storage = Storage::new();
    
    match Analytics::find_best_profit_ratio(&empty_storage) {
        Ok((name, factor)) => println!("   Лучший коэффициент у пользователя: {} ({:.2})", name, factor),
        Err(e) => println!("   Ошибка: {}", e),
    }
    
    println!("\n2. Обработка ошибок при загрузке:");
    match Storage::load_data("nonexistent.csv") {
        Ok(storage) => {
            println!("   Файл загружен успешно");
            match Analytics::find_best_profit_ratio(&storage) {
                Ok((name, factor)) => println!("   Лучший коэффициент: {} ({:.2})", name, factor),
                Err(e) => println!("   Ошибка анализа: {}", e),
            }
        }
        Err(e) => println!("   Ошибка при загрузке: {}", e),
    }
    
    println!("\n3. Демонстрация разных типов ошибок:");
    let mut storage = Storage::new();
    let _ = storage.add_user("Alice".to_string());
    
    if let Err(e) = storage.get_balance(&"Bob".to_string()) {
        println!("   {}", e);
    }
    
    if let Err(e) = storage.withdraw(&"Alice".to_string(), 1000) {
        println!("   {}", e);
    }
    
    if let Err(e) = storage.deposit(&"Alice".to_string(), -50) {
        println!("   {}", e);
    }
    
    println!("\n4. Использование оператора ? для проброса ошибок:");
    match process_bank_operations() {
        Ok(_) => println!("   Все операции выполнены успешно"),
        Err(e) => println!("   Ошибка: {}", e),
    }
}

fn process_bank_operations() -> Result<(), bank_system::BankError> {
    let mut storage = Storage::load_data("balance.csv")?;
    storage.deposit(&"John".to_string(), 100)?;
    storage.withdraw(&"John".to_string(), 50)?;
    storage.save("balance.csv")?;
    Ok(())
}