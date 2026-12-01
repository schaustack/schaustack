use std::path::PathBuf;

use terminal_decorate::Decorate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueKind {
    Width,
    Count,
    Title,
    List,
    OrderedListCount,
    UnorderedListCount,
}

impl IssueKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Width => "width",
            Self::Count => "count",
            Self::Title => "title",
            Self::List => "list",
            Self::OrderedListCount => "ordered list count",
            Self::UnorderedListCount => "unordered list count",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub line: Option<u32>,
    pub kind: IssueKind,
    pub actual: u32,
    pub limit: u32,
}

#[derive(Clone, Debug)]
pub struct FileReport {
    pub path: String,
    pub rule: String,
    pub lines: u32,
    pub max_width: u32,
    pub width_limit: u32,
    pub count_limit: u32,
    pub issues: Vec<Issue>,
}

#[derive(Clone, Debug)]
pub struct CheckReport {
    pub root: PathBuf,
    pub checked: Vec<FileReport>,
}

impl CheckReport {
    pub fn issue_count(&self) -> usize {
        self.checked
            .iter()
            .map(|file| file.issues.len())
            .sum::<usize>()
    }

    pub fn failed_files(&self) -> usize {
        self.checked
            .iter()
            .filter(|file| !file.issues.is_empty())
            .count()
    }

    pub fn is_success(&self) -> bool {
        self.issue_count() == 0
    }
}

pub fn print(report: &CheckReport) {
    for file in &report.checked {
        if file.issues.is_empty() {
            continue;
        }
        println!(
            "{} {} {}",
            "fail".red().bold(),
            (&file.path).red().bold(),
            format!(
                "({} lines, max width {}, rule {})",
                file.lines, file.max_width, file.rule
            )
            .dim()
        );
        for issue in &file.issues {
            let location = match issue.line {
                Some(line) => format!("{}:{}", file.path, line),
                None => file.path.clone(),
            };
            println!(
                "  {} {} {} > {}",
                issue.kind.label().yellow().bold(),
                location.dim(),
                issue.actual.to_string().red().bold(),
                issue.limit.to_string().dim()
            );
        }
    }

    let summary = format!(
        "{} files checked, {} failed, {} issues",
        report.checked.len(),
        report.failed_files(),
        report.issue_count()
    );
    if report.is_success() {
        println!("{} {}", "lines ok".green().bold(), summary.green());
    } else {
        println!("{} {}", "lines failed".red().bold(), summary.red());
    }
}
