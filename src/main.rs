use {
  arguments::Arguments,
  charts::{Chart, HorizontalBarView, ScaleBand, ScaleLinear},
  clap::{Parser, ValueEnum},
  csv::Writer,
  editor::Editor,
  env_logger::{self},
  error::Error,
  export::{plot, write},
  log::{LevelFilter, info},
  num_traits::cast::ToPrimitive,
  plugin::Plugin,
  plugins::Plugins,
  printer::Printer,
  snafu::{ResultExt, Snafu, ensure},
  startup_log::StartupLog,
  std::{
    collections::{BTreeMap, HashMap},
    convert::TryFrom,
    fmt::{self, Display, Formatter},
    fs,
    io::{self},
    iter,
    num::NonZeroU64,
    path::{Path, PathBuf},
    process,
    process::{Command, ExitStatus, Stdio},
  },
  tempfile::NamedTempFile,
  utils::repeat,
  worker::Worker,
};

mod arguments;
mod editor;
mod error;
mod export;
mod plugin;
mod plugins;
mod printer;
mod startup_log;
mod utils;
mod worker;

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
pub(crate) use {float_cmp::approx_eq, indoc::indoc};

fn main() {
  match Arguments::parse().run() {
    Ok(()) => {}
    Err(e) => {
      eprintln!("{e}");
      process::exit(1);
    }
  }
}
