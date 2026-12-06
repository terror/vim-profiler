use {
  arguments::Arguments,
  charts::{Chart, HorizontalBarView, ScaleBand, ScaleLinear},
  clap::{Parser, ValueEnum},
  csv::Writer,
  editor::Editor,
  error::Error,
  log::{LevelFilter, info},
  plugin::Plugin,
  profile::Profile,
  profiler::Profiler,
  snafu::{ErrorCompat, OptionExt, ResultExt, Snafu, ensure},
  startup_log::StartupLog,
  std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    num::NonZeroU64,
    path::{Path, PathBuf},
    process::{Command, ExitCode, ExitStatus, Stdio},
  },
  summary::Summary,
  tempfile::NamedTempFile,
};

#[cfg(test)]
use indoc::indoc;

mod arguments;
mod editor;
mod error;
mod plugin;
mod profile;
mod profiler;
mod startup_log;
mod summary;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn main() -> ExitCode {
  let Err(error) = Arguments::parse().run() else {
    return ExitCode::SUCCESS;
  };

  eprintln!("error: {error}");

  for (i, cause) in error.iter_chain().skip(1).enumerate() {
    if i == 0 {
      eprintln!();
      eprintln!("because:");
    }

    eprintln!("- {cause}");
  }

  ExitCode::FAILURE
}
