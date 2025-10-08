use std::collections::BTreeMap;

use colored::*;
use utoipa::openapi::{OpenApi, path::PathItem};

#[derive(Clone)]
struct Route {
    method: &'static str,
    path: String,
    summary: String,
}

pub trait PrintRouter {
    fn print(&self);
}

impl PrintRouter for OpenApi {
    fn print(&self) {
        // Build a group -> routes map. Grouping is by operation tags (Swagger style).
        // If no tags present, use the first path segment; if empty, use "untagged".
        let mut groups: BTreeMap<String, Vec<Route>> = BTreeMap::new();

        for (path, item) in self.paths.paths.iter() {
            push_op(&mut groups, path, item, "GET", item.get.as_ref());
            push_op(&mut groups, path, item, "POST", item.post.as_ref());
            push_op(&mut groups, path, item, "PUT", item.put.as_ref());
            push_op(&mut groups, path, item, "DELETE", item.delete.as_ref());
            push_op(&mut groups, path, item, "PATCH", item.patch.as_ref());
            push_op(&mut groups, path, item, "HEAD", item.head.as_ref());
            push_op(&mut groups, path, item, "OPTIONS", item.options.as_ref());
            push_op(&mut groups, path, item, "TRACE", item.trace.as_ref());
        }

        // Optional: respect top-level OpenAPI tag ordering if present, otherwise groups (BTreeMap) are alphabetical.
        // Build an ordered list of group names.
        let mut ordered_groups: Vec<String> =
            if let Some(spec_tags) = self.tags.as_ref() {
                let mut names: Vec<String> =
                    spec_tags.iter().map(|t| t.name.clone()).collect();
                // Append any groups not in spec tags:
                for g in groups.keys() {
                    if !names.iter().any(|n| n == g) {
                        names.push(g.clone());
                    }
                }
                names
            } else {
                groups.keys().cloned().collect()
            };

        // Print groups
        let mut total = 0usize;
        for gname in ordered_groups.drain(..) {
            if let Some(mut routes) = groups.remove(&gname) {
                // Sort by path then method
                routes.sort_by(|a, b| {
                    a.path.cmp(&b.path).then(a.method.cmp(b.method))
                });

                // Compute path column width within the group
                let path_col_width =
                    routes.iter().map(|r| r.path.len()).max().unwrap_or(0);

                // Header
                println!(
                    "\n{} {}",
                    "▸".bright_black(),
                    gname.bright_white().bold()
                );

                // Body
                for r in &routes {
                    let method_cell = color_method_cell(r.method);
                    let path_cell =
                        format!("{:<width$}", r.path, width = path_col_width)
                            .bright_white(); // or .bright_black() for grey
                    let summary_cell = if r.summary.is_empty() {
                        String::new()
                    } else {
                        format!("  {}", r.summary.bright_black())
                    };
                    println!("{}  {}{}", method_cell, path_cell, summary_cell);
                }

                total += routes.len();
            }
        }

        println!(
            "\n{} {}\n",
            "Total routes:".bright_white().bold(),
            total.to_string().bright_green().bold()
        );
    }
}

fn push_op(
    groups: &mut BTreeMap<String, Vec<Route>>,
    path: &str,
    _item: &PathItem,
    method: &'static str,
    op: Option<&utoipa::openapi::path::Operation>,
) {
    let Some(op) = op else { return };

    // Determine groups (tags or fallbacks)
    let mut op_tags: Vec<String> = op.tags.clone().unwrap_or_default();
    if op_tags.is_empty() {
        let seg = path.trim_start_matches('/').split('/').next().unwrap_or("");
        if seg.is_empty() {
            op_tags.push("untagged".to_string());
        } else {
            op_tags.push(seg.to_string());
        }
    }

    // Clean path for display: replace {...} -> :...
    let display_path = path.replace('{', ":").replace('}', "");
    let summary = op.summary.clone().unwrap_or_default();

    for tag in op_tags {
        groups.entry(tag).or_default().push(Route {
            method,
            path: display_path.clone(),
            summary: summary.clone(),
        });
    }
}

// Fixed-width, colored method cell. Pad BEFORE coloring to keep ANSI-safe alignment.
fn color_method_cell(method: &str) -> ColoredString {
    let cell = format!("{:>7}", method); // fits "OPTIONS"/"DELETE"
    match method {
        "GET" => cell.green().bold(),
        "POST" => cell.blue().bold(),
        "PUT" => cell.yellow().bold(),
        "DELETE" => cell.red().bold(),
        "PATCH" => cell.cyan().bold(),
        "HEAD" => cell.magenta().bold(),
        "OPTIONS" => cell.bright_blue().bold(),
        "TRACE" => cell.bright_magenta().bold(),
        _ => cell.white().bold(),
    }
}
