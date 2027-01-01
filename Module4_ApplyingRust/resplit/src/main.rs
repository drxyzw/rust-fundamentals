use resplit::Cli;
use clap::Parser;
use CLI_UTILS::read_stdin;

fn main() {
    let cli = Cli::parse();
    let buffer = read_stdin();
    // let buffer = resplit::read_stdin();

    let result = resplit::split(buffer, &cli);
    println!("{}", result)
}