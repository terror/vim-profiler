use super::*;

#[derive(Debug, Parser)]
#[command(about = "A vim profiling tool", name = "vim-profiler", version)]
pub(crate) struct Arguments {
  #[arg(
    default_value = "vim",
    help = "Command to run, e.g. vim or neovim",
    long,
    short
  )]
  command: Editor,
  #[arg(
    default_value_t = 10,
    help = "Number of plugins to list",
    long,
    short = 'n'
  )]
  count: usize,
  #[arg(help = "Export results to CSV file", long, short)]
  export: Option<PathBuf>,
  #[arg(help = "File to open", long, short)]
  file: Option<PathBuf>,
  #[arg(
    default_value_t = NonZeroU64::MIN,
    help = "Number of iterations",
    long,
    short
  )]
  iter: NonZeroU64,
  #[arg(help = "Plot results to SVG file", long, short)]
  plot: Option<PathBuf>,
  #[arg(
    default_value_t = 2,
    help = "Number of decimal places to display",
    long,
    short = 'x'
  )]
  precision: usize,
  #[arg(help = "Display fastest plugins first", long, short)]
  reverse: bool,
  #[arg(help = "Include system plugins", long, short)]
  sys: bool,
  #[arg(help = "Print informational messages", long, short)]
  verbose: bool,
}

impl Arguments {
  pub(crate) fn run(self) -> Result {
    env_logger::Builder::new()
      .filter_level(if self.verbose {
        LevelFilter::Info
      } else {
        LevelFilter::Error
      })
      .parse_default_env()
      .init();

    let mut profile = Profiler {
      editor: self.command,
      file: self.file,
      iterations: self.iter,
      system: self.sys,
    }
    .run()?;

    profile.sort(self.reverse);

    if self.export.is_none() && self.plot.is_none() {
      print!(
        "{}",
        Summary {
          count: self.count,
          plugins: profile.plugins(),
          precision: self.precision,
          reverse: self.reverse,
        }
      );

      return Ok(());
    }

    if let Some(path) = &self.export {
      profile.export(path)?;
    }

    if let Some(path) = &self.plot {
      profile.plot(path)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, clap::error::ErrorKind};

  #[test]
  fn version() {
    assert_eq!(
      Arguments::try_parse_from(["vp", "--version"])
        .unwrap_err()
        .kind(),
      ErrorKind::DisplayVersion,
    );
  }

  #[test]
  fn zero_iterations() {
    assert_eq!(
      Arguments::try_parse_from(["vp", "--iter", "0"])
        .unwrap_err()
        .kind(),
      ErrorKind::ValueValidation,
    );
  }
}
