mod input;
mod markdown;
mod model;
mod opencode;
mod sound;
mod theme;

use std::borrow::Cow;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    actions, div, px, relative, rgba, rgb, size, svg, AnyElement, App, Application,
    AssetSource, Bounds, ClipboardItem, Context, Div, ElementId, Entity, Focusable, FontWeight,
    Hsla, KeyBinding, MouseButton, Render, ScrollHandle, SharedString, Stateful, Subscription,
    TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use model::{Message, Project, Thread, ThreadStatus};

actions!(rex, [CloseOverlay, ToggleSidebar, ToggleDetails, NewThread]);

// ---------------------------------------------------------------------------
// Assets
// ---------------------------------------------------------------------------

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "icons/arrow-up.svg" => include_bytes!("../assets/icons/arrow-up.svg"),
            "icons/arrow-up-right.svg" => include_bytes!("../assets/icons/arrow-up-right.svg"),
            "icons/box.svg" => include_bytes!("../assets/icons/box.svg"),
            "icons/check.svg" => include_bytes!("../assets/icons/check.svg"),
            "icons/chevron-down.svg" => include_bytes!("../assets/icons/chevron-down.svg"),
            "icons/chevron-right.svg" => include_bytes!("../assets/icons/chevron-right.svg"),
            "icons/code.svg" => include_bytes!("../assets/icons/code.svg"),
            "icons/command.svg" => include_bytes!("../assets/icons/command.svg"),
            "icons/copy.svg" => include_bytes!("../assets/icons/copy.svg"),
            "icons/dot.svg" => include_bytes!("../assets/icons/dot.svg"),
            "icons/external-link.svg" => include_bytes!("../assets/icons/external-link.svg"),
            "icons/file-diff.svg" => include_bytes!("../assets/icons/file-diff.svg"),
            "icons/folder.svg" => include_bytes!("../assets/icons/folder.svg"),
            "icons/git-branch.svg" => include_bytes!("../assets/icons/git-branch.svg"),
            "icons/git-commit.svg" => include_bytes!("../assets/icons/git-commit.svg"),
            "icons/git-pull-request.svg" => include_bytes!("../assets/icons/git-pull-request.svg"),
            "icons/loader.svg" => include_bytes!("../assets/icons/loader.svg"),
            "icons/lock.svg" => include_bytes!("../assets/icons/lock.svg"),
            "icons/mic.svg" => include_bytes!("../assets/icons/mic.svg"),
            "icons/panel-bottom.svg" => include_bytes!("../assets/icons/panel-bottom.svg"),
            "icons/panel-left.svg" => include_bytes!("../assets/icons/panel-left.svg"),
            "icons/panel-right.svg" => include_bytes!("../assets/icons/panel-right.svg"),
            "icons/paperclip.svg" => include_bytes!("../assets/icons/paperclip.svg"),
            "icons/plus.svg" => include_bytes!("../assets/icons/plus.svg"),
            "icons/search.svg" => include_bytes!("../assets/icons/search.svg"),
            "icons/send.svg" => include_bytes!("../assets/icons/send.svg"),
            "icons/settings.svg" => include_bytes!("../assets/icons/settings.svg"),
            "icons/shield.svg" => include_bytes!("../assets/icons/shield.svg"),
            "icons/speaker.svg" => include_bytes!("../assets/icons/speaker.svg"),
            "icons/speaker-off.svg" => include_bytes!("../assets/icons/speaker-off.svg"),
            "icons/sliders.svg" => include_bytes!("../assets/icons/sliders.svg"),
            "icons/sparkles.svg" => include_bytes!("../assets/icons/sparkles.svg"),
            "icons/square-pen.svg" => include_bytes!("../assets/icons/square-pen.svg"),
            "icons/terminal.svg" => include_bytes!("../assets/icons/terminal.svg"),
            "icons/x.svg" => include_bytes!("../assets/icons/x.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

// ---------------------------------------------------------------------------
// Model picker data
// ---------------------------------------------------------------------------

const EFFORTS: [&str; 3] = ["Fast", "Medium", "High"];
const PERMISSIONS: [&str; 3] = ["Ask", "Auto", "Full access"];

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

struct Rex {
    projects: Vec<Project>,
    threads: Vec<Thread>,
    selected_thread: Option<u64>,
    next_thread_id: u64,
    search: Entity<input::TextInput>,
    composer: Entity<input::ComposerInput>,
    scroll: ScrollHandle,
    sidebar_visible: bool,
    details_visible: bool,
    settled_open: bool,
    model_picker_open: bool,
    sound_enabled: bool,
    window_active: bool,
    models: Vec<String>,
    model: usize,
    effort: usize,
    permission: usize,
    pending: Vec<u64>,
    toast: Option<String>,
    toast_id: u64,
    _composer_subscription: Subscription,
    _search_subscription: Subscription,
}

impl Rex {
    fn new(cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| input::TextInput::new("Search threads…", cx));
        let composer = cx.new(|cx| input::ComposerInput::new(cx));

        let composer_subscription = cx.subscribe(&composer, |this, _, event, cx| {
            let input::ComposerEvent::Submit(text) = event;
            this.send_message(text.clone(), cx);
        });
        let search_subscription = cx.observe(&search, |_, _, cx| cx.notify());

        let threads: Vec<Thread> = Vec::new();
        let selected_thread: Option<u64> = None;

        Self {
            projects: vec![Project {
                name: std::env::current_dir()
                    .ok()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                    .unwrap_or_else(|| "workspace".to_string()),
                initials: "W".into(),
                fg: theme::primary(),
                bg: theme::raised(),
                root: std::env::current_dir()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| ".".to_string()),
            }],
            threads,
            selected_thread,
            next_thread_id: 100,
            search,
            composer,
            scroll: ScrollHandle::new(),
            sidebar_visible: true,
            details_visible: true,
            settled_open: true,
            model_picker_open: false,
            sound_enabled: true,
            window_active: true,
            models: Vec::new(),
            model: 0,
            effort: 1,
            permission: 0,
            pending: Vec::new(),
            toast: None,
            toast_id: 0,
            _composer_subscription: composer_subscription,
            _search_subscription: search_subscription,
        }
    }

    fn selected_thread(&self) -> Option<&Thread> {
        self.selected_thread
            .and_then(|id| self.threads.iter().find(|thread| thread.id == id))
    }

    fn focus_composer(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.composer.read(cx).focus_handle(cx));
    }

    fn model_string(&self) -> String {
        if self.models.is_empty() {
            "opencode/beam-free".to_string()
        } else {
            self.models
                .get(self.model)
                .cloned()
                .unwrap_or_else(|| "opencode/beam-free".to_string())
        }
    }

    fn send_message(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(thread_id) = self.selected_thread else {
            return;
        };

        let session_id = self
            .threads
            .iter()
            .find(|thread| thread.id == thread_id)
            .and_then(|thread| thread.opencode_session.clone());

        if let Some(thread) = self.threads.iter_mut().find(|thread| thread.id == thread_id) {
            if thread.messages.is_empty() {
                thread.title = title_from_prompt(&text);
            }
            thread.messages.push(Message::User(text.clone()));
            thread.status = ThreadStatus::Working;
            thread.updated = "now".into();
        }
        self.pending.push(thread_id);
        self.model_picker_open = false;
        self.scroll.scroll_to_bottom();
        cx.notify();

        let model = self.model_string();
        let (tx, rx) = smol::channel::unbounded();
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string());
        opencode::run_prompt(model, "build".to_string(), session_id, text.clone(), cwd, tx);

        cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                let done = event.kind == "done";
                let result = this.update(cx, |this, cx| {
                    if !event.session_id.is_empty()
                        && let Some(thread) = this.threads.iter_mut().find(|t| t.id == thread_id)
                        && thread.opencode_session.is_none()
                    {
                        thread.opencode_session = Some(event.session_id.clone());
                    }

                    match event.kind.as_str() {
                        "text" => {
                            if let Some(txt) = event.text
                                && !txt.trim().is_empty()
                                && let Some(thread) = this.threads.iter_mut().find(|t| t.id == thread_id)
                            {
                                thread.messages.push(Message::Assistant(txt));
                            }
                        }
                        "tool" => {
                            let command = event
                                .tool_input
                                .clone()
                                .unwrap_or_else(|| "tool".to_string());
                            let output = event.tool_output.clone().unwrap_or_default();
                            let ok = event.tool_ok.unwrap_or(true);
                            if let Some(thread) = this.threads.iter_mut().find(|t| t.id == thread_id) {
                                thread.messages.push(Message::Command {
                                    command,
                                    output,
                                    ok,
                                });
                            }
                        }
                        "error" => {
                            if let Some(thread) = this.threads.iter_mut().find(|t| t.id == thread_id) {
                                thread
                                    .messages
                                    .push(Message::Assistant(event.text.unwrap_or_default()));
                            }
                        }
                        _ => {}
                    }

                    if done {
                        if let Some(thread) = this.threads.iter_mut().find(|t| t.id == thread_id) {
                            thread.status = ThreadStatus::Idle;
                            thread.updated = "now".into();
                        }
                        if let Some(position) =
                            this.pending.iter().position(|id| *id == thread_id)
                        {
                            this.pending.remove(position);
                        }
                        if this.sound_enabled && !this.window_active {
                            sound::play_completion();
                        }
                    }
                    this.scroll.scroll_to_bottom();
                    cx.notify();
                });
                if result.is_err() {
                    break;
                }
                if done {
                    break;
                }
            }
        })
        .detach();
    }

    fn notify(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.toast_id += 1;
        let toast_id = self.toast_id;
        self.toast = Some(message.into());
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2400))
                .await;
            this.update(cx, |this, cx| {
                if this.toast_id == toast_id {
                    this.toast = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn select_thread(&mut self, thread_id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_thread != Some(thread_id) {
            self.selected_thread = Some(thread_id);
            self.composer.update(cx, |composer, cx| composer.clear(cx));
            self.scroll.scroll_to_bottom();
        }
        self.model_picker_open = false;
        self.focus_composer(window, cx);
        cx.notify();
    }

    fn new_thread(&mut self, project: usize, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_thread_id;
        self.next_thread_id += 1;
        let project = project.min(self.projects.len().saturating_sub(1));

        self.threads.insert(
            0,
            Thread {
                id,
                project,
                title: "New thread".into(),
                branch: "main".into(),
                updated: "now".into(),
                status: ThreadStatus::Idle,
                settled: false,
                messages: Vec::new(),
                opencode_session: None,
            },
        );
        self.selected_thread = Some(id);
        self.settled_open = true;
        self.composer.update(cx, |composer, cx| composer.clear(cx));
        self.scroll.scroll_to_bottom();
        self.focus_composer(window, cx);
        cx.notify();
    }

    fn toggle_work(&mut self, thread_id: u64, index: usize, cx: &mut Context<Self>) {
        if let Some(thread) = self.threads.iter_mut().find(|thread| thread.id == thread_id)
            && let Some(Message::Work { expanded, .. }) = thread.messages.get_mut(index)
        {
            *expanded = !*expanded;
            cx.notify();
        }
    }

    fn approve_command(
        &mut self,
        thread_id: u64,
        index: usize,
        run: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(thread) = self.threads.iter_mut().find(|thread| thread.id == thread_id) {
            if let Some(Message::Command {
                command,
                output,
                ok,
            }) = thread.messages.get_mut(index)
            {
                let command = command.clone();
                *ok = true;
                *output = if run {
                    format!("{command}\n✓ 1 migration applied in 240ms")
                } else {
                    "Skipped by you.".into()
                };
            }
            thread.status = ThreadStatus::Idle;
        }
        self.notify(
            if run {
                "Migration applied"
            } else {
                "Command skipped"
            },
            cx,
        );
    }

    fn insert_mention(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer.update(cx, |composer, cx| {
            let mut content = composer.content().to_string();
            if !content.is_empty() && !content.ends_with(' ') {
                content.push(' ');
            }
            content.push('@');
            composer.set_content(content, cx);
        });
        self.focus_composer(window, cx);
        cx.notify();
    }

    fn cycle_permission(&mut self, cx: &mut Context<Self>) {
        self.permission = (self.permission + 1) % PERMISSIONS.len();
        let label = PERMISSIONS[self.permission];
        self.notify(format!("Permission mode: {label}"), cx);
    }

    fn copy_branch(&mut self, branch: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(branch.to_string()));
        self.notify(format!("Copied {branch}"), cx);
    }

    fn close_overlay_action(
        &mut self,
        _: &CloseOverlay,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model_picker_open {
            self.model_picker_open = false;
            cx.notify();
        }
    }

    fn toggle_sidebar_action(
        &mut self,
        _: &ToggleSidebar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_visible = !self.sidebar_visible;
        cx.notify();
    }

    fn toggle_details_action(
        &mut self,
        _: &ToggleDetails,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.details_visible = !self.details_visible;
        cx.notify();
    }

    fn new_thread_action(&mut self, _: &NewThread, window: &mut Window, cx: &mut Context<Self>) {
        self.new_thread(0, window, cx);
    }
}

// ---------------------------------------------------------------------------
// Small view helpers
// ---------------------------------------------------------------------------

fn icon(path: &'static str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(path).size(px(size)).text_color(color)
}

fn icon_button(id: impl Into<ElementId>, path: &'static str, size: f32) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(28.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .child(icon(path, size, theme::muted()))
}

fn project_avatar(project: &Project, size: f32) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .rounded(px(size * 0.3))
        .bg(project.bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.36))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(project.fg)
        .child(project.initials.clone())
}

