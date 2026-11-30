//! Nerd-Modus: Jede Stelle des Quelltexts ist bearbeitbar.

use formavium_core::sample::anleitung;
use formavium_core::source_edit::{plan_free_change, plan_source_change, SourceChange, SourcePlan};
use formavium_core::*;

/// Ersetzt `old` (erstes Vorkommen ab `after`) durch `new` und wendet den
/// Plan an. Liefert den neu erzeugten Text.
fn edit(ws: &mut Workspace, after: &str, old: &str, new: &str) -> Result<String, String> {
    let g = generate(ws.project());
    let base = g.text.find(after).expect("Anker fehlt");
    let from = base + g.text[base..].find(old).expect("Text fehlt");
    let change = SourceChange {
        from,
        to: from + old.len(),
        insert: new.into(),
    };
    match plan_free_change(ws.project(), &g, &change) {
        SourcePlan::Apply(cmd) => {
            let r = ws.revision();
            ws.apply(r, cmd).map_err(|e| e.to_string())?;
            Ok(generate(ws.project()).text)
        }
        SourcePlan::Reject(m) => Err(m),
        SourcePlan::Convert { .. } => Err("Rückfrage im Nerd-Modus".into()),
    }
}

#[test]
fn module_structure_becomes_free_latex_without_asking() {
    let mut ws = Workspace::new(anleitung());
    let g = generate(ws.project());
    // Im geführten Modus braucht dieselbe Änderung eine Bestätigung.
    let at = g.text.find("\\begin{tabular}").unwrap();
    let change = SourceChange {
        from: at,
        to: at + "\\begin{tabular}".len(),
        insert: "\\begin{tabular*}".into(),
    };
    assert!(matches!(
        plan_source_change(ws.project(), &g, &change),
        SourcePlan::Convert { .. }
    ));
    let text = edit(&mut ws, "", "\\begin{center}", "\\begin{flushleft}").unwrap();
    assert!(text.contains("\\begin{flushleft}"));
    // Der Abschnitt ist jetzt freies LaTeX, die übrigen Teile bleiben.
    assert!(matches!(
        ws.project().parts[1].content,
        PartContent::Latex { .. }
    ));
    assert!(matches!(
        ws.project().parts[3].content,
        PartContent::Module(_)
    ));
}

#[test]
fn module_preamble_is_edited_for_all_modules_sharing_it() {
    let mut p = anleitung();
    p.modules[0].preamble = "\\providecommand{\\menge}{Stück}".into();
    let mut ws = Workspace::new(p);
    let text = edit(&mut ws, "\\providecommand{\\menge}", "Stück", "Stk.").unwrap();
    assert!(text.contains("\\providecommand{\\menge}{Stk.}"));
    assert_eq!(
        ws.project().modules[0].preamble,
        "\\providecommand{\\menge}{Stk.}"
    );
    // Die Teile bleiben Module.
    assert!(matches!(
        ws.project().parts[1].content,
        PartContent::Module(_)
    ));
}

#[test]
fn added_packages_move_into_the_preamble() {
    let mut ws = Workspace::new(anleitung());
    let before = generate(ws.project()).text;
    assert!(before.contains("\\usepackage{graphicx}"));
    assert!(!ws.project().preamble.contains("graphicx"));
    let text = edit(
        &mut ws,
        "",
        "\\usepackage{graphicx}",
        "\\usepackage[draft]{graphicx}",
    )
    .unwrap();
    assert!(ws
        .project()
        .preamble
        .contains("\\usepackage[draft]{graphicx}"));
    assert_eq!(text.matches("graphicx}").count(), 1, "kein doppeltes Paket");
}

#[test]
fn document_frame_stays_fixed() {
    let mut ws = Workspace::new(anleitung());
    assert!(edit(&mut ws, "", "\\begin{document}", "\\begin{dokument}").is_err());
}
