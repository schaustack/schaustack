use std::ffi::OsString;
use std::path::PathBuf;

use napi::bindgen_prelude::{AsyncTask, Error, Result, Task};
use napi_derive::napi;

use crate::{
    SOURCE_ROOT, WriteOptions as CoreWriteOptions, WrittenGuide as CoreWrittenGuide,
    embedded_guides, run_cli as run_cli_core, write_guides as run_write,
};

#[napi(object)]
pub struct WriteOptions {
    pub out_dir: Option<String>,
    pub root: Option<String>,
    pub source_root: Option<String>,
}

#[napi(object)]
pub struct WrittenGuide {
    pub name: String,
    pub path: String,
}

pub struct WriteTask {
    options: CoreWriteOptions,
}

impl Task for WriteTask {
    type Output = Vec<CoreWrittenGuide>;
    type JsValue = Vec<WrittenGuide>;

    fn compute(&mut self) -> Result<Self::Output> {
        run_write(embedded_guides(), &self.options)
            .map_err(|error| Error::from_reason(error.to_string()))
    }

    fn resolve(&mut self, _env: napi::Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output
            .into_iter()
            .map(|guide| WrittenGuide {
                name: guide.name,
                path: guide.path.to_string_lossy().into_owned(),
            })
            .collect())
    }
}

#[napi(
    js_name = "writeGuides",
    ts_return_type = "Promise<Array<WrittenGuide>>"
)]
pub fn write_guides(options: Option<WriteOptions>) -> AsyncTask<WriteTask> {
    let options = options.unwrap_or(WriteOptions {
        out_dir: None,
        root: None,
        source_root: None,
    });
    AsyncTask::new(WriteTask {
        options: CoreWriteOptions {
            out_dir: PathBuf::from(
                options
                    .out_dir
                    .unwrap_or_else(|| ".contrib/builtin".to_string()),
            ),
            root: options.root.map(PathBuf::from),
            source_root: Some(
                options
                    .source_root
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(SOURCE_ROOT)),
            ),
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
