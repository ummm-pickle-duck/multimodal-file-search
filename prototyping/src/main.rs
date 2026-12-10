use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about = "natural language file search prototype")]
struct Args {
    #[arg(long)]
    dir: PathBuf,

    #[arg(long)]
    prompt: String,
}

fn main() {
    let args = Args::parse();

    if !args.dir.is_dir() {
        eprintln!("invalid directory: {}", args.dir.display());
        std::process::exit(1);
    }

    println!("directory: {}", args.dir.display());
    println!("query: {}", args.prompt);
}
