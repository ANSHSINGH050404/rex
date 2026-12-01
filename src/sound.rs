use std::process::{Command, Stdio};

const PRIMARY: &str = "/usr/share/sounds/freedesktop/stereo/complete.oga";
const FALLBACK: &str = "/usr/share/sounds/freedesktop/stereo/bell.oga";

pub fn play_completion() {
    std::thread::spawn(|| {
        let file = if std::path::Path::new(PRIMARY).exists() {
            PRIMARY
        } else {
            FALLBACK
        };

        let spawn = |program: &str| {
            Command::new(program)
                .arg(file)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
        };

        if spawn("paplay").is_err() {
            let _ = spawn("pw-play");
        }
    });
}
