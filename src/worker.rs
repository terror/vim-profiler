use super::*;

#[derive(Debug)]
pub(crate) struct Worker {
  editor: Editor,
  file: Option<PathBuf>,
  iter: u64,
  sys: bool,
}

impl Worker {
  fn command(&self, log: &Path) -> Command {
    let mut command = Command::new(self.editor.to_string());

    command.stdout(Stdio::null()).stderr(Stdio::null());

    if let Some(file) = &self.file {
      command.arg(file);
    }

    command
      .arg("--startuptime")
      .arg(log)
      .args(["-f", "-c", "qa!"]);

    command
  }

  pub fn new(
    editor: Editor,
    iter: u64,
    sys: bool,
    file: Option<PathBuf>,
  ) -> Self {
    Self {
      editor,
      file,
      iter,
      sys,
    }
  }

  pub fn run(&self) -> Result<Vec<Plugin>> {
    let mut ret = HashMap::new();

    info!(
      "Executing `{} --startuptime` and parsing the log file {} time{}",
      self.editor,
      self.iter,
      if self.iter > 1 { "s" } else { "" }
    );

    for _ in 0..self.iter {
      let log = NamedTempFile::new()?;

      let status = self
        .command(log.path())
        .status()
        .context(error::StartupTimeSnafu)?;

      ensure!(
        status.success(),
        error::StartupTimeStatusSnafu {
          editor: self.editor,
          status,
        }
      );

      let content =
        fs::read_to_string(log.path()).context(error::ReadLogSnafu)?;

      for (name, time) in StartupLog::parse(&content).plugins(self.sys)? {
        ret.entry(name).or_insert_with(Vec::new).push(time);
      }
    }

    Ok(
      ret
        .into_iter()
        .map(|(name, times)| Plugin::new(name, times))
        .collect(),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::ffi::OsStr};

  #[test]
  fn command() {
    #[track_caller]
    fn case(file: Option<&str>, expected: &[&str]) {
      assert_eq!(
        Worker::new(Editor::Vim, 1, false, file.map(PathBuf::from))
          .command(Path::new("foo"))
          .get_args()
          .collect::<Vec<&OsStr>>(),
        expected,
      );
    }

    case(None, &["--startuptime", "foo", "-f", "-c", "qa!"]);
    case(
      Some("bar"),
      &["bar", "--startuptime", "foo", "-f", "-c", "qa!"],
    );
  }
}
