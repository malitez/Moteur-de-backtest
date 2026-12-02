mod class;
mod data;
mod function;

fn main() {
    let sources = function::collect_sources();

    println!("\n✅ Test réussi ! {} fichier(s) validé(s) :", sources.len());
    for s in &sources {
        println!("  - {} | {} | ticker : {}", s.data_type, s.path.display(), s.ticker);
    }
}