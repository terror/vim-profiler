use {
  arguments::Arguments,
  charts::{Chart, HorizontalBarView, ScaleBand, ScaleLinear},
  clap::{Parser, ValueEnum},
  csv::Writer,
  editor::Editor,
  error::Error,
  log::{LevelFilter, info},
  num_traits::cast::ToPrimitive,
  plugin::Plugin,
  profile::Profile,
  profiler::Profiler,
  snafu::{ResultExt, Snafu, ensure},
  startup_log::StartupLog,
  std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    num::NonZeroU64,
    path::{Path, PathBuf},
    process::{self, Command, ExitStatus, Stdio},
  },
  summary::Summary,
  tempfile::NamedTempFile,
};

#[cfg(test)]
use {float_cmp::approx_eq, indoc::indoc};

mod arguments;
mod editor;
mod error;
mod plugin;
mod profile;
mod profiler;
mod startup_log;
mod summary;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn main() {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("{error}");
    process::exit(1);
  }
}
