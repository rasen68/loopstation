use std::process::Command;

use pty::fork::{
    Fork,
    Master,
};

pub fn child_exec(command: String, argv: Vec<String>) {
    /// command: name of shell command to run
    /// argv: vec of args, not including command
    /// like execvp
    /// this should be called from a child process

    Command::new(command)
        .args(argv)
        //.env(...)
        .spawn()
        .expect("Couldn't execute " + command);
}

pub fn pty_master() -> Option<Master> {
    /// returns Some(master) if we're parent
    /// or None if we're child
    let fork = Fork::from_ptmx().unwrap() // TODO: handle error
    fork.is_parent().ok()
}
