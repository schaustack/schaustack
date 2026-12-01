use std::path::{Component, Path, PathBuf};

/// Tests whether a link target should resolve as a relative file path.
///
/// Anchors, absolute paths, and URL schemes already work from any location,
/// so they keep their form.
pub fn is_relative_target(target: &str) -> bool {
    if target.is_empty() || target.starts_with('#') || target.starts_with('/') {
        return false;
    }
    if target.as_bytes()[0].is_ascii_alphabetic() {
        for byte in target.bytes().skip(1) {
            if byte == b':' {
                return false;
            }
            if !(byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')) {
                break;
            }
        }
    }
    true
}

fn split_suffix(target: &str) -> (&str, &str) {
    match target.find(['#', '?']) {
        Some(index) => (&target[..index], &target[index..]),
        None => (target, ""),
    }
}

/// Resolves `.` and `..` segments lexically without touching the filesystem.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => result.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if !result.pop() && !result.has_root() {
                    result.push("..");
                }
            }
            Component::Normal(part) => result.push(part),
        }
    }
    result
}

/// Resolves `path` from `base` and normalizes the result.
pub(crate) fn resolve(base: &Path, path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    normalize(&joined)
}

/// Tests whether one normalized path stays inside another.
pub(crate) fn is_inside(parent: &Path, child: &Path) -> bool {
    child.strip_prefix(parent).is_ok()
}

/// Rewrites links that leave the guide set so they point at the same target.
///
/// A guide may link to a file outside the copied set, such as a repository
/// root document. Such a link resolves from the source guide directory, so
/// the rewritten target resolves from the output file instead. Links that
/// stay inside the set keep their relative form because the writer mirrors
/// the guide names in the output.
pub fn rewrite_links(content: &str, out_path: &Path, root: &Path, source_root: &Path) -> String {
    let source_dir = resolve(root, source_root);
    let out_dir = out_path.parent().unwrap_or_else(|| Path::new(""));
    rewrite(content, &source_dir, out_dir)
}

fn rewrite(content: &str, source_dir: &Path, out_dir: &Path) -> String {
    let mut result = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(position) = rest.find("](") {
        let after = &rest[position + 2..];
        let Some(end) = link_end(after) else {
            result.push_str(&rest[..position + 2]);
            rest = after;
            continue;
        };
        if end == 0 {
            result.push_str(&rest[..position + 2]);
            rest = after;
            continue;
        }
        let target = &after[..end];
        result.push_str(&rest[..position + 2]);
        result.push_str(&rewrite_target(target, source_dir, out_dir));
        result.push(')');
        rest = &after[end + 1..];
    }
    result.push_str(rest);
    result
}

fn link_end(after: &str) -> Option<usize> {
    for (index, character) in after.char_indices() {
        match character {
            ')' => return Some(index),
            character if character.is_whitespace() => return None,
            _ => {}
        }
    }
    None
}

fn rewrite_target(target: &str, source_dir: &Path, out_dir: &Path) -> String {
    if !is_relative_target(target) {
        return target.to_string();
    }
    let (path, suffix) = split_suffix(target);
    if path.is_empty() {
        return target.to_string();
    }
    let source_target = resolve(source_dir, Path::new(path));
    if is_inside(source_dir, &source_target) {
        return target.to_string();
    }
    let next = relative(out_dir, &source_target);
    format!("{}{}", slash_path(&next), suffix)
}

fn relative(from: &Path, to: &Path) -> PathBuf {
    let from = normalize(from);
    let to = normalize(to);
    let from_components = from.components().collect::<Vec<_>>();
    let to_components = to.components().collect::<Vec<_>>();
    let mut common = 0;
    while common < from_components.len()
        && common < to_components.len()
        && from_components[common].as_os_str() == to_components[common].as_os_str()
    {
        common += 1;
    }
    let mut result = PathBuf::new();
    for _ in common..from_components.len() {
        result.push("..");
    }
    for component in &to_components[common..] {
        result.push(component.as_os_str());
    }
    result
}

fn slash_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
