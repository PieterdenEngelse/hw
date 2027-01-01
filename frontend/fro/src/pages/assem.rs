use crate::api;
use crate::app::Route;
use crate::components::{Tile, TileGrid, NOTE_CLASS};
use crate::course::{Course, COURSES};
use crate::pages::{assemblers, isa, platforms, simulators, statements, system, variant_diff};
use dioxus::prelude::*;

#[component]
pub fn Assem() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            p { class: "text-base leading-relaxed",
                "x86-64 and AArch64 are instruction set architectures (ISAs), not assemblers. An assembler is a software tool (such as NASM, GAS, MASM) used to convert assembly language into machine code."
            }
            TileGrid {
                isa::IsasTile {}
                platforms::PlatformsTile {}
                assemblers::AssemblersTile {}
                simulators::SimulatorsTile {}
                SystemTile { system: &system::LINUX, to: Route::LinuxPage {} }
                SystemTile { system: &system::WINDOWS, to: Route::WindowsPage {} }
                Tile { title: "Diff", info: variant_diff::INFO, to: Route::DiffPage {},
                    p { class: NOTE_CLASS, "{variant_diff::SUMMARY}" }
                }
            }
            TileGrid {
                for c in COURSES {
                    CourseTile { key: "{c.slug}", slug: c.slug }
                }
                statements::StatementsTile {}
            }
        }
    }
}

/// One of the two tiles on top: Linux or Windows, linking to its page.
#[component]
fn SystemTile(system: &'static system::System, to: Route) -> Element {
    rsx! {
        Tile { title: system.title, info: system.info, to,
            p { class: NOTE_CLASS, "{system.summary}" }
        }
    }
}

#[component]
fn CourseTile(slug: &'static str) -> Element {
    let course: &Course = crate::course::course(slug).expect("listed");
    rsx! {
        Tile {
            title: course.title,
            info: format!("{}\n\nEight lessons for beginners, each with an example and an exercise you can edit and run here. Every lesson has a Linux and a Windows version; the app shows the one for the system it runs on.", course.summary),
            to: Route::CoursePage { course: slug.to_string() },
            p { class: NOTE_CLASS, "{course.summary}" }
        }
    }
}

/// Whether this machine can run the course's exercises, and if not, why.
#[component]
pub fn ToolsLine(arch: &'static str) -> Element {
    let tools = use_resource(move || api::run_tools(arch));
    let tools = tools.read().clone();
    match tools {
        None => rsx! {
            p { class: NOTE_CLASS, "Checking whether exercises can run here…" }
        },
        Some(Err(e)) => rsx! {
            p { class: "text-sm text-error", "Exercises cannot run: {e}" }
        },
        Some(Ok(t)) => match t.missing {
            Some(m) => rsx! {
                p { class: "text-sm text-warning", "Exercises cannot run here: {m}. Run the app from the dev shell, or just install-tools for the installed copy." }
            },
            None => {
                let names: Vec<String> = t.tools.iter().filter_map(|x| x.name.clone()).collect();
                rsx! {
                    p { class: NOTE_CLASS, "Exercises run here with {names.join(\", \")}." }
                }
            }
        },
    }
}
