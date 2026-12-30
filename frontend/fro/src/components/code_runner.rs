//! An editable program with a Run button: assembled, linked and run by the
//! backend (POST /api/run/{arch}), every step's outcome shown. With an
//! `expect`, the run is also checked against it. With `blocked`, Run is
//! off and the reason shown: the program is for another OS than the one
//! the backend runs on.
use crate::api::{self, RunOutcome, RunStep};
use crate::components::NOTE_CLASS;
use crate::course::Expect;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
enum State {
    Idle,
    Running,
    /// The backend did not answer at all.
    Unreachable(String),
    Done(RunOutcome),
}

#[component]
pub fn CodeRunner(
    arch: String,
    initial: String,
    #[props(default)] expect: Option<Expect>,
    #[props(default)] solution: Option<String>,
    #[props(default)] blocked: Option<String>,
) -> Element {
    let mut code = use_signal(|| initial.clone());
    let mut state = use_signal(|| State::Idle);
    // A new lesson reuses this component: start over from its program.
    let mut seen = use_signal(|| initial.clone());
    if *seen.peek() != initial {
        seen.set(initial.clone());
        code.set(initial.clone());
        state.set(State::Idle);
    }
    let rows = code.read().lines().count().clamp(8, 40) + 1;
    let running = *state.read() == State::Running;
    let off = running || blocked.is_some();

    let run = {
        let arch = arch.clone();
        move |_| {
            let arch = arch.clone();
            spawn(async move {
                state.set(State::Running);
                let src = code.peek().clone();
                state.set(match api::run(&arch, &src).await {
                    Ok(o) => State::Done(o),
                    Err(e) => State::Unreachable(e),
                });
            });
        }
    };

    rsx! {
        div { class: "flex flex-col gap-3",
            textarea {
                class: "textarea textarea-bordered w-full font-mono text-sm leading-snug",
                spellcheck: "false",
                autocomplete: "off",
                rows: "{rows}",
                value: "{code}",
                oninput: move |e| code.set(e.value()),
            }
            div { class: "flex flex-wrap items-center gap-2",
                button { class: "btn btn-primary btn-sm", disabled: off, onclick: run,
                    if running { "Running…" } else { "Run" }
                }
                button {
                    class: "btn btn-ghost btn-sm",
                    onclick: {
                        let initial = initial.clone();
                        move |_| {
                            code.set(initial.clone());
                            state.set(State::Idle);
                        }
                    },
                    "Start over"
                }
                if let Some(sol) = solution.clone() {
                    button {
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| {
                            code.set(sol.clone());
                            state.set(State::Idle);
                        },
                        "Show solution"
                    }
                }
            }
            if let Some(why) = &blocked {
                p { class: NOTE_CLASS, "{why}" }
            }
            match &*state.read() {
                State::Idle => rsx! {},
                State::Running => rsx! {
                    p { class: NOTE_CLASS, "Assembling, linking and running…" }
                },
                State::Unreachable(e) => rsx! {
                    p { class: "text-sm text-error", "{e}" }
                },
                State::Done(o) => rsx! {
                    Outcome { outcome: o.clone(), expect: expect.clone() }
                },
            }
        }
    }
}

