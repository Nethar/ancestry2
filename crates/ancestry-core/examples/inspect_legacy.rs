//! Převede starý rodokmen a vypíše shrnutí:
//! `cargo run --example inspect_legacy -- soubor.rodz [heslo] [--save cil.ancestry] [--card ID]`
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().expect("zadejte cestu k souboru");
    let save = args
        .iter()
        .position(|a| a == "--save")
        .and_then(|i| args.get(i + 1));
    let password = args
        .get(1)
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str);
    let (store, report) = ancestry_core::import_legacy_file(path, password).expect("převod");
    println!("{report:#?}");
    println!("{:?}", store.stats().unwrap());
    for p in store.person_summaries().unwrap().iter().take(5) {
        println!("  {p:?}");
    }
    if let Some(id) = args
        .iter()
        .position(|a| a == "--card")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
    {
        println!("{:#?}", store.person_card(id).unwrap());
    }
    if let Some(target) = save {
        store.save_as(target).expect("uložení");
        println!("uloženo do {target}");
    }
}
