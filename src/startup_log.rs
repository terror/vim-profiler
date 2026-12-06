use super::*;

const PLUGIN_SUBDIRECTORIES: [&str; 4] =
  ["autoload", "ftdetect", "plugin", "syntax"];

const SYSTEM_DIRECTORIES: [&str; 2] = ["/opt/homebrew", "/usr"];

#[derive(Debug, PartialEq)]
pub(crate) struct StartupLog {
  sourced: Vec<(String, f64)>,
}

impl StartupLog {
  pub(crate) fn parse(content: &str) -> Self {
    Self {
      sourced: content
        .lines()
        .filter_map(|line| {
          let (times, path) = line.split_once(": sourcing ")?;

          let [_, _, time] =
            times.split_whitespace().collect::<Vec<&str>>()[..]
          else {
            return None;
          };

          Some((path.replace('\\', "/"), time.parse().ok()?))
        })
        .collect(),
    }
  }

  fn plugin_directory(&self) -> Option<&str> {
    let mut counts = BTreeMap::<&str, usize>::new();

    for (path, _) in &self.sourced {
      if let Some(directory) = Self::plugin_root(path)
        && !SYSTEM_DIRECTORIES
          .iter()
          .any(|system| directory.starts_with(system))
      {
        *counts.entry(directory).or_default() += 1;
      }
    }

    counts
      .into_iter()
      .max_by_key(|(_, count)| *count)
      .map(|(directory, _)| directory)
  }

  fn plugin_name<'a>(directory: &str, path: &'a str) -> Option<&'a str> {
    path
      .strip_prefix(directory)?
      .strip_prefix('/')?
      .split_once('/')
      .map(|(name, _)| name)
  }

  fn plugin_root(path: &str) -> Option<&str> {
    path
      .match_indices('/')
      .map(|(i, _)| i)
      .filter(|&i| i > 0)
      .find_map(|i| {
        let mut components = path[i + 1..].splitn(3, '/');

        let name = components.next()?;
        let subdirectory = components.next()?;
        let rest = components.next()?;

        (!name.is_empty()
          && PLUGIN_SUBDIRECTORIES.contains(&subdirectory)
          && !rest.is_empty()
          && !rest.starts_with('/'))
        .then_some(&path[..i])
      })
  }

  pub(crate) fn plugins(&self, system: bool) -> Result<BTreeMap<String, f64>> {
    let directory = self.plugin_directory().context(error::PluginDirectory)?;

    let mut plugins = BTreeMap::<String, f64>::new();

    for (path, time) in &self.sourced {
      if let Some(name) = Self::plugin_name(directory, path)
        .or_else(|| Self::system_plugin(path).filter(|_| system))
      {
        *plugins.entry(name.into()).or_default() += time;
      }
    }

    Ok(plugins)
  }

  fn system_plugin(path: &str) -> Option<&str> {
    SYSTEM_DIRECTORIES.iter().find_map(|directory| {
      let (parent, name) = path
        .strip_prefix(directory)?
        .strip_prefix('/')?
        .rsplit_once('/')?;

      (!parent.is_empty()
        && name
          .strip_suffix(".vim")
          .is_some_and(|stem| !stem.is_empty()))
      .then_some(name)
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn crlf() {
    assert_eq!(
      StartupLog::parse(
        "000.000  000.000  000.500: sourcing /foo/bar/plugin/bar.vim\r\n"
      )
      .plugins(false)
      .unwrap(),
      BTreeMap::from([("bar".into(), 0.5)]),
    );
  }

  #[test]
  fn ignored_lines() {
    assert_eq!(
      StartupLog::parse(indoc! {"
        000.000  000.000: --- VIM STARTING ---
        000.000  000.500: sourcing /foo/bar/plugin/bar.vim
        foo: sourcing /foo/bar/plugin/bar.vim
        000.000  000.000  foo: sourcing /foo/bar/plugin/bar.vim
        000.000  000.000  000.500: sourcing /foo/bar/plugin/bar.vim
      "}),
      StartupLog {
        sourced: vec![("/foo/bar/plugin/bar.vim".into(), 0.5)],
      },
    );
  }

  #[test]
  fn missing_plugin_directory() {
    assert!(matches!(
      StartupLog::parse("").plugins(false),
      Err(Error::PluginDirectory),
    ));
  }

  #[test]
  fn plugin_directory() {
    #[track_caller]
    fn case(content: &str, expected: Option<&str>) {
      assert_eq!(StartupLog::parse(content).plugin_directory(), expected);
    }

    case("", None);

    case("000.000  000.000  000.500: sourcing /foo/bar/plugin", None);

    case(
      "000.000  000.000  000.500: sourcing /foo/bar/baz/plugin/qux.vim",
      Some("/foo/bar"),
    );

    case(
      indoc! {"
        000.000  000.000  000.500: sourcing /foo/bar/plugin/bar.vim
        000.000  000.000  000.500: sourcing /foo/baz/ftdetect/baz.vim
        000.000  000.000  000.500: sourcing /qux/bar/plugin/bar.vim
      "},
      Some("/foo"),
    );

    case(
      indoc! {"
        000.000  000.000  000.500: sourcing /opt/homebrew/share/nvim/runtime/plugin/foo.vim
        000.000  000.000  000.500: sourcing /opt/homebrew/share/nvim/runtime/plugin/bar.vim
        000.000  000.000  000.500: sourcing /usr/share/vim/vim91/plugin/baz.vim
        000.000  000.000  000.500: sourcing /qux/bar/plugin/bar.vim
      "},
      Some("/qux"),
    );
  }

  #[test]
  fn plugins() {
    assert_eq!(
      StartupLog::parse(indoc! {"
        000.000  000.000  000.250: sourcing /foo/bar/plugin/bar.vim
        000.000  000.000  000.500: sourcing /foo/bar/autoload/bar.vim
        000.000  000.000  001.000: sourcing /foo/baz/plugin/baz.vim
        000.000  000.000  002.000: sourcing /usr/share/vim/plugin/qux.vim
      "})
      .plugins(false)
      .unwrap(),
      BTreeMap::from([("bar".into(), 0.75), ("baz".into(), 1.0)]),
    );
  }

  #[test]
  fn system_plugins() {
    assert_eq!(
      StartupLog::parse(indoc! {"
        000.000  000.000  000.500: sourcing /foo/bar/plugin/bar.vim
        000.000  000.000  001.000: sourcing /usr/local/share/vim/plugin/baz.vim
        000.000  000.000  002.000: sourcing /opt/homebrew/share/nvim/runtime/plugin/qux.vim
        000.000  000.000  004.000: sourcing /usr/share/vim/vimrc
      "})
      .plugins(true)
      .unwrap(),
      BTreeMap::from([
        ("bar".into(), 0.5),
        ("baz.vim".into(), 1.0),
        ("qux.vim".into(), 2.0),
      ]),
    );
  }

  #[test]
  fn windows_paths() {
    assert_eq!(
      StartupLog::parse(
        r"000.000  000.000  000.500: sourcing C:\foo\bar\plugin\bar.vim"
      )
      .plugins(false)
      .unwrap(),
      BTreeMap::from([("bar".into(), 0.5)]),
    );
  }
}
