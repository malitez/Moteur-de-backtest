use crate::class::DataType;

use super::read_line;

/// Menu des types encore disponibles (un type déjà choisi n'est plus proposé).
pub fn ask_data_type(available: &[DataType]) -> DataType {
    loop {
        println!("\nQuel type de données veux-tu utiliser ?");
        for (i, dt) in available.iter().enumerate() {
            println!("  {}) {}", i + 1, dt);
        }
        let answer = read_line("Ton choix : ");
        match answer.parse::<usize>() {
            Ok(n) if n >= 1 && n <= available.len() => return available[n - 1],
            _ => println!("Choix invalide."),
        }
    }
}