use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead};
use std::path::Path;

pub mod analytics;
pub mod error;
pub mod transaction;

pub use error::{BankError, Result};

pub type Name = String;
pub type BalanceAmount = i64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpKind {
    Deposit(u64),
    Withdraw(u64),
    CloseAccount,
}

#[derive(Debug, Clone)]
pub struct Balance {
    pub amount: i64,
    pub last_ops: Vec<OpKind>,
}

impl Balance {
    pub fn new() -> Self {
        Balance {
            amount: 0,
            last_ops: Vec::new(),
        }
    }

    pub fn process<'a>(&mut self, ops: &[&'a OpKind]) -> Vec<&'a OpKind> {
        let mut remaining = ops.iter();
        let mut bad_ops = Vec::new();
        
        for op in &mut remaining {
            match op {
                OpKind::Deposit(value) => {
                    self.amount += *value as i64;
                    self.last_ops.push(OpKind::Deposit(*value));
                }
                OpKind::Withdraw(value) if self.amount >= *value as i64 => {
                    self.amount -= *value as i64;
                    self.last_ops.push(OpKind::Withdraw(*value));
                }
                OpKind::Withdraw(_) => {
                    bad_ops.push(*op);
                    bad_ops.extend(remaining.map(|x| *x));
                    return bad_ops;
                }
                OpKind::CloseAccount => {
                    self.last_ops.push(OpKind::CloseAccount);
                    bad_ops.extend(remaining.map(|x| *x));
                    return bad_ops;
                }
            }
        }
        
        bad_ops
    }

    pub fn get_total_deposits(&self) -> u64 {
        self.last_ops.iter()
            .filter_map(|op| match op {
                OpKind::Deposit(value) => Some(*value),
                _ => None,
            })
            .sum()
    }

    pub fn get_total_withdraws(&self) -> u64 {
        self.last_ops.iter()
            .filter_map(|op| match op {
                OpKind::Withdraw(value) => Some(*value),
                _ => None,
            })
            .sum()
    }
}

pub struct Storage {
    pub accounts: HashMap<Name, Balance>,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            accounts: HashMap::new(),
        }
    }

    pub fn load_data(file: &str) -> Result<Storage> {
        let mut storage = Storage::new();

        if Path::new(file).exists() {
            let file = fs::File::open(file)?;
            let reader = io::BufReader::new(file);

            for line in reader.lines() {
                let line = line?;
                let parts: Vec<&str> = line.trim().split(',').collect();

                if parts.len() == 2 {
                    let name = parts[0].to_string();
                    let balance: i64 = parts[1].parse()?;
                    
                    let mut user_balance = Balance::new();
                    user_balance.amount = balance;
                    storage.accounts.insert(name, user_balance);
                }
            }
        } else {
            for u in ["John", "Alice", "Bob", "Vasya"] {
                let mut balance = Balance::new();
                balance.amount = 0;
                storage.accounts.insert(u.to_string(), balance);
            }
        }

        Ok(storage)
    }

    pub fn save(&self, file: &str) -> Result<()> {
        let mut data = String::new();

        for (name, balance) in &self.accounts {
            data.push_str(&format!("{},{}\n", name, balance.amount));
        }

        fs::write(file, data)?;
        Ok(())
    }

    pub fn add_user(&mut self, name: Name) -> Result<BalanceAmount> {
        if self.accounts.contains_key(&name) {
            Err(BankError::UserNotFound(name))
        } else {
            self.accounts.insert(name, Balance::new());
            Ok(0)
        }
    }

    pub fn remove_user(&mut self, name: &Name) -> Result<BalanceAmount> {
        self.accounts.remove(name)
            .map(|b| b.amount)
            .ok_or_else(|| BankError::UserNotFound(name.clone()))
    }

    pub fn get_balance(&self, name: &Name) -> Result<BalanceAmount> {
        self.accounts.get(name)
            .map(|b| b.amount)
            .ok_or_else(|| BankError::UserNotFound(name.clone()))
    }

    pub fn deposit(&mut self, name: &Name, amount: BalanceAmount) -> Result<()> {
        if amount <= 0 {
            return Err(BankError::InvalidAmount("Сумма должна быть положительной".into()));
        }
        
        if let Some(balance) = self.accounts.get_mut(name) {
            balance.amount += amount;
            balance.last_ops.push(OpKind::Deposit(amount as u64));
            Ok(())
        } else {
            Err(BankError::UserNotFound(name.clone()))
        }
    }

    pub fn withdraw(&mut self, name: &Name, amount: BalanceAmount) -> Result<()> {
        if amount <= 0 {
            return Err(BankError::InvalidAmount("Сумма должна быть положительной".into()));
        }
        
        if let Some(balance) = self.accounts.get_mut(name) {
            if balance.amount >= amount {
                balance.amount -= amount;
                balance.last_ops.push(OpKind::Withdraw(amount as u64));
                Ok(())
            } else {
                Err(BankError::InsufficientFunds {
                    user: name.clone(),
                    balance: balance.amount,
                    requested: amount,
                })
            }
        } else {
            Err(BankError::UserNotFound(name.clone()))
        }
    }

    pub fn get_all(&self) -> Vec<(Name, BalanceAmount)> {
        self.accounts.iter().map(|(n, b)| (n.clone(), b.amount)).collect()
    }

    pub fn process_operations<'a>(&mut self, name: &Name, ops: &[&'a OpKind]) -> Vec<&'a OpKind> {
        if let Some(balance) = self.accounts.get_mut(name) {
            balance.process(ops)
        } else {
            ops.to_vec()
        }
    }
}