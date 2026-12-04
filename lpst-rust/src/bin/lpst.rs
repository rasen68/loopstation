use clap::{Parser, Subcommand};
use lpst_rust::cli::record::record;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: LpstCommand,
}

#[derive(Subcommand)]
enum LpstCommand {
    /// Record an application and save it to a transcript
    Record {
        /// Program to run
        program: String,

        /// Arugments for the program
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>

        /// Directory to save recordings in
        #[arg(short='d', long)]
        dir: Option<std::path::PathBuf>,
    }

    /// Playback one or more transcripts against an application
    Playback,

    /// Update transcripts automatically
    Retake,

    /// Manually write a transcript
    Synthesize,
}

pub fn main() {
    let cli = Cli.parse();

    match cli.command {
        LpstCommand::Record{program, args, dir} => record(program, args, dir),
        LpstCommand::Playback => todo!("playback"),
        LpstCommand::Retake => todo!("retake"),
        LpstCommand::Synthesize => todo!("synthesize"),
    }
}
