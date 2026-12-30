use crate::components::InfoButton;
use crate::course::terms::{self, Term};
use dioxus::prelude::*;

/// Prose with `backticks` around code: paragraphs split on a blank line,
/// each kept whole in newspaper columns (break-inside-avoid), with a gap
/// (`mt-3`) before every paragraph but the first, whatever the caller's
/// class (CLAUDE.md: paragraphs are always visibly apart),
/// each backticked run set in monospace. `[[key]]` outside backticks is a
/// term from course/terms.rs: its key (monospace when `mono`), as a link to its modal;
/// `[[key|text]]` shows `text` as the link instead. `{{text}}` outside
/// backticks sets plain text in orange, to make a line stand out.
#[component]
pub fn RichText(text: String, #[props(default)] class: String) -> Element {
    rsx! {
        for (i , para) in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).enumerate() {
            p { key: "{i}", class: if i > 0 { "{class} mt-3 break-inside-avoid text-sm leading-relaxed" } else { "{class} break-inside-avoid text-sm leading-relaxed" },
                for (j , piece) in pieces(para).into_iter().enumerate() {
                    match piece {
                        Piece::Text(t) => rsx! { span { key: "{j}", "{t}" } },
                        Piece::Orange(t) => rsx! { span { key: "{j}", class: "text-orange-500", "{t}" } },
                        Piece::Code(c) => rsx! { code { key: "{j}", class: "rounded bg-base-200 px-1 font-mono", "{c}" } },
                        Piece::Term(t, text) => rsx! {
                            InfoButton {
                                key: "{j}",
                                title: t.title,
                                label: text.unwrap_or(t.key),
                                label_class: if t.mono { "font-mono" } else { "" },
                                wide: terms::shows_binutils(t.key) || terms::WIDE.contains(&t.key),
                                RichText { text: t.body, class: "mb-3 text-base-content/80" }
                                if terms::shows_binutils(t.key) {
                                    BinutilsTable { tool: terms::binutils_tool(t.key) }
                                    RichText { text: terms::BINUTILS_WINDOWS, class: "mt-3 text-base-content/80" }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}

/// Per system: the package with `as` and `ld` for each course, and the Arm
/// program's name - for `tool`, or both when it is None. Windows has no row:
/// callers say in a sentence that it runs these programs in WSL.
#[component]
pub fn BinutilsTable(#[props(default)] tool: Option<&'static str>) -> Element {
    let tools: Vec<&str> = tool.map_or(vec!["as", "ld"], |t| vec![t]);
    let intel = tools.join(", ");
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        th { "System" }
                        th { "x86-64: package, programs" }
                        th { "AArch64: package" }
                        th { "AArch64 programs" }
                    }
                }
                tbody {
                    for b in terms::BINUTILS.iter() {
                        tr { key: "{b.system}",
                            td { class: "text-sm", "{b.system}" }
                            td { class: "font-mono text-xs", "{b.intel}: {intel}" }
                            td { class: "font-mono text-xs", "{b.arm}" }
                            td { class: "font-mono text-xs",
                                {tools.iter().map(|t| format!("{}{t}", b.arm_prefix)).collect::<Vec<_>>().join(", ")}
                            }
                        }
                    }
                }
            }
        }
    }
}

enum Piece<'a> {
    Text(&'a str),
    /// `{{text}}`: plain text set in orange.
    Orange(&'a str),
    Code(&'a str),
    /// The term, and the link text when it is not the key (`[[key|text]]`).
    Term(&'static Term, Option<&'a str>),
}

fn pieces(para: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    for (j, part) in para.split('`').enumerate() {
        if j % 2 == 1 {
            out.push(Piece::Code(part));
            continue;
        }
        let mut rest = part;
        while let Some(open) = rest.find("[[") {
            let Some(len) = rest[open + 2..].find("]]") else {
                break;
            };
            let inner = &rest[open + 2..open + 2 + len];
            let (key, text) = match inner.split_once('|') {
                Some((k, t)) => (k, Some(t)),
                None => (inner, None),
            };
            push_text(&mut out, &rest[..open]);
            // An unknown key stays visible as text, so a typo shows on the page.
            out.push(match terms::term(key) {
                Some(t) => Piece::Term(t, text),
                None => Piece::Text(&rest[open..open + 4 + len]),
            });
            rest = &rest[open + 4 + len..];
        }
        push_text(&mut out, rest);
    }
    out
}

/// Text between links: `{{…}}` runs become Orange pieces.
fn push_text<'a>(out: &mut Vec<Piece<'a>>, mut rest: &'a str) {
    while let Some(open) = rest.find("{{") {
        let Some(len) = rest[open + 2..].find("}}") else {
            break;
        };
        out.push(Piece::Text(&rest[..open]));
        out.push(Piece::Orange(&rest[open + 2..open + 2 + len]));
        rest = &rest[open + 4 + len..];
    }
    out.push(Piece::Text(rest));
}

/// RichText source as plain text, for a tile's info button: backticks
/// dropped, `[[key|text]]` as `text` and `[[key]]` as `key`.
pub fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("[[") {
        let Some(len) = rest[open + 2..].find("]]") else {
            break;
        };
        let inner = &rest[open + 2..open + 2 + len];
        out.push_str(&rest[..open]);
        out.push_str(inner.split_once('|').map_or(inner, |(_, t)| t));
        rest = &rest[open + 4 + len..];
    }
    out.push_str(rest);
    out.replace('`', "").replace("{{", "").replace("}}", "")
}
