use {
  arguments::Arguments,
  charts::{Chart, HorizontalBarView, ScaleBand, ScaleLinear},
  clap::Parser,
  command::Command,
  csv::Writer,
  env_logger::{self},
  error::Error,
  export::{plot, write},
  log::{LevelFilter, info},
  num_traits::cast::ToPrimitive,
  plugin::Plugin,
  plugins::Plugins,
  printer::Printer,
  regex::RegexBuilder,
  snafu::{ResultExt, Snafu, ensure},
  std::{
    collections::HashMap,
    convert::TryFrom,
    fmt::{self, Display, Formatter},
    fs,
    io::{self},
    iter,
    num::{self, NonZeroU64},
    path::{Path, PathBuf},
    process,
    process::{Command as Cmd, ExitStatus, Stdio},
    str::FromStr,
  },
  tempfile::NamedTempFile,
  utils::repeat,
  worker::Worker,
};

mod arguments;
mod command;
mod error;
mod export;
mod plugin;
mod plugins;
mod printer;
mod utils;
mod worker;

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
pub(crate) use {float_cmp::approx_eq, textwrap::dedent};

fn main() {
  match Arguments::parse().run() {
    Ok(()) => {}
    Err(e) => {
      eprintln!("{e}");
      process::exit(1);
    }
  }
}