fn status_dot(status: ThreadStatus) -> Div {
    let color = match status {
        ThreadStatus::Idle => theme::faint(),
        ThreadStatus::Working => theme::primary(),
        ThreadStatus::Approval => theme::amber(),
        ThreadStatus::Done => theme::green(),
        ThreadStatus::Error => theme::red(),
    };
    div().flex_none().size(px(6.)).rounded_full().bg(color)
}

fn section_label(label: &str) -> Div {
    div()
        .text_size(px(9.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::faint())
        .child(label.to_uppercase())
}

fn title_from_prompt(text: &str) -> String {
    let line = text.lines().next().unwrap_or(text).trim();
    let mut title = line.chars().take(52).collect::<String>();
    if line.chars().count() > 52 {
        title.push('…');
    }
    if title.is_empty() {
        "New thread".into()
    } else {
        title
    }
}

fn thread_row(thread: &Thread, selected: bool, cx: &mut Context<Rex>) -> Stateful<Div> {
    let id = thread.id;
    let mut title_row = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(if selected {
                    theme::foreground()
                } else {
                    theme::foreground_soft()
                })
                .child(thread.title.clone()),
        );
    if thread.status != ThreadStatus::Idle {
        title_row = title_row.child(status_dot(thread.status));
    }

    div()
        .id(("thread", thread.id as usize))
        .flex()
        .flex_col()
        .gap(px(3.))
        .w_full()
        .px(px(8.))
        .py(px(7.))
        .rounded(px(8.))
        .border_1()
        .border_color(if selected {
            theme::border()
        } else {
            rgba(0x00000000).into()
        })
        .when(selected, |this| this.bg(theme::selected()))
        .hover(|style| {
            style.bg(if selected {
                theme::selected()
            } else {
                theme::hover()
            })
        })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.select_thread(id, window, cx)
        }))
        .child(title_row)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .min_w(px(0.))
                .child(icon("icons/git-branch.svg", 10., theme::faint()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .font_family(theme::MONO)
                        .text_size(px(10.5))
                        .text_color(theme::subtle())
                        .child(thread.branch.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(10.5))
                        .text_color(theme::faint())
                        .child(thread.updated.clone()),
                ),
        )
}

