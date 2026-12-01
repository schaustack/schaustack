use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ignore::WalkBuilder;

use crate::CheckError;
use crate::comment::Markers;
use crate::config::{Config, ListCount, Rule};
use crate::directive;
use crate::report::{FileReport, Issue, IssueKind};

const IGNORED_DIRS: &[&str] = &[".git", "node_modules", "target", "out", "dist"];
const IGNORED_FILES: &[&str] = &[
    "Cargo.lock",
    "pnpm-lock.yaml",
    "pnpm-lock.yml",
    "package-lock.json",
    "yarn.lock",
    "bun.lock",
    "bun.lockb",
];

pub(crate) struct Candidate {
    path: PathBuf,
    relative: String,
    rule: String,
    width: usize,
    count: usize,
    title: usize,
    list: usize,
    ordered: ListCount,
    unordered: ListCount,
    markers: Markers,
}

/// Collects every git-visible file and applies the configured rules.
///
/// The git file list includes tracked files and untracked files that git does
/// not ignore, so a new source file is checked before it is committed. The
/// walk fallback keeps the command usable outside a repository.
pub(crate) fn collect(root: &Path, config: &Config) -> Result<Vec<Candidate>, CheckError> {
    let mut candidates = Vec::new();
    match git_files(root) {
        Some(files) => collect_git(root, &files, config, &mut candidates),
        None => collect_walk(root, config, &mut candidates)?,
    }
    candidates.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(candidates)
}

fn collect_git(root: &Path, files: &[PathBuf], config: &Config, candidates: &mut Vec<Candidate>) {
    for file in files {
        let relative = normalize(file);
        if is_ignored(&relative) {
            continue;
        }
        let path = root.join(file);
        if !path.is_file() {
            continue;
        }
        if let Some(rule) = config.rule_for(&relative) {
            let markers = config.markers_for(&relative);
            candidates.push(candidate(path, relative, rule, markers));
        }
    }
}

fn collect_walk(
    root: &Path,
    config: &Config,
    candidates: &mut Vec<Candidate>,
) -> Result<(), CheckError> {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(false)
        .require_git(false)
        .parents(true)
        .ignore(true)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(false);
    builder.filter_entry(|entry| {
        if entry.depth() == 0 {
            return true;
        }
        let name = entry.file_name().to_string_lossy();
        !IGNORED_DIRS.contains(&name.as_ref())
    });

    for result in builder.build() {
        let entry = result.map_err(|source| CheckError::Walk {
            path: root.to_path_buf(),
            source,
        })?;
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        let path = entry.path();
        let relative = path.strip_prefix(root).unwrap_or(path);
        let relative = normalize(relative);
        if is_ignored(&relative) {
            continue;
        }
        if let Some(rule) = config.rule_for(&relative) {
            let markers = config.markers_for(&relative);
            candidates.push(candidate(path.to_path_buf(), relative, rule, markers));
        }
    }
    Ok(())
}

fn candidate(path: PathBuf, relative: String, rule: &Rule, markers: Markers) -> Candidate {
    Candidate {
        path,
        relative,
        rule: rule.name.clone(),
        width: rule.width,
        count: rule.count,
        title: rule.title,
        list: rule.list,
        ordered: rule.ordered,
        unordered: rule.unordered,
        markers,
    }
}

fn git_files(root: &Path) -> Option<Vec<PathBuf>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut files = Vec::new();
    for entry in output.stdout.split(|&byte| byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let path = String::from_utf8_lossy(entry).replace('\\', "/");
        if !path.is_empty() {
            files.push(PathBuf::from(path));
        }
    }
    Some(files)
}

pub(crate) fn check(candidate: Candidate) -> Result<FileReport, CheckError> {
    let path = candidate.path;
    let source = fs::read_to_string(&path).map_err(|source| CheckError::Read { path, source })?;
    let limits = directive::limits(
        &source,
        &candidate.markers,
        directive::Limits {
            width: candidate.width,
            count: candidate.count,
            title: candidate.title,
            list: candidate.list,
        },
    );
    let mut issues = Vec::new();
    let mut lines = 0u32;
    let mut max_width = 0u32;
    for (index, line) in source.lines().enumerate() {
        lines += 1;
        let width = line.chars().count() as u32;
        max_width = max_width.max(width);
        if width > limits.width as u32 {
            issues.push(Issue {
                line: Some(index as u32 + 1),
                kind: IssueKind::Width,
                actual: width,
                limit: limits.width as u32,
            });
        }
    }
    issues.extend(crate::doc::issues(
        &source,
        &candidate.relative,
        &candidate.markers,
        crate::doc::Limits {
            title: limits.title,
            list: limits.list,
            ordered: candidate.ordered,
            unordered: candidate.unordered,
        },
    ));
    if lines > limits.count as u32 {
        issues.push(Issue {
            line: None,
            kind: IssueKind::Count,
            actual: lines,
            limit: limits.count as u32,
        });
    }
    issues.sort_by_key(|issue| issue.line.unwrap_or(u32::MAX));
    Ok(FileReport {
        path: candidate.relative,
        rule: candidate.rule,
        lines,
        max_width,
        width_limit: limits.width as u32,
        count_limit: limits.count as u32,
        issues,
    })
}

fn is_ignored(relative: &str) -> bool {
    let file = relative.rsplit('/').next().unwrap_or(relative);
    IGNORED_FILES.contains(&file) || relative.split('/').any(|part| IGNORED_DIRS.contains(&part))
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::collect;
    use crate::config::Config;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let unique = format!(
                "check_lines-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            );
            let path = std::env::temp_dir().join(unique);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Built-in ignore rules hide generated and lock files.
    ///
    /// The temp tree places source files next to `node_modules`, `target`,
    /// `out`, and lockfiles, so only the source paths may survive collection.
    #[test]
    fn skips_ignored_paths() {
        let temp = TempDir::new();
        for dir in ["src", "node_modules/pkg", "target/debug", "out"] {
            fs::create_dir_all(temp.path().join(dir)).unwrap();
        }
        for file in [
            "src/lib.rs",
            "src/app.ts",
            "node_modules/pkg/index.js",
            "target/debug/build.rs",
            "out/index.js",
            "Cargo.lock",
            "pnpm-lock.yaml",
        ] {
            fs::write(temp.path().join(file), "fn main() {}\n").unwrap();
        }
        let config = Config::defaults().unwrap();
        let candidates = collect(temp.path(), &config).unwrap();
        let paths = candidates
            .iter()
            .map(|candidate| candidate.relative.as_str())
            .collect::<Vec<_>>();
        assert_eq!(paths, vec!["src/app.ts", "src/lib.rs"]);
    }
}
