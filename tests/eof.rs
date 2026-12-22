#![cfg(unix)]

use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn exits_when_the_status_command_finishes() {
    for (binary, success) in [("true", true), ("false", false)] {
        let mut module = Command::new(env!("CARGO_BIN_EXE_mullvad-waybar"))
            .args(["--binary", binary])
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        loop {
            if let Some(status) = module.try_wait().unwrap() {
                assert_eq!(status.success(), success, "status command: {binary}");
                break;
            }
            if start.elapsed() > Duration::from_secs(3) {
                let _ = module.kill();
                let _ = module.wait();
                panic!("module still running after {binary} exited");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}