fn branch_chip(branch: &str) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.))
        .h(px(24.))
        .px(px(8.))
        .rounded(px(6.))
        .bg(theme::raised())
        .border_1()
        .border_color(theme::border_soft())
        .child(icon("icons/git-branch.svg", 11., theme::subtle()))
        .child(
            div()
                .max_w(px(180.))
                .truncate()
                .font_family(theme::MONO)
                .text_size(px(10.5))
                .text_color(theme::muted())
                .child(branch.to_string()),
        )
}

fn details_action_row(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    trailing: Option<SharedString>,
    toast: &'static str,
    cx: &mut Context<Rex>,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(9.))
        .px(px(9.))
        .py(px(8.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| {
            if !toast.is_empty() {
                this.notify(toast, cx);
            }
        }))
        .child(
            div()
                .flex_none()
                .size(px(26.))
                .rounded(px(6.))
                .bg(theme::raised())
                .flex()
                .items_center()
                .justify_center()
                .child(icon(icon_path, 13., theme::muted())),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(theme::foreground_soft())
                        .child(title.into()),
                )
                .when_some(subtitle, |this, subtitle| {
                    this.child(
                        div()
                            .truncate()
                            .text_size(px(10.5))
                            .text_color(theme::subtle())
                            .child(subtitle),
                    )
                }),
        )
        .when_some(trailing, |this, trailing| {
            this.child(
                div()
                    .flex_none()
                    .text_size(px(10.5))
                    .text_color(theme::subtle())
                    .child(trailing),
            )
        })
        .child(icon("icons/chevron-right.svg", 11., theme::faint()))
}

