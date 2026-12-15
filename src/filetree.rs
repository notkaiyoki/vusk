//! File explorer: a lazily-expanded directory tree.

use std::path::{Path, PathBuf};

/// A node in the file tree.
pub struct TreeNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub children: Vec<TreeNode>,
    pub expanded: bool,
}

impl TreeNode {
    fn new(path: PathBuf, name: String, is_dir: bool) -> Self {
        Self {
            path,
            name,
            is_dir,
            children: Vec::new(),
            expanded: false,
        }
    }
}

/// Build a directory tree rooted at `root`, expanding only the top level.
pub fn build_tree(root: &Path) -> TreeNode {
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("root")
        .to_owned();
    let mut node = TreeNode::new(root.to_path_buf(), name, true);
    node.expanded = true;
    populate_children(&mut node);
    node
}

fn populate_children(node: &mut TreeNode) {
    if !node.is_dir {
        return;
    }
    let mut entries: Vec<_> = match std::fs::read_dir(&node.path) {
        Ok(rd) => rd.flatten().collect(),
        Err(_) => return,
    };
    // Directories first, then files, both sorted by name.
    entries.sort_by(|a, b| {
        let a_dir = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let b_dir = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
        b_dir
            .cmp(&a_dir)
            .then_with(|| a.file_name().cmp(&b.file_name()))
    });

    for entry in entries {
        let path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let name = entry.file_name().to_string_lossy().to_string();
        // Skip hidden files and common noise.
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let mut child = TreeNode::new(path, name, is_dir);
        if is_dir {
            populate_children(&mut child);
        }
        node.children.push(child);
    }
}

/// Recursively collect all file paths under a node (for "open folder").
pub fn collect_files(node: &TreeNode, out: &mut Vec<PathBuf>) {
    if node.is_dir {
        for child in &node.children {
            collect_files(child, out);
        }
    } else {
        out.push(node.path.clone());
    }
}
