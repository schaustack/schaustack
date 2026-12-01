use std::ffi::OsString;
use std::path::PathBuf;

use napi::bindgen_prelude::{AsyncTask, Error, Result, Task};
use napi_derive::napi;

use crate::{
    CheckOptions as CoreCheckOptions, CheckReport, FileReport, Issue, check as run_check,
    run_cli as run_cli_core,
};

#[napi(object)]
pub struct CheckOptions {
    pub root: Option<String>,
    pub config: Option<String>,
}

#[napi(object)]
pub struct CheckIssue {
    pub line: Option<u32>,
    pub kind: String,
    pub actual: u32,
    pub limit: u32,
}

#[napi(object)]
pub struct CheckFile {
    pub path: String,
    pub rule: String,
    pub lines: u32,
    pub max_width: u32,
    pub width_limit: u32,
    pub count_limit: u32,
    pub issues: Vec<CheckIssue>,
}

#[napi(object)]
pub struct CheckResult {
    pub root: String,
    pub checked: u32,
    pub failed: u32,
    pub issues: u32,
    pub files: Vec<CheckFile>,
}

pub struct CheckTask {
    options: CoreCheckOptions,
}

impl Task for CheckTask {
    type Output = CheckReport;
    type JsValue = CheckResult;

    fn compute(&mut self) -> Result<CheckReport> {
        smol::block_on(run_check(self.options.clone()))
            .map_err(|error| Error::from_reason(error.to_string()))
    }

    fn resolve(&mut self, _env: napi::Env, output: CheckReport) -> Result<CheckResult> {
        Ok(report_to_js(output))
    }
}

#[napi(js_name = "checkLines", ts_return_type = "Promise<CheckResult>")]
pub fn check_lines(options: Option<CheckOptions>) -> AsyncTask<CheckTask> {
    let options = options.unwrap_or(CheckOptions {
        root: None,
        config: None,
    });
    AsyncTask::new(CheckTask {
        options: CoreCheckOptions {
            root: options.root.map(PathBuf::from),
            config: options.config.map(PathBuf::from),
        },
    })
}

pub struct CliTask {
    args: Vec<String>,
}

impl Task for CliTask {
    type Output = u8;
    type JsValue = u32;

    fn compute(&mut self) -> Result<u8> {
        Ok(run_cli_core(self.args.iter().cloned().map(OsString::from)))
    }

    fn resolve(&mut self, _env: napi::Env, output: u8) -> Result<u32> {
        Ok(output as u32)
    }
}

#[napi(js_name = "runCli", ts_return_type = "Promise<number>")]
pub fn run_cli(args: Vec<String>) -> AsyncTask<CliTask> {
    AsyncTask::new(CliTask { args })
}

fn report_to_js(report: CheckReport) -> CheckResult {
    let checked = report.checked.len() as u32;
    let failed = report
        .checked
        .iter()
        .filter(|file| !file.issues.is_empty())
        .count() as u32;
    let issues = report
        .checked
        .iter()
        .map(|file| file.issues.len())
        .sum::<usize>() as u32;
    CheckResult {
        root: report.root.to_string_lossy().into_owned(),
        checked,
        failed,
        issues,
        files: report.checked.into_iter().map(file_to_js).collect(),
    }
}

fn file_to_js(file: FileReport) -> CheckFile {
    CheckFile {
        path: file.path,
        rule: file.rule,
        lines: file.lines,
        max_width: file.max_width,
        width_limit: file.width_limit,
        count_limit: file.count_limit,
        issues: file.issues.into_iter().map(issue_to_js).collect(),
    }
}

fn issue_to_js(issue: Issue) -> CheckIssue {
    CheckIssue {
        line: issue.line,
        kind: issue.kind.label().to_string(),
        actual: issue.actual,
        limit: issue.limit,
    }
}