// ---------------------------------------------------------------------------
// Message rendering
// ---------------------------------------------------------------------------

fn message_view(
    thread_id: u64,
    message: &Message,
    index: usize,
    cx: &mut Context<Rex>,
) -> AnyElement {
    match message {
        Message::User(text) => div()
            .w_full()
            .flex()
            .justify_end()
            .pb(px(20.))
            .child(
                div()
                    .max_w(relative(0.82))
                    .rounded(px(16.))
                    .rounded_br(px(5.))
                    .bg(theme::message_background())
                    .border_1()
                    .border_color(theme::border_soft())
                    .px(px(15.))
                    .py(px(10.))
                    .text_size(px(14.5))
                    .line_height(px(22.))
                    .text_color(theme::foreground())
                    .child(text.clone()),
            )
            .into_any_element(),
        Message::Assistant(text) => div()
            .w_full()
            .pb(px(20.))
            .child(markdown::render_markdown(text))
            .into_any_element(),
        Message::Work {
            label,
            expanded,
            details,
        } => work_message(thread_id, index, label, *expanded, details, cx).into_any_element(),
        Message::Diff {
            files,
            additions,
            deletions,
            dir,
        } => diff_message(*files, *additions, *deletions, dir).into_any_element(),
        Message::Command {
            command,
            output,
            ok,
        } => command_message(thread_id, index, command, output, *ok, cx).into_any_element(),
    }
}

fn work_message(
    thread_id: u64,
    index: usize,
    label: &str,
    expanded: bool,
    details: &[String],
    cx: &mut Context<Rex>,
) -> Div {
    let mut wrapper = div().w_full().pb(px(10.)).child(
        div()
            .id(ElementId::named_usize(
                "work",
                (thread_id as usize) * 1000 + index,
            ))
            .flex()
            .items_center()
            .gap(px(6.))
            .ml(px(-6.))
            .px(px(6.))
            .py(px(3.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_work(thread_id, index, cx)
            }))
            .child(icon(
                if expanded {
                    "icons/chevron-down.svg"
                } else {
                    "icons/chevron-right.svg"
                },
                11.,
                theme::subtle(),
            ))
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(label.to_string()),
            ),
    );

    if expanded {
        wrapper = wrapper.child(
            div()
                .ml(px(8.))
                .pl(px(14.))
                .border_l_1()
                .border_color(theme::border())
                .flex()
                .flex_col()
                .gap(px(5.))
                .py(px(4.))
                .children(details.iter().map(|detail| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(12.))
                        .text_color(theme::subtle())
                        .child(icon("icons/check.svg", 10., theme::faint()))
                        .child(detail.clone())
                })),
        );
    }

    wrapper
}

fn diff_message(files: usize, additions: usize, deletions: usize, dir: &str) -> Div {
    div().w_full().pb(px(20.)).child(
        div()
            .w_full()
            .rounded(px(10.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::card())
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .child(
                div()
                    .flex_none()
                    .size(px(28.))
                    .rounded(px(7.))
                    .bg(theme::raised())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("icons/file-diff.svg", 14., theme::muted())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::foreground_soft())
                            .child(format!(
                                "{files} files changed in {dir}"
                            )),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO)
                            .text_size(px(10.5))
                            .text_color(theme::subtle())
                            .child("queue.ts · sync.ts · notes.ts"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::green())
                            .child(format!("+{additions}")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::red())
                            .child(format!("−{deletions}")),
                    ),
            )
            .child(icon("icons/chevron-right.svg", 11., theme::faint())),
    )
}

fn command_message(
    thread_id: u64,
    index: usize,
    command: &str,
    output: &str,
    ok: bool,
    cx: &mut Context<Rex>,
) -> Div {
    let mut card = div()
        .rounded(px(10.))
        .border_1()
        .border_color(if ok {
            theme::border()
        } else {
            theme::amber_soft()
        })
        .bg(theme::card())
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(9.))
                .border_b_1()
                .border_color(theme::border_soft())
                .child(icon("icons/terminal.svg", 13., theme::muted()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .font_family(theme::MONO)
                        .text_size(px(11.5))
                        .text_color(theme::foreground_soft())
                        .child(command.to_string()),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if ok { theme::green() } else { theme::amber() })
                        .child(status_dot(if ok {
                            ThreadStatus::Done
                        } else {
                            ThreadStatus::Approval
                        }))
                        .child(if ok { "Done" } else { "Waiting" }),
                ),
        )
        .child(
            div()
                .px(px(12.))
                .py(px(9.))
                .font_family(theme::MONO)
                .text_size(px(11.5))
                .line_height(px(18.))
                .text_color(theme::subtle())
                .child(output.to_string()),
        );

    if !ok {
        let id = (thread_id as usize) * 1000 + index;
        card = card.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(12.))
                .py(px(8.))
                .border_t_1()
                .border_color(theme::border_soft())
                .child(
                    div()
                        .id(ElementId::named_usize("run-command", id))
                        .h(px(26.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(theme::primary())
                        .flex()
                        .items_center()
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::foreground())
                        .cursor_pointer()
                        .hover(|style| style.opacity(0.9))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.approve_command(thread_id, index, true, cx)
                        }))
                        .child("Run"),
                )
                .child(
                    div()
                        .id(ElementId::named_usize("skip-command", id))
                        .h(px(26.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(theme::raised())
                        .flex()
                        .items_center()
                        .text_size(px(11.))
                        .text_color(theme::muted())
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::hover()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.approve_command(thread_id, index, false, cx)
                        }))
                        .child("Skip"),
                ),
        );
    }

    div().w_full().pb(px(20.)).child(card)
}


fn toast_view(message: &str) -> Div {
    div()
        .absolute()
        .bottom(px(20.))
        .right(px(20.))
        .max_w(px(380.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(10.))
                .border_1()
                .border_color(theme::border())
                .bg(theme::card_raised())
                .shadow_lg()
                .px(px(12.))
                .py(px(8.))
                .child(icon("icons/check.svg", 12., theme::green()))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme::foreground_soft())
                        .child(message.to_string()),
                ),
        )
}

