use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::WrittenGuide;
use crate::links::{is_inside, normalize, resolve, rewrite_links};

const MANIFEST: &str = ".contrib.json";

/// Errors raised while resolving the root, writing guides, or encoding the
/// manifest. A failure to remove a stale file is ignored, matching the
/// best-effort cleanup of the previous implementation.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("cannot resolve the workspace root: {0}")]
    Root(#[source] io::Error),
    #[error("cannot create {path}: {source}")]
    Create {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot encode the guide manifest: {0}")]
    Manifest(#[source] serde_json::Error),
}

/// Writes every guide into the target directory.
///
/// Names come from the guide list, and a name with a path separator keeps its
/// nested directories, so the output mirrors the guide set. A manifest records
/// the written names so a later run removes guides that the current list no
/// longer contains. When a source root is given, outward links are rewritten to
/// resolve from the new location. A first run that replaces a flat `.contrib`
/// set also retires the files the old manifest listed.
pub fn write_guides(
    guides: &[(&str, &str)],
    options: &crate::WriteOptions,
) -> Result<Vec<WrittenGuide>, WriteError> {
    let base = match &options.root {
        Some(root) if root.is_absolute() => root.clone(),
        Some(root) => std::env::current_dir()
            .map_err(WriteError::Root)?
            .join(root),
        None => std::env::current_dir().map_err(WriteError::Root)?,
    };
    let root = normalize(&base);
    let target = resolve(&root, &options.out_dir);
    let fresh = !target.exists();
    let mut entries = guides.to_vec();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    let names = entries.iter().map(|(name, _)| *name).collect::<Vec<_>>();

    fs::create_dir_all(&target).map_err(|source| WriteError::Create {
        path: target.clone(),
        source,
    })?;
    remove_stale(&target, &names);
    for &(name, source) in &entries {
        let path = target.join(name);
        let content = match options.source_root.as_deref() {
            Some(source_root) => rewrite_links(source, &path, &root, source_root),
            None => source.to_string(),
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| WriteError::Create {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&path, content).map_err(|source| WriteError::Write {
            path: path.clone(),
            source,
        })?;
    }
    let manifest = serde_json::to_string_pretty(&names).map_err(WriteError::Manifest)?;
    fs::write(target.join(MANIFEST), format!("{manifest}\n")).map_err(|source| {
        WriteError::Write {
            path: target.join(MANIFEST),
            source,
        }
    })?;
    if fresh {
        remove_flat_set(&target, guides, &root, options.source_root.as_deref());
    }
    Ok(entries
        .into_iter()
        .map(|(name, _)| WrittenGuide {
            name: name.to_string(),
            path: target.join(name),
        })
        .collect())
}

fn guide_path(root: &Path, name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if !name.ends_with(".md") || candidate.is_absolute() {
        return None;
    }
    if candidate
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }
    let path = resolve(root, candidate);
    is_inside(root, &path).then_some(path)
}

fn read_manifest(dir: &Path) -> Option<Value> {
    let content = fs::read_to_string(dir.join(MANIFEST)).ok()?;
    serde_json::from_str(&content).ok()
}

fn manifest_names(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn is_safe_file(real_root: &Path, path: &Path) -> bool {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    let Ok(real_parent) = fs::canonicalize(parent) else {
        return false;
    };
    is_inside(real_root, &real_parent)
}

fn remove_stale(target: &Path, names: &[&str]) {
    let current = names.iter().copied().collect::<HashSet<_>>();
    let Ok(real) = fs::canonicalize(target) else {
        return;
    };
    let previous = read_manifest(target)
        .map(|value| manifest_names(&value))
        .unwrap_or_default();
    for name in previous {
        if current.contains(name.as_str()) {
            continue;
        }
        let Some(path) = guide_path(target, &name) else {
            continue;
        };
        if is_safe_file(&real, &path) {
            let _ = fs::remove_file(&path);
        }
    }
}

fn remove_flat_set(
    target: &Path,
    guides: &[(&str, &str)],
    root: &Path,
    source_root: Option<&Path>,
) {
    let Some(parent) = target.parent() else {
        return;
    };
    if target.file_name() != Some(OsStr::new("builtin"))
        || parent.file_name() != Some(OsStr::new(".contrib"))
    {
        return;
    }
    let Some(previous) = read_manifest(parent) else {
        return;
    };
    let Ok(real) = fs::canonicalize(parent) else {
        return;
    };
    for name in manifest_names(&previous) {
        let Some(path) = guide_path(parent, &name) else {
            continue;
        };
        let Some(source) = guides
            .iter()
            .find(|entry| entry.0 == name.as_str())
            .map(|entry| entry.1)
        else {
            continue;
        };
        if !is_safe_file(&real, &path) {
            continue;
        }
        let expected = match source_root {
            Some(source_root) => rewrite_links(source, &path, root, source_root),
            None => source.to_string(),
        };
        if fs::read_to_string(&path).is_ok_and(|current| current == expected) {
            let _ = fs::remove_file(&path);
        }
    }
    let manifest = parent.join(MANIFEST);
    if is_safe_file(&real, &manifest) {
        let _ = fs::remove_file(&manifest);
    }
}
