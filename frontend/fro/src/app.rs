//! Router, layout, and the chrome every page shares.
//!
//! The backend serves this bundle with a ServeDir that falls back to
//! index.html, so a client-side route survives a reload or a pasted link.
use crate::components::Header;
use crate::pages::{
    AddLinePage, AppPage, Assem, AssemblerPage, AssemblerStatementsPage, AssemblersPage,
    CoursePage, CpulatorRegistersPage, CpulatorSystemsPage, DiffPage, ExerciseItemPage,
    ExercisePartPage, ExercisesCoursePage, ExercisesGroupPage, ExercisesPage, Home, IsaAxisPage,
    IsaDiffsPage, IsaSubPage, IsasPage, LessonPage, LinuxEntryPage, LinuxPage, LinuxTopicPage,
    PageNotFound, PlatformTopicPage, PlatformsPage, ProcessorPage, ProcessorPartPage,
    ProcessorSubTopicPage, ProcessorTopicPage, RegisterFamilyPage, RegisterHierarchyDiagramPage,
    RegisterHierarchyDiagramsPage, RegisterHierarchyPage, RegisterLevelsPage, RegisterTopicPage,
    RegistersBottomUpPage, RegistersModeSetPage, RegistersModesPage, RegistersPage,
    RegistersTopDownCatPage, RegistersTopDownPage, SecAppInstallPage, SecAppPage, SecAppsPage,
    SecSubPage, SecSystemPage, SecToolsPage, SecTopicPage, SimulatorPage, SimulatorsPage,
    StatementDiffsPage, StatementPage, StatementSubPage, StatementsPage, WindowsEntryPage,
    WindowsPage, WindowsTopicPage,
};
use dioxus::prelude::*;
use dioxus_router::{Outlet, Routable, Router};

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Layout)]
        #[route("/")]
        Home {},
        #[route("/app")]
        AppPage {},
        #[route("/assem")]
        Assem {},
        #[route("/processor")]
        ProcessorPage {},
        #[route("/processor/:part")]
        ProcessorPartPage { part: String },
        #[route("/processor/:part/:topic")]
        ProcessorTopicPage { part: String, topic: String },
        #[route("/processor/:part/:topic/:sub")]
        ProcessorSubTopicPage { part: String, topic: String, sub: String },
        #[route("/sec/:system")]
        SecSystemPage { system: String },
        #[route("/sec/:system/tools")]
        SecToolsPage { system: String },
        #[route("/sec/:system/apps")]
        SecAppsPage { system: String },
        #[route("/sec/:system/apps/:app")]
        SecAppPage { system: String, app: String },
        #[route("/sec/:system/apps/:app/install")]
        SecAppInstallPage { system: String, app: String },
        #[route("/sec/:system/:topic")]
        SecTopicPage { system: String, topic: String },
        #[route("/sec/:system/:topic/:sub")]
        SecSubPage { system: String, topic: String, sub: String },
        #[route("/exercises")]
        ExercisesPage {},
        #[route("/exercises/:course")]
        ExercisesCoursePage { course: String },
        #[route("/exercises/:course/:group")]
        ExercisesGroupPage { course: String, group: String },
        #[route("/exercises/:course/:group/:item")]
        ExerciseItemPage { course: String, group: String, item: String },
        #[route("/exercises/:course/:group/:item/:part")]
        ExercisePartPage { course: String, group: String, item: String, part: String },
        #[route("/registers")]
        RegistersPage {},
        #[route("/registers/top-down")]
        RegistersTopDownPage {},
        #[route("/registers/top-down/compiler/add-line")]
        AddLinePage {},
        #[route("/registers/top-down/:cat")]
        RegistersTopDownCatPage { cat: String },
        #[route("/registers/user-kernel")]
        RegistersModesPage {},
        #[route("/registers/user-kernel/:set")]
        RegistersModeSetPage { set: String },
        #[route("/registers/bottom-up")]
        RegistersBottomUpPage {},
        #[route("/registers/hierarchy")]
        RegisterHierarchyPage {},
        #[route("/registers/hierarchy/diagrams")]
        RegisterHierarchyDiagramsPage {},
        #[route("/registers/hierarchy/diagrams/:diagram")]
        RegisterHierarchyDiagramPage { diagram: String },
        #[route("/registers/levels")]
        RegisterLevelsPage {},
        #[route("/registers/about/:topic")]
        RegisterTopicPage { topic: String },
        #[route("/registers/:family")]
        RegisterFamilyPage { family: String },
        // Static segments win over /assem/:course (dioxus-router sorts them first).
        #[route("/assem/diff")]
        DiffPage {},
        #[route("/assem/linux")]
        LinuxPage {},
        #[route("/assem/linux/about/:topic")]
        LinuxTopicPage { topic: String },
        #[route("/assem/linux/:entry")]
        LinuxEntryPage { entry: String },
        #[route("/assem/windows")]
        WindowsPage {},
        #[route("/assem/windows/about/:topic")]
        WindowsTopicPage { topic: String },
        #[route("/assem/windows/:entry")]
        WindowsEntryPage { entry: String },
        #[route("/assem/isas")]
        IsasPage {},
        #[route("/assem/isas/:axis")]
        IsaAxisPage { axis: String },
        #[route("/assem/isas/:axis/diffs")]
        IsaDiffsPage { axis: String },
        #[route("/assem/isas/:axis/:sub")]
        IsaSubPage { axis: String, sub: String },
        #[route("/assem/assemblers")]
        AssemblersPage {},
        #[route("/assem/assemblers/:name")]
        AssemblerPage { name: String },
        #[route("/assem/assemblers/:name/statements")]
        AssemblerStatementsPage { name: String },
        #[route("/assem/simulators")]
        SimulatorsPage {},
        #[route("/assem/simulators/:name")]
        SimulatorPage { name: String },
        #[route("/assem/simulators/cpulator/registers")]
        CpulatorRegistersPage {},
        #[route("/assem/simulators/cpulator/systems")]
        CpulatorSystemsPage {},
        #[route("/assem/platforms")]
        PlatformsPage {},
        #[route("/assem/platforms/:topic")]
        PlatformTopicPage { topic: String },
        #[route("/assem/statements")]
        StatementsPage {},
        #[route("/assem/statements/diffs")]
        StatementDiffsPage {},
        #[route("/assem/statements/:category")]
        StatementPage { category: String },
        #[route("/assem/statements/:category/:sub")]
        StatementSubPage { category: String, sub: String },
        #[route("/assem/:course")]
        CoursePage { course: String },
        #[route("/assem/:course/:lesson")]
        LessonPage { course: String, lesson: String },
    #[end_layout]
    // The Hierarchy and Three levels pages moved up from under "More
    // registers than names" (2026-12-30); the old addresses still arrive.
    #[redirect("/registers/about/renaming/hierarchy", || Route::RegisterHierarchyPage {})]
    #[redirect("/registers/about/renaming/levels", || Route::RegisterLevelsPage {})]
    // After the layout's end so an unknown path gets a 404, not a blank page.
    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    // The stored theme choice, or dark, applied once before the first paint.
    use_hook(crate::theme::restore);

    rsx! {
        document::Stylesheet { href: asset!("/assets/styling/output.css") }
        Router::<Route> {}
    }
}

#[component]
fn Layout() -> Element {
    rsx! {
        div { class: "flex min-h-screen flex-col bg-base-200 text-base-content",
            Header {}
            main { class: "min-w-0 flex-1 px-4 py-4", Outlet::<Route> {} }
        }
    }
}