// ---------------------------------------------------------------------------
// Render
// ---------------------------------------------------------------------------

impl Render for Rex {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_active = window.is_window_active();
        let selected = self.selected_thread().cloned();

        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .size_full()
            .bg(theme::background())
            .text_color(theme::foreground())
            .font_family(theme::SANS)
            .text_size(px(14.))
            .on_action(cx.listener(Self::close_overlay_action))
            .on_action(cx.listener(Self::toggle_sidebar_action))
            .on_action(cx.listener(Self::toggle_details_action))
            .on_action(cx.listener(Self::new_thread_action));

        if self.sidebar_visible {
            root = root.child(self.render_sidebar(cx));
        }

        if let Some(thread) = selected.as_ref() {
            root = root.child(self.render_main(thread, window, cx));
            if self.details_visible {
                root = root.child(self.render_details(thread, cx));
            }
        } else {
            root = root.child(div().flex_1());
        }

        if self.model_picker_open {
            root = root.child(self.render_model_picker(cx));
        }
        if let Some(toast) = self.toast.clone() {
            root = root.child(toast_view(&toast));
        }

        root
    }
}

impl Rex {
    fn render_sidebar(&self, cx: &mut Context<Self>) -> Div {
        let projects = self.projects.clone();
        let threads = self.threads.clone();
        let selected = self.selected_thread;
        let query = self.search.read(cx).content().trim().to_lowercase();
        let has_query = !query.is_empty();

        let mut list = div().flex().flex_col();

        if has_query {
            let results = threads
                .iter()
                .filter(|thread| {
                    let project_name = projects
                        .get(thread.project)
                        .map(|project| project.name.as_str())
                        .unwrap_or("");
                    thread.title.to_lowercase().contains(&query)
                        || thread.branch.to_lowercase().contains(&query)
                        || project_name.to_lowercase().contains(&query)
                })
                .cloned()
                .collect::<Vec<_>>();

            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(px(12.))
                    .px(px(6.))
                    .child(section_label("Results"))
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(theme::faint())
                            .child(results.len().to_string()),
                    ),
            );

            if results.is_empty() {
                list = list.child(
                    div()
                        .mt(px(16.))
                        .px(px(6.))
                        .text_size(px(12.))
                        .text_color(theme::faint())
                        .child("No threads found."),
                );
            }

