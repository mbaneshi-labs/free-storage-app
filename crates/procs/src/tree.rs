//! Process tree hierarchy construction.

use crate::process::ProcessInfo;
use std::collections::HashMap;

/// A node in the process tree.
#[derive(Debug, Clone)]
pub struct TreeNode {
    /// The process at this node.
    pub process: ProcessInfo,
    /// Child processes.
    pub children: Vec<TreeNode>,
}

/// Build a process tree from a flat list of processes.
///
/// Returns a list of root nodes (processes whose parent is not in the list).
pub fn build(procs: &[ProcessInfo]) -> Vec<TreeNode> {
    let pid_set: std::collections::HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    let mut children_map: HashMap<u32, Vec<&ProcessInfo>> = HashMap::new();

    for p in procs {
        children_map.entry(p.ppid).or_default().push(p);
    }

    // Root processes: ppid is 0 or ppid is not in our process set
    let roots: Vec<&ProcessInfo> = procs
        .iter()
        .filter(|p| p.ppid == 0 || !pid_set.contains(&p.ppid))
        .collect();

    roots
        .into_iter()
        .map(|r| build_subtree(r, &children_map))
        .collect()
}

fn build_subtree(proc: &ProcessInfo, children_map: &HashMap<u32, Vec<&ProcessInfo>>) -> TreeNode {
    let children = children_map
        .get(&proc.pid)
        .map(|kids| {
            kids.iter()
                .map(|k| build_subtree(k, children_map))
                .collect()
        })
        .unwrap_or_default();

    TreeNode {
        process: proc.clone(),
        children,
    }
}

/// Format a process tree as indented text lines.
///
/// Each line is a tuple of (indent_prefix, process_info).
pub fn format_tree(roots: &[TreeNode]) -> Vec<(String, &ProcessInfo)> {
    let mut result = Vec::new();
    for (i, root) in roots.iter().enumerate() {
        let is_last = i == roots.len() - 1;
        format_node(root, "", is_last, &mut result);
    }
    result
}

fn format_node<'a>(
    node: &'a TreeNode,
    prefix: &str,
    is_last: bool,
    result: &mut Vec<(String, &'a ProcessInfo)>,
) {
    let connector = if prefix.is_empty() {
        String::new()
    } else if is_last {
        format!("{prefix}\u{2514}\u{2500}\u{2500} ")
    } else {
        format!("{prefix}\u{251c}\u{2500}\u{2500} ")
    };

    result.push((connector, &node.process));

    let child_prefix = if prefix.is_empty() {
        String::new()
    } else if is_last {
        format!("{prefix}    ")
    } else {
        format!("{prefix}\u{2502}   ")
    };

    for (j, child) in node.children.iter().enumerate() {
        let child_is_last = j == node.children.len() - 1;
        let next_prefix = if prefix.is_empty() { "" } else { &child_prefix };
        format_node(child, next_prefix, child_is_last, result);
    }
}
