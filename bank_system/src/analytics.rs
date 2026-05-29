use crate::{BankError, Name, Result, Storage};

pub struct Analytics;

impl Analytics {
    pub fn find_best_profit_ratio(storage: &Storage) -> Result<(Name, f32)> {
        if storage.accounts.is_empty() {
            return Err(BankError::EmptyStorage);
        }

        let mut best_factor = f32::MIN;
        let mut best_name = Name::new();

        for (name, balance) in &storage.accounts {
            let total_deposits = balance.get_total_deposits();
            let total_withdraws = balance.get_total_withdraws();

            if total_withdraws == 0 {
                continue;
            }

            let factor = total_deposits as f32 / total_withdraws as f32;
            
            if factor > best_factor {
                best_factor = factor;
                best_name = name.clone();
            }
        }

        if best_factor == f32::MIN {
            Err(BankError::OperationFailed("Нет данных для анализа".into()))
        } else {
            Ok((best_name, best_factor))
        }
    }

    pub fn find_worst_profit_ratio(storage: &Storage) -> Result<(Name, f32)> {
        if storage.accounts.is_empty() {
            return Err(BankError::EmptyStorage);
        }

        let mut worst_factor = f32::MAX;
        let mut worst_name = Name::new();

        for (name, balance) in &storage.accounts {
            let total_deposits = balance.get_total_deposits();
            let total_withdraws = balance.get_total_withdraws();

            if total_withdraws == 0 {
                continue;
            }

            let factor = total_deposits as f32 / total_withdraws as f32;
            
            if factor < worst_factor {
                worst_factor = factor;
                worst_name = name.clone();
            }
        }

        if worst_factor == f32::MAX {
            Err(BankError::OperationFailed("Нет данных для анализа".into()))
        } else {
            Ok((worst_name, worst_factor))
        }
    }

    pub fn get_total_balance(storage: &Storage) -> i64 {
        storage.accounts.values().map(|b| b.amount).sum()
    }

    pub fn get_average_balance(storage: &Storage) -> f64 {
        if storage.accounts.is_empty() {
            return 0.0;
        }
        
        let total = Self::get_total_balance(storage);
        total as f64 / storage.accounts.len() as f64
    }

    pub fn get_most_active_user(storage: &Storage) -> Option<(Name, usize)> {
        storage.accounts
            .iter()
            .map(|(name, balance)| (name.clone(), balance.last_ops.len()))
            .max_by_key(|(_, count)| *count)
    }

    pub fn get_users_with_negative_flow(storage: &Storage) -> Vec<(Name, i64)> {
        storage.accounts
            .iter()
            .filter_map(|(name, balance)| {
                let total_withdraws = balance.get_total_withdraws() as i64;
                let total_deposits = balance.get_total_deposits() as i64;
                let flow = total_deposits - total_withdraws;
                
                if flow < 0 {
                    Some((name.clone(), flow))
                } else {
                    None
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Balance, OpKind, Storage};

    #[test]
    fn test_find_best_profit_ratio() -> Result<()> {
        let mut storage = Storage::new();
        
        let mut balance1 = Balance::new();
        balance1.last_ops = vec![
            OpKind::Deposit(200000),
            OpKind::Withdraw(100000),
        ];
        balance1.amount = 100000;
        
        let mut balance2 = Balance::new();
        balance2.last_ops = vec![
            OpKind::Deposit(120000),
            OpKind::Withdraw(50000),
            OpKind::Withdraw(20000),
        ];
        balance2.amount = 50000;
        
        storage.accounts.insert("Dad".to_string(), balance1);
        storage.accounts.insert("Mom".to_string(), balance2);
        
        let result = Analytics::find_best_profit_ratio(&storage)?;
        assert_eq!(result.0, "Dad");
        Ok(())
    }

    #[test]
    fn test_get_total_balance() {
        let mut storage = Storage::new();
        
        let mut balance1 = Balance::new();
        balance1.amount = 1000;
        
        let mut balance2 = Balance::new();
        balance2.amount = 500;
        
        storage.accounts.insert("User1".to_string(), balance1);
        storage.accounts.insert("User2".to_string(), balance2);
        
        assert_eq!(Analytics::get_total_balance(&storage), 1500);
    }

    #[test]
    fn test_get_average_balance() {
        let mut storage = Storage::new();
        
        let mut balance1 = Balance::new();
        balance1.amount = 1000;
        
        let mut balance2 = Balance::new();
        balance2.amount = 500;
        
        storage.accounts.insert("User1".to_string(), balance1);
        storage.accounts.insert("User2".to_string(), balance2);
        
        assert_eq!(Analytics::get_average_balance(&storage), 750.0);
    }

    #[test]
    fn test_empty_storage_error() {
        let storage = Storage::new();
        let result = Analytics::find_best_profit_ratio(&storage);
        assert!(matches!(result, Err(BankError::EmptyStorage)));
    }
}