use crate::lib::station;
use crate::lib::loops::record_loop;
use crate::transcript::Transcript;

// todo: save directory stuff
pub fn record(command: String, argv: Vec<String>, save_dir:Option<std::path::PathBuf>) {
    let transcript = Transcript { command, argv };
    println!("--- LOOPSTATION: STARTING RECORDING ---");

    match station::fork() {
        None => station::child_exec(command),
        Some(m) => record_loop(m, transcript),
    }
    println!("--- LOOPSTATION: RECORDING FINISHED ---");
}
