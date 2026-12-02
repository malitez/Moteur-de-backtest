use std::io::{self, Write};

/// Affiche une question et renvoie la réponse (sans espaces autour).
pub fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("flush impossible");

    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input).expect("lecture impossible");
    if bytes == 0 {
        // Ctrl+D : on quitte proprement au lieu de boucler à l'infini
        println!("\nEntrée fermée, arrêt du programme.");
        std::process::exit(0);
    }
    input.trim().to_string()
}