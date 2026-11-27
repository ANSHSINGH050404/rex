use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use smol::channel::Sender;

#[derive(Debug, Clone)]
pub struct OpenCodeEvent {
    pub kind: String,
    pub session_id: String,
    pub text: Option<String>,
    pub tool: Option<String>,
    pub tool_input: Option<String>,
    pub tool_output: Option<String>,
    pub tool_ok: Option<bool>,
    pub reason: Option<String>,
}

impl OpenCodeEvent {
    fn base(kind: &str) -> Self {
        Self {
            kind: kind.to_string(),
            session_id: String::new(),
            text: None,
            tool: None,
            tool_input: None,
            tool_output: None,
            tool_ok: None,
            reason: None,
        }
    }
}

pub fn list_models() -> Vec<String> {
    let output = Command::new("opencode").args(["models"]).output();
    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

pub fn run_prompt(
    model: String,
    agent: String,
    session_id: Option<String>,
    text: String,
    cwd: String,
    tx: Sender<OpenCodeEvent>,
) {
    std::thread::spawn(move || {
        let model_arg = if model == "opencode/beam-free" {
            "opencode/beam-free#max".to_string()
        } else {
            model.clone()
        };

        let mut cmd = Command::new("opencode");
        cmd.args(["run", "--format", "json", "--model", &model_arg, "--agent", &agent]);
        if let Some(s) = session_id {
            cmd.args(["--session", &s]);
        }
        cmd.arg(&text);
        cmd.current_dir(&cwd);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let mut ev = OpenCodeEvent::base("error");
                ev.text = Some(format!("failed to spawn opencode: {e}"));
                let _ = tx.send(ev);
                let _ = tx.send(OpenCodeEvent::base("done"));
                return;
            }
        };

        let stdout = child.stdout.take().unwrap();
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => break,
            };
            if line.trim().is_empty() {
                continue;
            }
            let v: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let typ = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
            let session_id = v
                .get("sessionID")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();

            match typ {
                "text" => {
                    let text = v
                        .pointer("/part/text")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mut ev = OpenCodeEvent::base("text");
                    ev.session_id = session_id;
                    ev.text = Some(text);
                    let _ = tx.send(ev);
                }
                "tool" | "tool_use" => {
                    let tool = v
                        .pointer("/part/tool")
                        .and_then(|t| t.as_str())
                        .unwrap_or("tool")
                        .to_string();
                    let raw_input = v
                        .pointer("/part/state/input")
                        .map(|x| x.to_string())
                        .unwrap_or_default();
                    let input_str = if let Ok(vv) = serde_json::from_str::<Value>(&raw_input) {
                        if let Some(cmd) = vv.get("command").and_then(|c| c.as_str()) {
                            cmd.to_string()
                        } else if let Some(fp) = vv.get("filePath").and_then(|c| c.as_str()) {
                            fp.to_string()
                        } else {
                            raw_input.clone()
                        }
                    } else {
                        raw_input.clone()
                    };

                    let mut output = v
                        .pointer("/part/state/output")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string());
                    if output.is_none() {
                        output = v
                            .pointer("/part/state/metadata/content")
                            .and_then(|c| c.as_array())
                            .and_then(|a| a.first())
                            .and_then(|x| x.get("text"))
                            .and_then(|t| t.as_str())
                            .map(|s| s.to_string());
                    }
                    let ok = v
                        .pointer("/part/state/status")
                        .and_then(|s| s.as_str())
                        .map(|s| s == "completed");

                    let mut ev = OpenCodeEvent::base("tool");
                    ev.session_id = session_id;
                    ev.tool = Some(tool.clone());
                    ev.tool_input = Some(if input_str.is_empty() {
                        tool
                    } else {
                        format!("{tool}: {input_str}")
                    });
                    ev.tool_output = output;
                    ev.tool_ok = ok;
                    let _ = tx.send(ev);
                }
                "step_finish" | "step-finish" => {
                    let reason = v
                        .pointer("/part/reason")
                        .and_then(|r| r.as_str())
                        .map(|s| s.to_string());
                    let mut ev = OpenCodeEvent::base("step_finish");
                    ev.session_id = session_id;
                    ev.reason = reason;
                    let _ = tx.send(ev);
                }
                _ => {}
            }
        }
        let _ = child.wait();
        let _ = tx.send(OpenCodeEvent::base("done"));
    });
}
