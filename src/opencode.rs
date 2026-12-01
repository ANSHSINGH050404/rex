use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::{
    io::{self, Read},
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Mutex},
};

use smol::channel::Sender;
#[cfg(unix)]
use std::os::unix::process::CommandExt;

#[derive(Debug)]
pub enum Event {
    Started,
    Activity {
        session_id: Option<String>,
        activity: Activity,
    },
    Finished(Outcome),
}

#[derive(Debug)]
pub enum Activity {
    Session,
    Text(String),
    Tool {
        command: String,
        output: String,
        ok: bool,
    },
    Error(String),
}

#[derive(Debug)]
pub enum Outcome {
    Done,
    Failed(Option<String>),
    MissingSession,
    Interrupted,
}

pub fn list_models() -> Vec<String> {
    let output = Command::new("opencode").args(["models"]).output();
    match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

#[derive(Default)]
struct RunState {
    stopped: bool,
    child: Option<Child>,
}

pub struct Run(Arc<Mutex<RunState>>);

impl Run {
    pub fn stop(&self) {
        let mut state = self.0.lock().unwrap();
        state.stopped = true;
        if let Some(child) = state.child.as_mut() {
            #[cfg(unix)]
            {
                // The child owns its process group, including the standalone server and tools.
                unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
            }
            #[cfg(not(unix))]
            let _ = child.kill();
        }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop();
    }
}

fn execute(
    state: &Mutex<RunState>,
    command: &mut Command,
    read_stdout: impl FnOnce(std::process::ChildStdout),
) -> io::Result<(ExitStatus, String)> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    command.process_group(0);
    let (stdout, stderr) = {
        let mut state = state.lock().unwrap();
        if state.stopped {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let mut child = command.spawn()?;
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        state.child = Some(child);
        (stdout, stderr)
    };

    let stderr = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = BufReader::new(stderr).read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).trim().to_owned()
    });
    read_stdout(stdout);
    let stderr = stderr.join().unwrap_or_default();

    let status = loop {
        {
            let mut state = state.lock().unwrap();
            if let Some(status) = state.child.as_mut().unwrap().try_wait()? {
                state.child = None;
                break status;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    };
    Ok((status, stderr))
}

pub fn run_prompt(
    model: String,
    session_id: Option<String>,
    text: String,
    cwd: PathBuf,
    tx: Sender<Event>,
) -> Run {
    start(Command::new("opencode"), model, session_id, text, cwd, tx)
}

fn start(
    command: Command,
    model: String,
    session_id: Option<String>,
    text: String,
    cwd: PathBuf,
    tx: Sender<Event>,
) -> Run {
    let state = Arc::new(Mutex::new(RunState::default()));
    let worker = state.clone();
    std::thread::spawn(move || {
        let result = run(&worker, command, model, session_id, text, cwd, &tx);
        let outcome = if worker.lock().unwrap().stopped {
            Outcome::Interrupted
        } else {
            result.unwrap_or_else(|error| Outcome::Failed(Some(error)))
        };
        let _ = tx.send_blocking(Event::Finished(outcome));
    });
    Run(state)
}

fn run(
    state: &Mutex<RunState>,
    mut command: Command,
    model: String,
    session_id: Option<String>,
    text: String,
    cwd: PathBuf,
    tx: &Sender<Event>,
) -> Result<Outcome, String> {
    if let Some(session) = &session_id {
        let mut export = Command::new(command.get_program());
        export.args(command.get_args());
        export
            .current_dir(&cwd)
            .args(["--standalone", "session", "export", session]);
        let mut exported = Vec::new();
        let (status, stderr) = execute(state, &mut export, |mut stdout| {
            let _ = stdout.read_to_end(&mut exported);
        })
        .map_err(|error| format!("Could not check OpenCode session: {error}"))?;

        // OpenCode can create the supplied ID if it is given to run for a missing session.
        let missing = format!("Session not found: {session}");
        if exported.is_empty() && stderr.lines().any(|line| line.trim() == missing) {
            return Ok(Outcome::MissingSession);
        }
        let confirmed = serde_json::from_slice::<Value>(&exported)
            .ok()
            .is_some_and(|value| string_at(&value, "/info/id") == Some(session.as_str()));
        if !status.success() || !confirmed {
            return Err(format!(
                "Could not verify OpenCode session ({status}). {stderr}"
            ));
        }
    }

    let model = if model == "opencode/beam-free" {
        "opencode/beam-free#max"
    } else {
        &model
    };
    command.current_dir(cwd).args([
        "--standalone",
        "run",
        "--format",
        "json",
        "--model",
        model,
        "--agent",
        "build",
    ]);
    if let Some(session) = &session_id {
        command.args(["--session", session]);
    }
    command.args(["--", &text]);

    let mut reported_error = false;
    let mut read_error = None;
    let (status, stderr) = execute(state, &mut command, |stdout| {
        let _ = tx.send_blocking(Event::Started);
        for line in BufReader::new(stdout).lines() {
            let line = match line {
                Ok(line) => line,
                Err(error) => {
                    read_error = Some(error);
                    break;
                }
            };
            let Ok(value) = serde_json::from_str(&line) else {
                continue;
            };
            if let Some(activity) = decode_activity(&value) {
                reported_error |= matches!(activity, Activity::Error(_));
                let event = Event::Activity {
                    session_id: string_at(&value, "/sessionID").map(str::to_owned),
                    activity,
                };
                let _ = tx.send_blocking(event);
            }
        }
    })
    .map_err(|error| format!("Could not run OpenCode: {error}"))?;

    if let Some(error) = read_error {
        Err(format!("Could not read OpenCode output: {error}"))
    } else if reported_error {
        Ok(Outcome::Failed(None))
    } else if !status.success() {
        Err(format!("OpenCode exited with {status}. {stderr}"))
    } else {
        Ok(Outcome::Done)
    }
}

fn string_at<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value.pointer(pointer).and_then(Value::as_str)
}

