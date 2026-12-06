use super::*;

pub(crate) struct Profiler {
  pub(crate) editor: Editor,
  pub(crate) file: Option<PathBuf>,
  pub(crate) iterations: NonZeroU64,
  pub(crate) system: bool,
}

impl Profiler {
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

  pub(crate) fn run(&self) -> Result<Profile> {
    info!(
      "Running `{} --startuptime` {} time(s)",
      self.editor, self.iterations,
    );

    let mut times = BTreeMap::<String, Vec<f64>>::new();

    for _ in 0..self.iterations.get() {
      let log = NamedTempFile::new().context(error::StartupLogCreate)?;

      let status =
        self
          .command(log.path())
          .status()
          .context(error::EditorInvoke {
            editor: self.editor,
          })?;

      ensure!(
        status.success(),
        error::EditorStatus {
          editor: self.editor,
          status,
        }
      );

      let content = fs::read_to_string(log.path())
        .context(error::StartupLogRead { path: log.path() })?;

      for (name, time) in StartupLog::parse(&content).plugins(self.system)? {
        times.entry(name).or_default().push(time);
      }
    }

    Ok(Profile::new(times))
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
        Profiler {
          editor: Editor::Vim,
          file: file.map(PathBuf::from),
          iterations: NonZeroU64::MIN,
          system: false,
        }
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
