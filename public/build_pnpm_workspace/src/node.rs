use std::ffi::OsString;

use napi::bindgen_prelude::{AsyncTask, Error, Result, Task};
use napi_derive::napi;

use crate::{
    BuildOptions as CoreBuildOptions, BuildSummary, build as run_build, run_cli as run_cli_core,
};

#[napi(object)]
pub struct BuildOptions {
    pub workspace: Option<bool>,
    pub package: Option<String>,
    pub script: Option<String>,
    pub force: Option<bool>,
}

#[napi(object)]
pub struct BuildResult {
    pub built: Vec<String>,
    pub cached: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<String>,
}

pub struct BuildTask {
    options: CoreBuildOptions,
}

impl Task for BuildTask {
    type Output = BuildSummary;
    type JsValue = BuildResult;

    fn compute(&mut self) -> Result<BuildSummary> {
        run_build(self.options.clone()).map_err(|error| Error::from_reason(error.to_string()))
    }

    fn resolve(&mut self, _env: napi::Env, output: BuildSummary) -> Result<BuildResult> {
        Ok(BuildResult {
            built: output.built,
            cached: output.cached,
            skipped: output.skipped,
            failed: output.failed,
        })
    }
}

#[napi(ts_return_type = "Promise<BuildResult>")]
pub fn build(options: Option<BuildOptions>) -> AsyncTask<BuildTask> {
    let options = options.unwrap_or(BuildOptions {
        workspace: None,
        package: None,
        script: None,
        force: None,
    });
    AsyncTask::new(BuildTask {
        options: CoreBuildOptions {
            workspace: options.workspace.unwrap_or(false),
            package: options.package,
            script: options.script.unwrap_or_else(|| "build:self".to_string()),
            force: options.force.unwrap_or(false),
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