#[component]
fn Outcome(outcome: RunOutcome, expect: Option<Expect>) -> Element {
    if let Some(e) = &outcome.error {
        return rsx! {
            p { class: "text-sm text-error", "Cannot run exercises: {e}" }
        };
    }
    let failed_at = |s: &Option<RunStep>| {
        s.as_ref()
            .is_some_and(|s| s.exit_code != Some(0) || s.timed_out)
    };
    if failed_at(&outcome.assemble) {
        return rsx! {
            StepError { what: "The assembler found a problem", step: outcome.assemble.clone().unwrap_or_default() }
        };
    }
    if failed_at(&outcome.link) {
        return rsx! {
            StepError { what: "The linker found a problem", step: outcome.link.clone().unwrap_or_default() }
        };
    }
    if let Some(why) = &outcome.not_run {
        return rsx! {
            div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-200 p-3",
                p { class: "text-sm font-semibold text-success", "Built: it assembles and links without errors." }
                p { class: "text-sm", "Not run here: {why}." }
            }
        };
    }
    let Some(r) = outcome.run.clone() else {
        return rsx! {
            p { class: "text-sm text-error", "No run result from the backend." }
        };
    };
    let ending = if r.timed_out {
        "Stopped after 5 seconds: it was still running (an endless loop?).".to_string()
    } else if let Some(sig) = r.signal {
        let name = match sig {
            11 => " - segmentation fault: it read or wrote memory it may not touch",
            4 => " - illegal instruction",
            8 => " - arithmetic error, such as dividing by zero",
            _ => "",
        };
        format!("Crashed with signal {sig}{name}.")
    } else if let Some(crash) = r.exit_code.and_then(windows_crash) {
        crash
    } else {
        format!(
            "Exit code {}",
            r.exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "?".into())
        )
    };
    let verdict = expect.as_ref().map(|e| {
        let exit_ok = e
            .exit
            .is_none_or(|x| r.exit_code == Some(x) && !r.timed_out);
        let out_ok = e.out.as_ref().is_none_or(|o| &r.stdout == o);
        let mut want = Vec::new();
        if let Some(o) = &e.out {
            want.push(format!("print {o:?}"));
        }
        if let Some(x) = e.exit {
            want.push(format!("exit with code {x}"));
        }
        (exit_ok && out_ok, want.join(" and "))
    });

    rsx! {
        div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-200 p-3",
            if let Some((ok, want)) = verdict {
                if ok {
                    p { class: "text-sm font-semibold text-success", "Correct: it does what the exercise asks." }
                } else {
                    p { class: "text-sm font-semibold text-warning", "Not yet: the exercise wants it to {want}." }
                }
            }
            p { class: "text-sm", "{ending}" }
            if !r.stdout.is_empty() {
                div {
                    p { class: "text-sm text-base-content/70", "Printed:" }
                    pre { class: "overflow-x-auto whitespace-pre-wrap font-mono text-sm", "{r.stdout}" }
                }
            }
            if !r.stderr.is_empty() {
                div {
                    p { class: "text-sm text-base-content/70", "Error output:" }
                    pre { class: "overflow-x-auto whitespace-pre-wrap font-mono text-sm text-error", "{r.stderr}" }
                }
            }
            if r.truncated {
                p { class: NOTE_CLASS, "Output cut at 64 KiB." }
            }
        }
    }
}

/// A Windows program that crashed ends with an NTSTATUS code as its exit
/// code: the common ones, named.
fn windows_crash(code: i32) -> Option<String> {
    let name = match code as u32 {
        0xC000_0005 => "access violation: it read or wrote memory it may not touch",
        0xC000_001D => "illegal instruction",
        0xC000_0094 => "integer division by zero",
        0xC000_0095 => "integer overflow",
        0xC000_00FD => "stack overflow",
        0xC000_0409 => "the program stopped itself (stack buffer overrun or fail-fast)",
        _ => return None,
    };
    Some(format!(
        "Crashed - {name} (exit code {:#010X}).",
        code as u32
    ))
}

#[component]
fn StepError(what: String, step: RunStep) -> Element {
    // The assembler names the file prog.s; the line numbers are the editor's.
    let msg: String = step
        .stderr
        .lines()
        .filter(|l| !l.ends_with("Assembler messages:"))
        .map(|l| l.replacen("prog.s:", "line ", 1).replacen("prog.o:", "", 1))
        .collect::<Vec<_>>()
        .join("\n");
    rsx! {
        div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-200 p-3",
            p { class: "text-sm font-semibold text-error", "{what}:" }
            if step.timed_out {
                p { class: "text-sm", "It took over 5 seconds." }
            }
            pre { class: "overflow-x-auto whitespace-pre-wrap font-mono text-sm", "{msg}" }
        }
    }
}
