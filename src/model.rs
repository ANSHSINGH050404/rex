use gpui::{Hsla, rgb};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreadStatus {
    Idle,
    Working,
    Approval,
    Done,
    Error,
    Interrupted,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Message {
    User(String),
    Assistant(String),
    Notice(String),
    Work {
        label: String,
        expanded: bool,
        details: Vec<String>,
    },
    Diff {
        files: usize,
        additions: usize,
        deletions: usize,
        dir: String,
    },
    Command {
        command: String,
        output: String,
        ok: bool,
    },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Thread {
    pub id: u64,
    pub project: usize,
    pub title: String,
    pub branch: String,
    pub updated: String,
    pub status: ThreadStatus,
    pub settled: bool,
    pub messages: Vec<Message>,
    pub opencode_session: Option<String>,
    #[serde(default)]
    pub session_missing: bool,
}

impl Thread {
    pub fn interrupt(&mut self) {
        self.status = ThreadStatus::Interrupted;
        self.messages.push(Message::Notice("Run interrupted.".into()));
    }


    pub fn preview(&self) -> String {
        self.messages
            .iter()
            .rev()
            .find_map(|message| match message {
                Message::Assistant(text) => Some(text.lines().next().unwrap_or("").to_string()),
                _ => None,
            })
            .unwrap_or_else(|| "Start a new thread".to_string())
    }
}

#[derive(Clone)]
pub struct Project {
    pub name: String,
    pub initials: String,
    pub fg: Hsla,
    pub bg: Hsla,
    pub root: PathBuf,
}

pub fn sample_projects() -> Vec<Project> {
    vec![
        Project {
            name: "harbor-api".into(),
            initials: "HA".into(),
            fg: rgb(0xc084fc).into(),
            bg: rgb(0x2b1b3d).into(),
            root: "~/code/harbor-api".into(),
        },
        Project {
            name: "harbor".into(),
            initials: "HR".into(),
            fg: rgb(0x4ade80).into(),
            bg: rgb(0x122b1e).into(),
            root: "~/code/harbor".into(),
        },
        Project {
            name: "fieldnotes".into(),
            initials: "FS".into(),
            fg: rgb(0x2dd4bf).into(),
            bg: rgb(0x0f2e2b).into(),
            root: "~/code/fieldnotes".into(),
        },
        Project {
            name: "dotfiles".into(),
            initials: "DS".into(),
            fg: rgb(0x60a5fa).into(),
            bg: rgb(0x14243d).into(),
            root: "~/code/dotfiles".into(),
        },
    ]
}

pub fn sample_threads() -> Vec<Thread> {
    vec![
        Thread {
            id: 1,
            project: 0,
            title: "Rate limit the public search endpoint".into(),
            branch: "feat/search-rate-limit".into(),
            updated: "2m".into(),
            status: ThreadStatus::Approval,
            settled: false,
            messages: vec![
                Message::User(
                    "The public search endpoint is getting hammered. Add a rate limit of 60 requests per minute per API key.".into(),
                ),
                Message::Assistant(
                    r#"Search has no limit today. I added a sliding window of 60 requests per minute per API key. The counters need a new table, so I have to run the migration.

- **Schema.** A `rate_limit_window` table keyed by API key and minute.
- **Middleware.** The check happens before the query, so abusive traffic never reaches Postgres.
- **Headers.** Responses now include `X-RateLimit-Remaining` and `Retry-After`.

The migration is ready to run. Want me to apply it?"#
                        .into(),
                ),
                Message::Command {
                    command: "pnpm db:migrate".into(),
                    output: "Waiting for approval to run the migration.".into(),
                    ok: false,
                },
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 2,
            project: 1,
            title: "Sync offline edits on reconnect".into(),
            branch: "feat/offline-sync".into(),
            updated: "24m".into(),
            status: ThreadStatus::Idle,
            settled: false,
            messages: vec![
                Message::User(
                    "Notes typed offline are lost on reload. Queue edits locally and sync them when we reconnect.".into(),
                ),
                Message::Work {
                    label: "Worked for 2m 14s".into(),
                    expanded: false,
                    details: vec![
                        "Read 6 files in src/".into(),
                        "Edited queue.ts, sync.ts, notes.ts".into(),
                        "Ran pnpm test".into(),
                        "Ran pnpm typecheck".into(),
                    ],
                },
                Message::Assistant(
                    r#"Offline edits now survive a reload and sync when the connection returns.

- **Queue first.** Every edit is written to IndexedDB before it is sent, in `queue.ts`.
- **Replay in order.** On reconnect the queue drains oldest first and stops at the first failure.
- **Conflicts.** Last write wins per note. The server timestamp breaks ties.

| Check | Result |
| --- | --- |
| Unit tests | 14 passed |
| Typecheck | Clean |
| Bundle size | +1.2 kB |

I tested it by hand too: typed with the network off, reloaded, went back online, and the note saved. Want me to open a pull request?"#
                        .into(),
                ),
                Message::Diff {
                    files: 3,
                    additions: 71,
                    deletions: 2,
                    dir: "src".into(),
                },
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 3,
            project: 1,
            title: "Fix the flaky checkout test".into(),
            branch: "fix/flaky-checkout-test".into(),
            updated: "41m".into(),
            status: ThreadStatus::Idle,
            settled: false,
            messages: vec![
                Message::User(
                    "The checkout test fails about one in five runs on CI. Can you track it down?".into(),
                ),
                Message::Assistant(
                    r#"Found it. The fixture teardown closed the Stripe mock before the last webhook assertion finished, so the test raced itself.

- **Cause.** `afterEach` awaited the mock close but not the pending webhook handler.
- **Fix.** The test now drains the webhook queue before teardown.
- **Proof.** Ran the suite 40 times locally with no failures.

The full suite is green now."#
                        .into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 4,
            project: 2,
            title: "Rewrite the quickstart guide".into(),
            branch: "docs/quickstart".into(),
            updated: "1h".into(),
            status: ThreadStatus::Done,
            settled: false,
            messages: vec![
                Message::User(
                    "Rewrite the quickstart so a new user can get from clone to first note in under five minutes.".into(),
                ),
                Message::Assistant(
                    r#"Rewrote it around three steps, each with a copy-paste command and a screenshot placeholder.

1. Install the CLI and sign in.
2. Start the app and create a notebook.
3. Write the first note and sync it.

I also removed the old Docker detour. It was the biggest source of drop-off."#
                        .into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 5,
            project: 0,
            title: "Upgrade to Node 24".into(),
            branch: "chore/node-24".into(),
            updated: "2h".into(),
            status: ThreadStatus::Idle,
            settled: false,
            messages: vec![
                Message::User("Upgrade the API to Node 24 and fix any fallout.".into()),
                Message::Assistant(
                    r#"Upgraded the runtime and the CI matrix. Two packages needed small fixes:

- `better-sqlite3` moved to 12.x for the new ABI.
- The `fetch` polyfill is gone, so the S3 client now uses the built-in fetch.

Typecheck and the full API suite pass on 24."#
                        .into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 6,
            project: 1,
            title: "Dark mode for the notes editor".into(),
            branch: "feat/editor-dark-mode".into(),
            updated: "3h".into(),
            status: ThreadStatus::Idle,
            settled: false,
            messages: vec![
                Message::User("Add a dark mode toggle to the notes editor.".into()),
                Message::Assistant(
                    r#"Added a theme toggle to the editor toolbar and persisted the choice per workspace.

- Uses the same CSS variables as the rest of the app.
- Follows the system theme until the user picks one.
- The editor canvas, caret, and selection colors are all covered."#
                        .into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 7,
            project: 3,
            title: "Speed up zsh startup".into(),
            branch: "main".into(),
            updated: "5h".into(),
            status: ThreadStatus::Idle,
            settled: true,
            messages: vec![
                Message::User("zsh startup takes 900ms. Find the slow part.".into()),
                Message::Assistant(
                    "Most of it was nvm loading eagerly. Lazy-loading nvm cut startup to 140ms, and the prompt is still instant.".into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 8,
            project: 0,
            title: "Cache search results".into(),
            branch: "perf/search-cache".into(),
            updated: "7h".into(),
            status: ThreadStatus::Idle,
            settled: true,
            messages: vec![
                Message::User("Cache search results for repeat queries.".into()),
                Message::Assistant(
                    "Added a small LRU in front of the query layer. Repeat searches now return in about 2ms, and the cache is keyed by the full filter set.".into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
        Thread {
            id: 9,
            project: 1,
            title: "Export notes as CSV".into(),
            branch: "feat/csv-export".into(),
            updated: "1d".into(),
            status: ThreadStatus::Idle,
            settled: true,
            messages: vec![
                Message::User("Let me export a notebook as a CSV.".into()),
                Message::Assistant(
                    "Added an export action to the notebook menu. It streams rows to disk, so large notebooks don't spike memory, and it escapes quotes correctly.".into(),
                ),
            ],
                opencode_session: None,
            session_missing: false,
        },
    ]
}

pub fn simulated_reply(prompt: &str) -> Vec<Message> {
    let short = prompt
        .lines()
        .next()
        .unwrap_or(prompt)
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .chars()
        .take(72)
        .collect::<String>();

    vec![
        Message::Work {
            label: "Worked for 18s".into(),
            expanded: false,
            details: vec![
                "Read 4 files".into(),
                "Made the change".into(),
                "Ran pnpm typecheck".into(),
                "Ran pnpm test".into(),
            ],
        },
        Message::Assistant(format!(
            "On it. I traced `{short}` through the relevant code and made the smallest change that fixes it.\n\n- Updated the request path and its callers.\n- Added a regression test for the failure you described.\n- Ran the typecheck and the test suite.\n\n| Check | Result |\n| --- | --- |\n| Typecheck | Clean |\n| Tests | 42 passed |\n| Bundle size | +0.4 kB |\n\nWant me to open a pull request?"
        )),
        Message::Command {
            command: "pnpm typecheck && pnpm test".into(),
            output: "typecheck: clean\ntests: 42 passed (3.1s)".into(),
            ok: true,
        },
    ]
}