            for thread in &results {
                list = list.child(thread_row(thread, selected == Some(thread.id), cx));
            }
        } else {
            for (project_index, project) in projects.iter().enumerate() {
                let project_threads = threads
                    .iter()
                    .filter(|thread| thread.project == project_index && !thread.settled)
                    .cloned()
                    .collect::<Vec<_>>();

                let mut section = div().flex().flex_col().mt(px(12.)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .px(px(6.))
                        .py(px(4.))
                        .child(project_avatar(project, 18.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::muted())
                                .child(project.name.clone()),
                        )
                        .child(
                            div()
                                .id(("new-project-thread", project_index))
                                .size(px(20.))
                                .rounded(px(5.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::hover()))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.new_thread(project_index, window, cx)
                                }))
                                .child(icon("icons/plus.svg", 12., theme::subtle())),
                        ),
                );

                if project_threads.is_empty() {
                    section = section.child(
                        div()
                            .pl(px(31.))
                            .py(px(4.))
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child("No open threads"),
                    );
                } else {
                    for thread in &project_threads {
                        section =
                            section.child(thread_row(thread, selected == Some(thread.id), cx));
                    }
                }

                list = list.child(section);
            }

            let settled = threads
                .iter()
                .filter(|thread| thread.settled)
                .cloned()
                .collect::<Vec<_>>();

            if !settled.is_empty() {
                let mut section = div().flex().flex_col().mt(px(14.)).child(
                    div()
                        .id("settled-header")
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(6.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::hover()))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settled_open = !this.settled_open;
                            cx.notify();
                        }))
                        .child(icon(
                            if self.settled_open {
                                "icons/chevron-down.svg"
                            } else {
                                "icons/chevron-right.svg"
                            },
                            11.,
                            theme::faint(),
                        ))
                        .child(section_label("Settled"))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(theme::faint())
                                .child(settled.len().to_string()),
                        ),
                );

                if self.settled_open {
                    for thread in &settled {
                        section =
                            section.child(thread_row(thread, selected == Some(thread.id), cx));
                    }
                }
                list = list.child(section);
            }
        }

        let search_row = div()
            .px(px(12.))
            .pb(px(8.))
            .child(
                div()
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .rounded(px(8.))
                    .bg(theme::raised())
                    .border_1()
                    .border_color(theme::border_soft())
                    .text_color(theme::foreground())
                    .child(icon("icons/search.svg", 13.5, theme::subtle()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(12.5))
                            .child(self.search.clone()),
                    )
                    .when(has_query, |this| {
                        this.child(
                            div()
                                .id("clear-search")
                                .size(px(18.))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::hover()))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.search
                                        .update(cx, |search, cx| search.set_content("", cx));
                                }))
                                .child(icon("icons/x.svg", 10., theme::subtle())),
                        )
                    }),
            );

        div()
            .flex_none()
            .h_full()
            .w(px(276.))
            .flex()
            .flex_col()
            .bg(theme::sidebar())
            .border_r_1()
            .border_color(theme::border_soft())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(14.))
                    .pt(px(14.))
                    .pb(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .size(px(22.))
                            .rounded(px(6.))
                            .bg(theme::foreground())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::background())
                            .child("T3"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::foreground())
                                    .child("rex"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme::faint())
                                    .child("harbor workspace"),
                            ),
                    )
                    .child(
                        icon_button("new-thread-top", "icons/square-pen.svg", 15.).on_click(
                            cx.listener(|this, _, _window, cx| {
                                let entity = cx.entity();
                                let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
                                    files: false,
                                    directories: true,
                                    multiple: false,
                                    prompt: Some("Select a folder to work in".into()),
                                });
                                cx.spawn(async move |_this, cx| {
                                    if let Ok(Ok(Some(paths))) = rx.await
                                        && !paths.is_empty()
                                    {
                                        let folder = paths[0].clone();
                                        entity
                                            .update(cx, |this, cx| {
                                                let name = folder
                                                    .file_name()
                                                    .map(|n| n.to_string_lossy().to_string())
                                                    .unwrap_or_else(|| "workspace".to_string());
                                                let initials: String =
                                                    name.chars().take(2).collect::<String>().to_uppercase();
                                                let root = folder.to_string_lossy().to_string();
                                                let project_index = this.projects.len();
                                                this.projects.push(Project {
                                                    name,
                                                    initials,
                                                    fg: theme::primary(),
                                                    bg: theme::raised(),
                                                    root: root.clone(),
                                                });
                                                let id = this.next_thread_id;
                                                this.next_thread_id += 1;
                                                this.threads.insert(
                                                    0,
                                                    Thread {
                                                        id,
                                                        project: project_index,
                                                        title: "New thread".into(),
                                                        branch: "main".into(),
                                                        updated: "now".into(),
                                                        status: ThreadStatus::Idle,
                                                        settled: false,
                                                        messages: Vec::new(),
                                                        opencode_session: None,
                                                    },
                                                );
                                                this.selected_thread = Some(id);
                                                this.settled_open = true;
                                                this.composer.update(cx, |composer, cx| composer.clear(cx));
                                                this.scroll.scroll_to_bottom();
                                                cx.notify();
                                            })
                                            .ok();
                                    }
                                })
                                .detach();
                            }),
                        ),
                    ),
            )
            .child(search_row)
            .child(
                div()
                    .id("sidebar-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(8.))
                    .pb(px(8.))
                    .child(list),
            )
            .child(
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(theme::border_soft())
                    .p(px(8.))
                    .child(
                        div()
                            .id("settings-row")
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .px(px(6.))
                            .py(px(6.))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .hover(|style| style.bg(theme::hover()))
                            .on_click(cx.listener(|this, _, _, cx| {
                                
                            }))
                            .child(
                                div()
                                    .flex_none()
                                    .size(px(22.))
                                    .rounded_full()
                                    .bg(rgb(0x1f2937))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0x93c5fd))
                                    .child("A"),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme::foreground_soft())
                                            .child("ansh"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .text_color(theme::faint())
                                            .child("Local workspace"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("sound-toggle")
                                    .size(px(24.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(theme::hover()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.sound_enabled = !this.sound_enabled;
                                        cx.notify();
                                    }))
                                    .child(icon(
                                        if self.sound_enabled {
                                            "icons/speaker.svg"
                                        } else {
                                            "icons/speaker-off.svg"
                                        },
                                        13.,
                                        theme::subtle(),
                                    )),
                            )
                            .child(icon("icons/settings.svg", 14., theme::subtle())),
                    ),
            )
    }

    fn render_main(
        &self,
        thread: &Thread,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .flex_col()
            .bg(theme::background())
            .child(self.render_header(thread, cx))
            .child(self.render_timeline(thread, cx))
            .child(self.render_composer(window, cx))
    }

    fn render_header(&self, thread: &Thread, cx: &mut Context<Self>) -> Div {
        let project = self.projects.get(thread.project);

        let mut left = div()
            .flex_1()
            .min_w(px(0.))
            .overflow_hidden()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                icon_button("header-sidebar", "icons/panel-left.svg", 15.).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.sidebar_visible = !this.sidebar_visible;
                        cx.notify();
                    }),
                ),
            );

        if let Some(project) = project {
            left = left
                .child(project_avatar(project, 18.))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child(project.name.clone()),
                );
        }

        left = left
            .child(icon("icons/chevron-right.svg", 11., theme::faint()))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::foreground())
                    .child(thread.title.clone()),
            );

        if thread.status == ThreadStatus::Approval {
            left = left.child(status_dot(ThreadStatus::Approval));
        } else if thread.status == ThreadStatus::Working || self.pending.contains(&thread.id) {
            left = left.child(status_dot(ThreadStatus::Working));
        }

        let right = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                icon_button("header-open-editor", "icons/square-pen.svg", 14.).on_click(
                    cx.listener(|this, _, _, cx| {
                    }),
                ),
            )
            .child(
                icon_button("header-details", "icons/panel-right.svg", 15.)
                    .when(self.details_visible, |this| this.bg(theme::selected()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.details_visible = !this.details_visible;
                        cx.notify();
                    })),
            );

        div()
            .flex_none()
            .h(px(48.))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .border_b_1()
            .border_color(theme::border_soft())
            .child(left)
            .child(right)
    }

    fn render_timeline(&self, thread: &Thread, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut content = div()
            .w_full()
            .max_w(px(736.))
            .px(px(28.))
            .pt(px(26.))
            .pb(px(28.))
            .flex()
            .flex_col();

        if thread.messages.is_empty() {
            content = content.child(self.render_empty_state(cx));
        } else {
            for (index, message) in thread.messages.iter().enumerate() {
                content = content.child(message_view(thread.id, message, index, cx));
            }
            if self.pending.contains(&thread.id) {
                content = content.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .pt(px(4.))
                        .pb(px(16.))
                        .child(icon("icons/loader.svg", 13., theme::primary()))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme::muted())
                                .child("rex is working…"),
                        ),
                );
            }
        }

        div()
            .id("timeline-scroll")
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().w_full().flex().justify_center().child(content))
    }

    fn render_empty_state(&self, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(88.))
            .pb(px(24.))
            .child(
                div()
                    .size(px(44.))
                    .rounded(px(12.))
                    .bg(theme::raised())
                    .border_1()
                    .border_color(theme::border())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("icons/sparkles.svg", 20., theme::primary())),
            )
            .child(
                div()
                    .mt(px(16.))
                    .text_size(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::foreground())
                    .child("What are we building?"),
            )
            .child(
                div()
                    .mt(px(6.))
                    .max_w(px(420.))
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .text_color(theme::muted())
                    .text_center()
                    .child(
                        "Describe a task and rex will plan the change, edit the code, and verify it before handing back.",
                    ),
            )
    }

    fn render_composer(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let focused = self.composer.read(cx).focus_handle(cx).is_focused(window);
        let has_content = !self.composer.read(cx).content().trim().is_empty();
        let permission = PERMISSIONS[self.permission];
        let permission_icon = match self.permission {
            0 => "icons/shield.svg",
            1 => "icons/sparkles.svg",
            _ => "icons/lock.svg",
        };
        let model_name = self
            .models
            .get(self.model)
            .cloned()
            .unwrap_or_else(|| "opencode/beam-free".to_string());
        let model_label = model_name;

        let footer = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .px(px(7.))
            .pb(px(7.))
            .pt(px(2.))
            .child(
                icon_button("attach", "icons/paperclip.svg", 14.).on_click(
                    cx.listener(|this, _, window, cx| this.insert_mention(window, cx)),
                ),
            )
            .child(
                div()
                    .id("permission-chip")
                    .h(px(26.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hover()))
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_permission(cx)))
                    .child(icon(permission_icon, 12., theme::muted()))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::muted())
                            .child(permission),
                    ),
            )
            .child(
                div()
                    .id("model-chip")
                    .h(px(26.))
                    .px(px(7.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .cursor_pointer()
                    .when(self.model_picker_open, |this| this.bg(theme::selected()))
                    .hover(|style| style.bg(theme::hover()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model_picker_open = !this.model_picker_open;
                        cx.notify();
                    }))
                    .child(icon("icons/sparkles.svg", 12., theme::primary()))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::muted())
                            .child(model_label),
                    )
                    .child(icon("icons/chevron-down.svg", 10., theme::faint())),
            )
            .child(div().flex_1())
            .child(
                icon_button("mic", "icons/mic.svg", 14.).on_click(cx.listener(
                    |this, _, _, cx| {},
                )),
            )
            .child(
                div()
                    .id("send-button")
                    .flex_none()
                    .ml(px(4.))
                    .size(px(28.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(has_content, |this| {
                        this.bg(theme::primary())
                            .cursor_pointer()
                            .hover(|style| style.opacity(0.9))
                    })
                    .when(!has_content, |this| this.bg(theme::raised()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.composer
                            .update(cx, |composer, cx| composer.submit(cx));
                    }))
                    .child(icon(
                        "icons/arrow-up.svg",
                        14.,
                        if has_content {
                            theme::foreground()
                        } else {
                            theme::faint()
                        },
                    )),
            );

        div()
            .flex_none()
            .w_full()
            .px(px(22.))
            .pb(px(14.))
            .pt(px(10.))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .id("composer-card")
                    .w_full()
                    .max_w(px(736.))
                    .rounded(px(14.))
                    .border_1()
                    .border_color(if focused {
                        theme::focus_border()
                    } else {
                        theme::border()
                    })
                    .bg(rgb(0x0e0e0e))
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.focus_composer(window, cx)
                    }))
                    .child(
                        div()
                            .px(px(14.))
                            .pt(px(11.))
                            .child(self.composer.clone()),
                    )
                    .child(footer),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(10.))
                    .text_color(theme::faint())
                    .child("Enter to send · Shift+Enter for a new line"),
            )
    }

    fn render_details(&self, thread: &Thread, cx: &mut Context<Self>) -> Div {
        let project = self.projects.get(thread.project);

        let content = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .p(px(14.))
            .child(self.details_environment(project))
            .child(self.details_workspace(cx))
            .child(self.details_version_control(thread, cx))
            .child(
                div()
                    .mt(px(4.))
                    .pt(px(12.))
                    .border_t_1()
                    .border_color(theme::border_soft())
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(theme::faint())
                            .child("THREAD ID"),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO)
                            .text_size(px(10.))
                            .text_color(theme::subtle())
                            .child(format!("thr_{:04x}", thread.id)),
                    ),
            );

        div()
            .flex_none()
            .w(px(300.))
            .h_full()
            .flex()
            .flex_col()
            .bg(theme::sidebar())
            .border_l_1()
            .border_color(theme::border_soft())
            .child(
                div()
                    .flex_none()
                    .h(px(48.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(theme::border_soft())
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::foreground_soft())
                            .child("Thread details"),
                    )
                    .child(
                        icon_button("details-close", "icons/x.svg", 13.).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.details_visible = false;
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .id("details-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(content),
            )
    }

    fn details_environment(&self, project: Option<&Project>) -> Div {
        let mut card = div()
            .rounded(px(10.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::card())
            .p(px(11.));

        if let Some(project) = project {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(project_avatar(project, 28.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::foreground_soft())
                                    .child(project.name.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .font_family(theme::MONO)
                                    .text_size(px(10.))
                                    .text_color(theme::subtle())
                                    .child(project.root.clone()),
                            ),
                    ),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(section_label("Workspace"))
            .child(card)
    }

    fn details_workspace(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(section_label("Editor & scripts"))
            .child(details_action_row(
                "open-editor",
                "icons/square-pen.svg",
                "Open in editor",
                Some("VS Code".into()),
                Some("Ctrl O".into()),
                "",
                cx,
            ))
            .child(details_action_row(
                "project-script",
                "icons/plus.svg",
                "Add project script",
                None,
                None,
                "",
                cx,
            ))
    }

    fn details_version_control(&self, thread: &Thread, cx: &mut Context<Self>) -> Div {
        let branch = thread.branch.clone();

        let section = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(section_label("Version control"))
            .child(
                div()
                    .id("branch-row")
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(9.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.copy_branch(&branch, cx)
                    }))
                    .child(
                        div()
                            .flex_none()
                            .size(px(26.))
                            .rounded(px(6.))
                            .bg(theme::raised())
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("icons/git-branch.svg", 13., theme::muted())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::foreground_soft())
                                    .child("Branch"),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .font_family(theme::MONO)
                                    .text_size(px(10.5))
                                    .text_color(theme::muted())
                                    .child(thread.branch.clone()),
                            ),
                    )
                    .child(icon("icons/copy.svg", 11., theme::faint())),
            )
            .child(details_action_row(
                "commit-push",
                "icons/git-commit.svg",
                "Commit or push",
                None,
                None,
                "",
                cx,
            ));

        section
    }

    fn render_model_picker(&self, cx: &mut Context<Self>) -> Div {
        let popover = div()
            .id("model-popover")
            .w(px(360.))
            .rounded(px(12.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::popover())
            .shadow_lg()
            .p(px(8.))
            .occlude()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(6.))
                    .pb(px(6.))
                    .child(icon("icons/sparkles.svg", 12., theme::primary()))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::muted())
                            .child("Select model"),
                    ),
            )
            .when(self.models.is_empty(), |this| {
                this.child(
                    div()
                        .px(px(8.))
                        .py(px(10.))
                        .text_size(px(12.))
                        .text_color(theme::subtle())
                        .child("Loading models…"),
                )
            })
            .children(self.models.clone().into_iter().enumerate().map(|(index, model)| {
                let selected = self.model == index;
                let mut row = div()
                    .id(ElementId::named_usize("model-option", index))
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(8.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(selected, |this| this.bg(theme::selected()))
                    .hover(|style| style.bg(theme::hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model = index;
                        this.model_picker_open = false;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(if selected {
                                        theme::foreground()
                                    } else {
                                        theme::foreground_soft()
                                    })
                                    .child(model.clone()),
                            )

                    );
                if selected {
                    row = row.child(icon("icons/check.svg", 13., theme::primary()));
                }
                row
            }))
            .child(div().my(px(6.)).h(px(1.)).bg(theme::border_soft()))
            .child(
                div()
                    .px(px(6.))
                    .pb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::faint())
                    .child("REASONING EFFORT"),
            )
            .child(
                div()
                    .flex()
                    .gap(px(4.))
                    .px(px(2.))
                    .children(EFFORTS.iter().enumerate().map(|(index, effort)| {
                        let selected = self.effort == index;
                        div()
                            .id(ElementId::named_usize("effort", index))
                            .flex_1()
                            .h(px(26.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .when(selected, |this| this.bg(theme::primary_soft()))
                            .hover(|style| style.bg(theme::hover()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.effort = index;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(if selected {
                                        theme::primary()
                                    } else {
                                        theme::muted()
                                    })
                                    .child(*effort),
                            )
                    })),
            );

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .flex()
            .items_end()
            .justify_center()
            .pb(px(150.))
            .child(
                div()
                    .id("model-backdrop")
                    .bg(rgba(0x00000066))
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(px(0.))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.model_picker_open = false;
                        cx.notify();
                    })),
            )
            .child(popover)
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    Application::new()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("backspace", input::Backspace, Some("TextInput")),
                KeyBinding::new("delete", input::Delete, Some("TextInput")),
                KeyBinding::new("left", input::Left, Some("TextInput")),
                KeyBinding::new("right", input::Right, Some("TextInput")),
                KeyBinding::new("shift-left", input::SelectLeft, Some("TextInput")),
                KeyBinding::new("shift-right", input::SelectRight, Some("TextInput")),
                KeyBinding::new("cmd-a", input::SelectAll, Some("TextInput")),
                KeyBinding::new("cmd-v", input::Paste, Some("TextInput")),
                KeyBinding::new("cmd-c", input::Copy, Some("TextInput")),
                KeyBinding::new("cmd-x", input::Cut, Some("TextInput")),
                KeyBinding::new("home", input::Home, Some("TextInput")),
                KeyBinding::new("end", input::End, Some("TextInput")),
                KeyBinding::new("enter", input::Submit, Some("Composer")),
                KeyBinding::new("shift-enter", input::InsertNewline, Some("Composer")),
                KeyBinding::new("up", input::MoveUp, Some("Composer")),
                KeyBinding::new("down", input::MoveDown, Some("Composer")),
                KeyBinding::new("escape", CloseOverlay, None),
                KeyBinding::new("cmd-b", ToggleSidebar, None),
                KeyBinding::new("cmd-j", ToggleDetails, None),
                KeyBinding::new("cmd-n", NewThread, None),
            ]);

            let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(1080.), px(680.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("rex".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    app_id: Some("rex".into()),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(Rex::new);
                    let view_for_models = view.clone();
                    let (tx, rx) = smol::channel::unbounded();
                    std::thread::spawn(move || {
                        let models = opencode::list_models();
                        tx.send_blocking(models).ok();
                    });
                    cx.spawn(async move |cx| {
                        if let Ok(models) = rx.recv().await {
                            view_for_models
                                .update(cx, |this, cx| {
                                    this.models = models;
                                    if let Some(idx) =
                                        this.models.iter().position(|m| m == "opencode/beam-free")
                                    {
                                        this.model = idx;
                                    }
                                    cx.notify();
                                })
                                .ok();
                        }
                    })
                    .detach();
                    window.set_window_title("rex");
                    window.focus(&view.read(cx).composer.read(cx).focus_handle(cx));
                    view
                },
            )
            .expect("failed to open T3 Code window");

            cx.activate(true);
        });
}