fn decode_activity(value: &Value) -> Option<Activity> {
    match string_at(value, "/type")? {
        "text" => {
            let text = string_at(value, "/part/text")?;
            (!text.trim().is_empty()).then(|| Activity::Text(text.into()))
        }
        "tool" | "tool_use" => {
            let name = string_at(value, "/part/tool").unwrap_or("tool");
            let input = value
                .pointer("/part/state/input")
                .filter(|input| !input.is_null());
            let command = match input {
                Some(input) => {
                    let detail =
                        string_at(input, "/command").or_else(|| string_at(input, "/filePath"));
                    match detail {
                        Some(detail) => format!("{name}: {detail}"),
                        None => format!("{name}: {input}"),
                    }
                }
                None => name.into(),
            };
            let output = string_at(value, "/part/state/output")
                .or_else(|| string_at(value, "/part/state/error"))
                .or_else(|| string_at(value, "/part/state/metadata/content/0/text"))
                .unwrap_or_default();
            let ok = !matches!(
                string_at(value, "/part/state/status"),
                Some("error" | "failed")
            );
            Some(Activity::Tool {
                command,
                output: output.into(),
                ok,
            })
        }
        "step_start" | "step-start" | "step_finish" | "step-finish" => Some(Activity::Session),
        "error" => {
            let detail = string_at(value, "/error/message")
                .or_else(|| string_at(value, "/error/data/message"))
                .map(str::to_owned)
                .unwrap_or_else(|| value["error"].to_string());
            Some(Activity::Error(detail))
        }
        _ => None,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use smol::channel::{Receiver, unbounded};
    use std::time::Duration;

    fn receive(rx: &Receiver<Event>) -> Event {
        smol::block_on(smol::future::race(
            async { rx.recv().await.unwrap() },
            async {
                smol::Timer::after(Duration::from_secs(5)).await;
                panic!("OpenCode fixture took too long");
            },
        ))
    }

    #[test]
    fn missing_session_finishes_before_running_a_prompt() {
        let mut cli = Command::new("sh");
        cli.args([
            "-c",
            r#"
                [ "$1 $2 $3 $4" = "--standalone session export ses_deleted" ] || exit 2
                echo 'Session not found: ses_deleted' >&2
                exit 1
            "#,
            "opencode",
        ]);
        let (tx, rx) = unbounded();
        let _run = start(
            cli,
            "test/model".into(),
            Some("ses_deleted".into()),
            "continue".into(),
            std::env::current_dir().unwrap(),
            tx,
        );
        assert!(matches!(
            receive(&rx),
            Event::Finished(Outcome::MissingSession)
        ));
    }

    #[test]
    fn resumes_in_the_project_and_stops_the_process_group_after_streaming() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("project-marker"), b"").unwrap();
        let mut cli = Command::new("sh");
        cli.args([
            "-c",
            r#"
                [ -f project-marker ] || exit 2
                if [ "$2" = session ]; then
                    printf '%s\n' '{"info":{"id":"ses_saved"}}'
                    exit
                fi
                [ "${9} ${10} ${11} ${12}" = "--session ses_saved -- continue" ] || exit 3
                printf '%s\n' '{"type":"text","sessionID":"ses_saved","part":{"text":"Partial text"}}'
                printf '%s\n' '{"type":"tool_use","sessionID":"ses_saved","part":{"tool":"read","state":{"input":{"filePath":"project-marker"},"status":"completed"}}}'
                sleep 30 & wait
            "#,
            "opencode",
        ]);
        let (tx, rx) = unbounded();
        let run = start(
            cli,
            "test/model".into(),
            Some("ses_saved".into()),
            "continue".into(),
            directory.path().into(),
            tx,
        );
        assert!(matches!(receive(&rx), Event::Started));
        assert!(
            matches!(receive(&rx), Event::Activity { session_id: Some(id), activity: Activity::Text(text) } if id == "ses_saved" && text == "Partial text")
        );
        assert!(
            matches!(receive(&rx), Event::Activity { activity: Activity::Tool { command, ok: true, .. }, .. } if command == "read: project-marker")
        );
        run.stop();
        assert!(matches!(
            receive(&rx),
            Event::Finished(Outcome::Interrupted)
        ));
    }
}
