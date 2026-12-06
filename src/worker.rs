use super::*;

const SYSTEM_DIRECTORIES: [&str; 2] = ["/opt/homebrew", "/usr"];

#[derive(Debug)]
pub(crate) struct Worker {
  command: Command,
  file: Option<PathBuf>,
  iter: u64,
  sys: bool,
}

impl Worker {
  fn command(&self, log: &Path) -> Cmd {
    let mut command = Cmd::new(self.command.to_string());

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
    command: Command,
    iter: u64,
    sys: bool,
    file: Option<PathBuf>,
  ) -> Self {
    Self {
      command,
      file,
      iter,
      sys,
    }
  }

  /// Parse the contents of `vim.log`.
  ///
  /// 036.484  000.043  000.043: sourcing /path/to/plugin/file.vim
  ///                   ^^^^^^^                    ^^^^^^
  pub fn parse(&self, content: &str) -> Result<HashMap<String, f64>> {
    // In case the log contains windows-style path separators, they get replaced
    // with unix-style path separators. This saves us from a more complicated regex
    // pattern later on.
    let content = content.replace('\\', "/");

    if let Some(plugin_directory) = Self::plugin_directory(&content)? {
      let re = RegexBuilder::new(&format!(
        r"^\d+.\d+\s+\d+.\d+\s+(\d+.\d+): sourcing {}/([^/]+)/",
        regex::escape(&plugin_directory),
      ))
      .multi_line(true)
      .build()?;

      let mut plugins = HashMap::new();
      for capture in re.captures_iter(&content) {
        if let (Some(time), Some(plugin)) = (capture.get(1), capture.get(2)) {
          *plugins.entry(plugin.as_str().to_owned()).or_insert(0.0) +=
            time.as_str().parse::<f64>()?;
        }
      }

      if self.sys {
        let re = RegexBuilder::new(&format!(
          r"^\d+.\d+\s+\d+.\d+\s+(\d+.\d+): sourcing (?:{})/.+/([^/]+.vim)$",
          SYSTEM_DIRECTORIES.join("|"),
        ))
        .multi_line(true)
        .crlf(true)
        .build()?;

        for capture in re.captures_iter(&content) {
          if let (Some(time), Some(plugin)) = (capture.get(1), capture.get(2)) {
            *plugins.entry(plugin.as_str().to_owned()).or_insert(0.0) +=
              time.as_str().parse::<f64>()?;
          }
        }
      }

      return Ok(plugins);
    }

    Err(error::Error::PluginDirectory)
  }

