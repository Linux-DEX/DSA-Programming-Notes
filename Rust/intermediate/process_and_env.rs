// process_and_env.rs
// Process and environment: args, env vars, Command, exit.

use std::env;
use std::process::{self, Command};

fn main() {
    // Command-line args.
    let args: Vec<String> = env::args().collect();
    println!("args: {:?}", args);

    // Environment variables.
    env::set_var("DEMO", "42");
    println!("DEMO = {:?}", env::var("DEMO"));
    for (k, v) in env::vars().take(3) {
        println!("{}={}", k, v);
    }

    // Current dir and exe.
    println!("cwd: {:?}", env::current_dir());
    println!("exe: {:?}", env::current_exe());

    // Run an external command.
    let out = Command::new("echo").arg("hi").output().unwrap();
    println!("status: {}", out.status);
    println!("stdout: {}", String::from_utf8_lossy(&out.stdout));

    // Exit code.
    // process::exit(0);
    let _ = process::id();
    println!("pid: {}", process::id());
}
