use super::read_line;

pub fn ask_yes_no(question: &str) -> bool {
    loop {
        match read_line(&format!("{question} (o/n) : ")).to_lowercase().as_str() {
            "o" | "oui" | "y" | "yes" => return true,
            "n" | "non" | "no" => return false,
            _ => println!("Réponse non reconnue, tape o ou n."),
        }
    }
}