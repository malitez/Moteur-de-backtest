use std::io;

use super::demander_chemin::demander_chemin;

/// Demande trois chemins de fichiers différents.
pub fn demander_trois_chemins() -> io::Result<[String; 3]> {
    let mut chemins: Vec<String> = Vec::with_capacity(3);

    for numero in 1..=3 {
        let chemin = demander_chemin(numero, &chemins)?;
        chemins.push(chemin);
    }

    // Le vecteur contient exactement 3 éléments à ce stade.
    Ok([
        chemins[0].clone(),
        chemins[1].clone(),
        chemins[2].clone(),
    ])
}