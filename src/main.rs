mod class;
mod data;
mod function;

use data::demander_trois_chemins::demander_trois_chemins;

fn main() {
    match demander_trois_chemins() {
        Ok([a, b, c]) => {
            println!("Fichiers retenus :");
            println!("  1 : {}", a);
            println!("  2 : {}", b);
            println!("  3 : {}", c);
        }
        Err(e) => eprintln!("Erreur de lecture : {}", e),
    }
}