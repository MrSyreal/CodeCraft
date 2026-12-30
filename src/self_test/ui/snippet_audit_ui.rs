use crate::model::CodeCraftModel;
use eframe::egui;

#[cfg(feature = "maintainer-qa")]
pub(super) fn render_snippet_audit_section(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let snip_id = egui::Id::new("cc_qa_diff_snippets");
    let findings_id = egui::Id::new("cc_qa_diff_findings");
    let status_id = egui::Id::new("cc_qa_diff_status");
    let raw_id = egui::Id::new("cc_qa_diff_raw_response");

    let mut snippets: Vec<crate::self_test::snippet_audit::CodeSnippet> =
        ui.ctx().data(|d| d.get_temp(snip_id).unwrap_or_default());
    let mut findings: Vec<crate::self_test::snippet_audit::SnippetFinding> = ui
        .ctx()
        .data(|d| d.get_temp(findings_id).unwrap_or_default());
    let mut status: String = ui.ctx().data(|d| d.get_temp(status_id).unwrap_or_default());
    let mut raw_response: String = ui.ctx().data(|d| d.get_temp(raw_id).unwrap_or_default());

    ui.separator();
    ui.horizontal(|ui| {
        ui.strong(m.strings.tr(
            "Diff Snippet Audit (Local & Online AI)",
            "Diff-Snippet-Audit (Lokale & Online-KI)",
        ));
        if ui
            .button(m.strings.tr("Load Diff", "Diff laden"))
            .clicked()
        {
            let output = std::process::Command::new("git")
                .args(["diff", "HEAD"])
                .output();
            match output {
                Ok(out) if out.status.success() => {
                    let diff_text = String::from_utf8_lossy(&out.stdout);
                    snippets =
                        crate::self_test::snippet_audit::extract_diff_snippets(&diff_text, 12);
                    findings.clear();
                    status = format!("{} snippet(s) ready (redacted)", snippets.len());
                }
                Ok(out) => {
                    status = format!(
                        "git diff failed: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Err(e) => {
                    status = format!("git diff error: {e}");
                }
            }
            ui.ctx().data_mut(|d| {
                d.insert_temp(snip_id, snippets.clone());
                d.insert_temp(findings_id, findings.clone());
                d.insert_temp(status_id, status.clone());
            });
        }
        if !snippets.is_empty()
            && ui
                .button(m.strings.tr("Audit via Active AI", "Per aktiver KI prüfen"))
                .clicked()
        {
            let mut batch_prompt = String::from(
                "Audit these redacted git diff snippets and return ONLY a JSON array of {\"file\":\"...\",\"severity\":\"info|warn|block\",\"summary\":\"...\"}.\n\n",
            );
            for s in snippets.iter().take(6) {
                batch_prompt.push_str(&crate::self_test::snippet_audit::build_audit_prompt(s));
                batch_prompt.push_str("\n\n");
            }
            crate::controller::send_agent_message(m, Some(batch_prompt));
            findings.clear();
            status = format!(
                "pending: {} snippet(s) sent to active AI (paste response below to parse)",
                snippets.len().min(6)
            );
            ui.ctx().data_mut(|d| {
                d.insert_temp(findings_id, findings.clone());
                d.insert_temp(status_id, status.clone());
            });
        }
    });

    let response_edit = egui::TextEdit::multiline(&mut raw_response)
        .desired_rows(2)
        .hint_text(m.strings.tr(
            "Paste AI JSON or text response here…",
            "KI-JSON- oder Textantwort hier einfügen…",
        ));
    if ui.add(response_edit).changed() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(raw_id, raw_response.clone()));
    }

    if ui
        .button(m.strings.tr("Apply Response", "Antwort übernehmen"))
        .clicked()
    {
        let fallback_file = snippets.first().map(|s| s.file.as_str()).unwrap_or("diff");
        findings = crate::self_test::snippet_audit::parse_agent_audit_response(
            fallback_file,
            &raw_response,
        );
        status = format!("{} finding(s) parsed", findings.len());
        ui.ctx().data_mut(|d| {
            d.insert_temp(findings_id, findings.clone());
            d.insert_temp(status_id, status.clone());
        });
    }

    if !status.is_empty() {
        ui.small(&status);
    }
    for f in findings.iter().take(8) {
        ui.small(format!("[{}] {}: {}", f.severity, f.file, f.summary));
    }
}
