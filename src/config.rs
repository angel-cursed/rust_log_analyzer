use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "log_analyzer")]
#[command(about = "High performance logs analyzer")]
pub struct Config {
    #[arg(help = "Logs file to analyze")]
    pub file_path: String,

    #[arg(short, long, help = "Display detailed statistics")]
    pub verbose: bool,

    #[arg(short, long, help = "Save details to JSON format")]
    pub output: Option<String>,
}