  /// Grabs the plugin directory from the `vim.log` files contents.
  ///
  /// In order to get the plugin directory we simply need to
  /// grab the most common directory that shows up in the
  /// `vim.log` file that is not a subdirectory of a system plugin
  /// directory e.g /usr or /usr/local.
  pub fn plugin_directory(content: &str) -> Result<Option<String>> {
    let re = RegexBuilder::new(
      r"^\d+.\d+\s+\d+.\d+\s+\d+.\d+: sourcing (.+?)/(?:[^/]+/)(?:autoload|ftdetect|plugin|syntax)/[^/]+",
    ).multi_line(true).build()?;

    let mut counts = HashMap::new();
    for capture in re.captures_iter(content) {
      if let Some(directory) = capture.get(1) {
        if !SYSTEM_DIRECTORIES
          .iter()
          .any(|system| directory.as_str().starts_with(system))
        {
          *counts.entry(directory.as_str()).or_insert(0) += 1;
        }
      }
    }

    Ok(
      counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1))
        .map(|(k, _v)| k.to_string()),
    )
  }

  /// Execute `vim --startuptime` in a child process.
  /// Upon executing this command a `vim.log` file should be parsed
  /// and relevant data should be returned as a map.
  ///
  /// This will accumulate each value over all iterations and finally
  /// return the map with average values.
  pub fn run(&self) -> Result<Vec<Plugin>> {
    let mut ret = HashMap::new();

    info!(
      "Executing `{} --startuptime` and parsing the log file {} time{}",
      self.command,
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
          command: self.command.clone(),
          status,
        }
      );

      let plugins = self
        .parse(&fs::read_to_string(log.path()).context(error::ReadLogSnafu)?)?;

      for (k, v) in &plugins {
        ret.entry(k.to_owned()).or_insert_with(Vec::new).push(*v);
      }
    }

    Ok(
      ret
        .iter()
        .map(|(k, v)| Plugin::new(k.to_owned(), v.to_owned()))
        .collect::<Vec<Plugin>>(),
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
        Worker::new(Command::Vim, 1, false, file.map(PathBuf::from))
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

  #[test]
  fn plugin_directory() -> Result<()> {
    let content = r"
      042.203  011.313  010.704: sourcing /usr/local/Cellar/neovim/0.5.0/share/nvim/runtime/filetype.vim
      065.646  001.389  000.393: sourcing /usr/local/Cellar/neovim/0.5.0/share/nvim/runtime/syntax/syntax.vim
      038.356  000.029  000.029: sourcing /Users/.vim/plugged/vim-prettier/ftdetect/graphql.vim
      039.955  000.028  000.028: sourcing /Users/.vim/plugged/vim-polyglot/ftdetect/polyglot.vim
      040.327  000.058  000.058: sourcing /Users/.vim/plugged/vim-markdown/ftdetect/markdown.vim
      040.530  000.048  000.048: sourcing /Users/.vim/plugged/rust.vim/ftdetect/rust.vim
    ";

    assert_eq!(
      Worker::plugin_directory(&dedent(content))?.unwrap(),
      "/Users/.vim/plugged"
    );

    Ok(())
  }

  #[test]
  fn plugin_directory_empty_content() -> Result<()> {
    assert!(Worker::plugin_directory("")?.is_none());
    Ok(())
  }

  #[test]
  fn parse() -> Result<()> {
    let content = r"
      038.356  000.029  000.029: sourcing /Users/.vim/plugged/vim-prettier/ftdetect/graphql.vim
      039.955  000.028  000.028: sourcing /Users/.vim/plugged/vim-polyglot/ftdetect/polyglot.vim
      040.327  000.058  000.058: sourcing /Users/.vim/plugged/vim-markdown/ftdetect/markdown.vim
      040.530  000.048  000.048: sourcing /Users/.vim/plugged/rust.vim/ftdetect/rust.vim
    ";

    let cases = vec![
      ("vim-prettier", 0.029),
      ("vim-polyglot", 0.028),
      ("vim-markdown", 0.058),
      ("rust.vim", 0.048),
    ];

    let data =
      Worker::new(Command::Vim, 1, false, None).parse(&dedent(content))?;

    for (key, value) in cases {
      assert!(approx_eq!(f64, data[key], value, ulps = 2));
    }

    Ok(())
  }

  #[test]
  fn parse_escapes_plugin_directory() -> Result<()> {
    assert_eq!(
      Worker::new(Command::Vim, 1, false, None).parse(
        "000.000  000.000  000.001: sourcing /foo+bar/baz/plugin/qux.vim"
      )?,
      HashMap::from([("baz".into(), 0.001)]),
    );

    Ok(())
  }

  #[test]
  fn parse_system_plugins() -> Result<()> {
    assert_eq!(
      Worker::new(Command::Vim, 1, true, None).parse(concat!(
        "000.000  000.000  000.001: sourcing /foo/bar/plugin/baz.vim\n",
        "000.000  000.000  000.002: sourcing /usr/local/share/vim/plugin/qux.vim\n",
      ))?,
      HashMap::from([("bar".into(), 0.001), ("qux.vim".into(), 0.002)]),
    );

    Ok(())
  }

  #[test]
  fn parse_system_plugin_line_endings() {
    #[track_caller]
    fn case(newline: &str, terminator: &str) {
      assert_eq!(
        Worker::new(Command::Vim, 1, true, None)
          .parse(&format!(
            "000.000  000.000  000.001: sourcing /foo/bar/plugin/baz.vim{newline}000.000  000.000  000.002: sourcing /usr/share/vim/plugin/qux.vim{terminator}"
          ))
          .unwrap(),
        HashMap::from([("bar".into(), 0.001), ("qux.vim".into(), 0.002)]),
      );
    }

    case("\n", "");
    case("\r\n", "\r\n");
  }

  #[test]
  fn parse_homebrew() -> Result<()> {
    assert_eq!(
      Worker::new(Command::Vim, 1, true, None).parse(concat!(
        "000.000  000.000  000.001: sourcing /opt/homebrew/share/nvim/runtime/plugin/foo.vim\n",
        "000.000  000.000  000.002: sourcing /opt/homebrew/share/nvim/runtime/plugin/bar.vim\n",
        "000.000  000.000  000.003: sourcing /baz/qux/plugin/quux.vim\n",
      ))?,
      HashMap::from([
        ("bar.vim".into(), 0.002),
        ("foo.vim".into(), 0.001),
        ("qux".into(), 0.003),
      ]),
    );

    Ok(())
  }
}
