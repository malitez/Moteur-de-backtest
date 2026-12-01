use std::io::{self, Write};

use super::extension_valide::extension_valide;

/// Demande un chemin jusqu'à obtenir une extension valide et un chemin inédit.
pub fn demander_chemin(numero: usize, deja_saisis: &[String]) -> io::Result<String> {
    loop {
        print!("Chemin du fichier {} (.json ou .csv) : ", numero);
        io::stdout().flush()?;

        let mut saisie = String::new();
        io::stdin().read_line(&mut saisie)?;
        let chemin = saisie.trim().to_string();

        if chemin.is_empty() {
            println!("Le chemin ne peut pas être vide.");
        } else if !extension_valide(&chemin) {
            println!("Extension invalide : utilise un fichier .json ou .csv.");
        } else if deja_saisis.contains(&chemin) {
            println!("Ce chemin a déjà été saisi, choisis-en un autre.");
        } else {
            return Ok(chemin);
        }
    }
}