use crate::ui::{format_usd, trigger_download, ActiveDrawer};
use crate::vcs::{DesignVcs, REPO_BRANCH, REPO_GIT_LOG};
use dioxus::prelude::*;

#[component]
pub fn GitPanel(
    mut vcs: Signal<DesignVcs>,
    mut drawer: Signal<ActiveDrawer>,
) -> Element {
    let mut new_branch_name = use_signal(|| String::from("fork/my-idea"));
    let mut commit_msg = use_signal(|| String::new());
    let mut compare_branch = use_signal(|| String::from("fork/max-regreen-solar"));
    let mut prefer_theirs = use_signal(|| false);
    let mut status_msg = use_signal(|| String::new());
    let mut show_toml = use_signal(|| false);

    let vcs_snap = vcs.read().clone();
    let branch_list: Vec<String> = vcs_snap.branches.keys().cloned().collect();
    let other_branches: Vec<String> = branch_list
        .iter()
        .filter(|b| **b != vcs_snap.active_branch)
        .cloned()
        .collect();

    let selected_compare = {
        let cur = compare_branch.read().clone();
        if other_branches.contains(&cur) {
            cur
        } else {
            other_branches.first().cloned().unwrap_or_default()
        }
    };

    let merge_preview = if !selected_compare.is_empty() {
        vcs_snap.preview_merge(&selected_compare, *prefer_theirs.read()).ok()
    } else {
        None
    };

    let diff_result = if !selected_compare.is_empty() {
        vcs_snap
            .branches
            .get(&selected_compare)
            .and_then(|cid| vcs_snap.commits.get(cid))
            .map(|c| DesignVcs::diff_designs(&vcs_snap.working_design, &c.snapshot))
    } else {
        None
    };

    let toml_export = vcs_snap.working_design.export_toml_bundle();

    rsx! {
        section { class: "drawer",
            div { class: "drawer-header",
                div {
                    div { class: "drawer-title", "Git Design History · Fork & Merge" }
                    div { class: "brand-sub", "Active branch: {vcs_snap.active_branch} (repo build: {REPO_BRANCH})" }
                }
                div { class: "topbar-group",
                    button {
                        class: "btn small green",
                        onclick: move |_| {
                            let content = vcs.read().working_design.export_toml_bundle();
                            trigger_download("goose-creek-design.toml", &content, "text/plain");
                        },
                        "Download TOML"
                    }
                    button { class: "btn small", onclick: move |_| drawer.set(ActiveDrawer::None), "✕" }
                }
            }

            div { class: "drawer-body",
                if !status_msg.read().is_empty() {
                    div { class: "section-card", style: "border-color: var(--accent-green); color: #bbf7d0;",
                        "{status_msg.read()}"
                    }
                }

                // 1. Commit Working Modifications
                div { class: "section-card",
                    div { class: "section-title",
                        span { "Commit Modifications to '{vcs_snap.active_branch}'" }
                        if vcs_snap.is_dirty() {
                            span { style: "color: var(--accent-warm);", "modified" }
                        } else {
                            span { style: "color: var(--accent-green);", "clean" }
                        }
                    }
                    div { style: "display: flex; gap: 6px;",
                        input {
                            class: "text-input",
                            placeholder: "e.g. feat(solarium): widen deck to 14ft & add 2 vents",
                            value: "{commit_msg.read()}",
                            oninput: move |e| commit_msg.set(e.value()),
                        }
                        button {
                            class: "btn green",
                            onclick: move |_| {
                                let msg = commit_msg.read().clone();
                                let res = vcs.write().commit(&msg, "cadillion");
                                match res {
                                    Ok(id) => {
                                        let branch = vcs.read().active_branch.clone();
                                        commit_msg.set(String::new());
                                        status_msg.set(format!("Committed {} on '{}'", id, branch));
                                    }
                                    Err(err) => status_msg.set(err),
                                }
                            },
                            "Commit"
                        }
                    }
                }

                // 2. Fork a New Design Branch
                div { class: "section-card",
                    div { class: "section-title", span { "Fork New Branch" } }
                    div { style: "display: flex; gap: 6px;",
                        input {
                            class: "text-input",
                            placeholder: "fork/new-layout",
                            value: "{new_branch_name.read()}",
                            oninput: move |e| new_branch_name.set(e.value()),
                        }
                        button {
                            class: "btn active",
                            onclick: move |_| {
                                let name = new_branch_name.read().clone();
                                match vcs.write().fork_branch(&name) {
                                    Ok(()) => status_msg.set(format!("Forked and switched to branch '{}'", name)),
                                    Err(err) => status_msg.set(err),
                                }
                            },
                            "Fork Branch"
                        }
                    }
                }

                // 3. 3-Way Diff & Merge Between Branches (with BOM Delta!)
                if !other_branches.is_empty() {
                    div { class: "section-card",
                        div { class: "section-title",
                            span { "Diff & 3-Way Merge into '{vcs_snap.active_branch}'" }
                        }
                        div { style: "display: flex; gap: 6px; align-items: center; margin-bottom: 8px;",
                            span { class: "brand-sub", "Source branch:" }
                            select {
                                class: "select-input",
                                value: "{selected_compare}",
                                onchange: move |e| compare_branch.set(e.value()),
                                for b in other_branches.iter() {
                                    option { value: "{b}", selected: *b == selected_compare, "{b}" }
                                }
                            }
                            button {
                                class: "btn green",
                                onclick: move |_| {
                                    let src = selected_compare.clone();
                                    let pref = *prefer_theirs.read();
                                    let res = vcs.write().execute_merge(&src, pref);
                                    match res {
                                        Ok(id) => {
                                            let branch = vcs.read().active_branch.clone();
                                            status_msg.set(format!("Merged '{}' -> '{}' ({})", src, branch, id));
                                        }
                                        Err(err) => status_msg.set(err),
                                    }
                                },
                                "Merge Branch"
                            }
                        }

                        if let Some((field_diffs, bom_diffs, total_delta)) = diff_result {
                            div { style: "margin-bottom: 6px;",
                                span { class: "brand-sub", "Estimated BOM Delta: " }
                                span {
                                    class: if total_delta >= 0.0 { "diff-plus" } else { "diff-minus" },
                                    if total_delta >= 0.0 { "+{format_usd(total_delta)}" } else { "{format_usd(total_delta)}" }
                                }
                            }
                            if field_diffs.is_empty() {
                                div { class: "brand-sub", "No design differences between these branches." }
                            } else {
                                for fd in field_diffs {
                                    div { style: "font-size: 11.5px; margin-bottom: 3px;",
                                        strong { "{fd.section}: " }
                                        span { class: "mono", "{fd.summary}" }
                                    }
                                }
                            }
                            if !bom_diffs.is_empty() {
                                div { style: "margin-top: 6px;",
                                    div { class: "brand-sub", "BOM Material Deltas ({bom_diffs.len()} items):" }
                                    for bd in bom_diffs.iter().take(6) {
                                        div { style: "font-size: 11px; display: flex; justify-content: space-between;",
                                            span { "{bd.item} ({bd.qty_before:.0} → {bd.qty_after:.0} {bd.unit})" }
                                            span {
                                                class: if bd.cost_delta_usd >= 0.0 { "diff-plus" } else { "diff-minus" },
                                                if bd.cost_delta_usd >= 0.0 { "+{format_usd(bd.cost_delta_usd)}" } else { "{format_usd(bd.cost_delta_usd)}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if let Some(mp) = merge_preview {
                            if !mp.conflicts.is_empty() {
                                div { style: "margin-top: 8px; padding: 6px; border-radius: 6px; background: rgba(239, 68, 68, 0.16); border: 1px solid rgba(239, 68, 68, 0.4);",
                                    div { style: "font-weight: 600; color: #fecaca;", "{mp.conflicts.len()} Merge Conflict(s) Detected:" }
                                    for c in mp.conflicts {
                                        div { style: "font-size: 11px;", "• {c.section}: {c.ours_summary} vs {c.theirs_summary}" }
                                    }
                                    label { class: "check-label", style: "margin-top: 4px;",
                                        input {
                                            r#type: "checkbox",
                                            checked: *prefer_theirs.read(),
                                            onchange: move |e| prefer_theirs.set(e.checked()),
                                        }
                                        "Resolve conflicts using incoming branch ('theirs')"
                                    }
                                }
                            } else if !mp.auto_merged_sections.is_empty() {
                                div { style: "margin-top: 6px; font-size: 11px; color: #86efac;",
                                    "Clean 3-way auto-merge ready for: {mp.auto_merged_sections.join(\", \")}"
                                }
                            }
                        }
                    }
                }

                // 4. Design Commit History Graph
                div { class: "section-card",
                    div { class: "section-title",
                        span { "Design Commit DAG ({vcs_snap.commit_order.len()} commits)" }
                    }
                    for cid in vcs_snap.commit_order.iter().rev() {
                        if let Some(c) = vcs_snap.commits.get(cid) {
                            div { class: "commit-card",
                                div { class: "commit-meta",
                                    span {
                                        "{c.id}"
                                        for (bname, bhead) in vcs_snap.branches.iter() {
                                            if bhead == cid {
                                                span { class: "branch-badge", "{bname}" }
                                            }
                                        }
                                    }
                                    span { "{c.author} · {c.timestamp}" }
                                }
                                div { class: "commit-msg", "{c.message}" }
                            }
                        }
                    }
                }

                // 5. Real Embedded Repo Git Log (from build.rs)
                if !REPO_GIT_LOG.is_empty() {
                    div { class: "section-card",
                        div { class: "section-title",
                            span { "Repository Git Log (.git)" }
                        }
                        for entry in REPO_GIT_LOG.iter().take(6) {
                            div { class: "commit-card",
                                div { class: "commit-meta",
                                    span { "{entry.short_hash}" }
                                    span { "{entry.author} · {entry.date}" }
                                }
                                div { class: "commit-msg", "{entry.message}" }
                            }
                        }
                    }
                }

                // 6. Declarative TOML Export Preview
                div { class: "section-card",
                    div { class: "section-title",
                        span { "Declarative design/*.toml Bundle" }
                        button {
                            class: "btn small",
                            onclick: move |_| {
                                let cur = *show_toml.read();
                                show_toml.set(!cur);
                            },
                            if *show_toml.read() { "Hide" } else { "Preview TOML" }
                        }
                    }
                    if *show_toml.read() {
                        textarea { class: "code-export", readonly: true, value: "{toml_export}" }
                    }
                }
            }
        }
    }
}
