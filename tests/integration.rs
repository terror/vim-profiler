#![cfg(unix)]

use {
  indoc::indoc,
  pretty_assertions::assert_eq,
  std::{fs, os::unix::fs::PermissionsExt, process::Command, str},
  tempfile::TempDir,
};

const EDITOR: &str = r#"#!/bin/sh
n=0
if [ -f count ]; then read -r n < count; fi
echo $((n + 1)) > count
while [ "$#" -gt 0 ]; do
  if [ "$1" = --startuptime ]; then
    while IFS= read -r line; do printf '%s\n' "$line"; done < "log$n" > "$2"
  fi
  shift
done
exit "$EDITOR_STATUS"
"#;

const LOG: &str = indoc! {"
  000.000  000.000  000.500: sourcing /foo/bar/plugin/bar.vim
  000.000  000.000  001.000: sourcing /foo/baz/plugin/baz.vim
  000.000  000.000  002.000: sourcing /usr/share/vim/plugin/qux.vim
"};

struct Test {
  arguments: Vec<String>,
  editor: Option<&'static str>,
  editor_status: i32,
  expected_files: Vec<(&'static str, String)>,
  expected_status: i32,
  expected_stderr: String,
  expected_stdout: String,
  expected_svgs: Vec<&'static str>,
  logs: Vec<&'static str>,
  tempdir: TempDir,
}

impl Test {
  fn arguments(mut self, arguments: &[&str]) -> Self {
    self
      .arguments
      .extend(arguments.iter().map(|argument| (*argument).to_owned()));

    self
  }

  fn editor(mut self, editor: Option<&'static str>) -> Self {
    self.editor = editor;

    self
  }

  fn editor_status(mut self, editor_status: i32) -> Self {
    self.editor_status = editor_status;

    self
  }

  fn expected_file(mut self, path: &'static str, content: &str) -> Self {
    self.expected_files.push((path, content.to_owned()));

    self
  }

  fn expected_status(mut self, expected_status: i32) -> Self {
    self.expected_status = expected_status;

    self
  }

  fn expected_stderr(mut self, expected_stderr: &str) -> Self {
    expected_stderr.clone_into(&mut self.expected_stderr);

    self
  }

  fn expected_stdout(mut self, expected_stdout: &str) -> Self {
    expected_stdout.clone_into(&mut self.expected_stdout);

    self
  }

  fn expected_svg(mut self, path: &'static str) -> Self {
    self.expected_svgs.push(path);

    self
  }

  fn log(mut self, log: &'static str) -> Self {
    self.logs.push(log);

    self
  }

  fn new() -> Self {
    Self {
      arguments: Vec::new(),
      editor: Some("vim"),
      editor_status: 0,
      expected_files: Vec::new(),
      expected_status: 0,
      expected_stderr: String::new(),
      expected_stdout: String::new(),
      expected_svgs: Vec::new(),
      logs: Vec::new(),
      tempdir: TempDir::new().unwrap(),
    }
  }

  fn run(self) {
    let root = self.tempdir.path();

    let bin = root.join("bin");

    fs::create_dir(&bin).unwrap();

    if let Some(editor) = self.editor {
      let path = bin.join(editor);
      fs::write(&path, EDITOR).unwrap();
      fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    for (i, log) in self.logs.iter().enumerate() {
      fs::write(root.join(format!("log{i}")), log).unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_vp"))
      .args(&self.arguments)
      .current_dir(root)
      .env("EDITOR_STATUS", self.editor_status.to_string())
      .env("PATH", &bin)
      .env_remove("RUST_LOG")
      .output()
      .unwrap();

    assert_eq!(
      str::from_utf8(&output.stderr).unwrap(),
      self.expected_stderr
    );

    assert_eq!(
      str::from_utf8(&output.stdout).unwrap(),
      self.expected_stdout
    );

    assert_eq!(output.status.code(), Some(self.expected_status));

    for (path, expected) in &self.expected_files {
      assert_eq!(fs::read_to_string(root.join(path)).unwrap(), *expected);
    }

    for path in &self.expected_svgs {
      assert!(
        fs::read_to_string(root.join(path))
          .unwrap()
          .starts_with("<svg")
      );
    }
  }
}

#[test]
fn count() {
  Test::new()
    .log(LOG)
    .arguments(&["--count", "1"])
    .expected_stdout(indoc! {"
      Top 1 slowest (n)vim plugins.
      =============================
      1   baz 1.00
      =============================
    "})
    .run();
}

#[test]
fn editor_failure() {
  Test::new()
    .log(LOG)
    .editor_status(1)
    .expected_status(1)
    .expected_stderr("error: `vim` failed with exit status: 1\n")
    .run();
}

#[test]
fn export() {
  Test::new()
    .log(LOG)
    .arguments(&["--export", "foo.csv"])
    .expected_file(
      "foo.csv",
      indoc! {"
        Plugin,Max,Min,Median,Average,Deviation
        baz,1.00000,1.00000,1.00000,1.00000,0.00000
        bar,0.50000,0.50000,0.50000,0.50000,0.00000
      "},
    )
    .run();
}

#[test]
fn iterations() {
  Test::new()
    .log(LOG)
    .log(indoc! {"
      000.000  000.000  002.500: sourcing /foo/bar/plugin/bar.vim
      000.000  000.000  001.000: sourcing /foo/baz/plugin/baz.vim
    "})
    .arguments(&["--iter", "2"])
    .expected_stdout(indoc! {"
      Top 2 slowest (n)vim plugins.
      =============================
      1   bar 1.50
      2   baz 1.00
      =============================
    "})
    .run();
}

#[test]
fn missing_editor() {
  Test::new()
    .editor(None)
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: failed to run `vim`

      because:
      - No such file or directory (os error 2)
    "})
    .run();
}

#[test]
fn missing_plugin_directory() {
  Test::new()
    .log("")
    .expected_status(1)
    .expected_stderr(
      "error: failed to find plugin directory in startuptime log\n",
    )
    .run();
}

#[test]
fn neovim() {
  Test::new()
    .log(LOG)
    .editor(Some("nvim"))
    .arguments(&["--command", "neovim"])
    .expected_stdout(indoc! {"
      Top 2 slowest (n)vim plugins.
      =============================
      1   baz 1.00
      2   bar 0.50
      =============================
    "})
    .run();
}

#[test]
fn plot() {
  Test::new()
    .log(LOG)
    .arguments(&["--plot", "foo.svg"])
    .expected_svg("foo.svg")
    .run();
}

#[test]
fn precision() {
  Test::new()
    .log(LOG)
    .arguments(&["--precision", "3"])
    .expected_stdout(indoc! {"
      Top 2 slowest (n)vim plugins.
      =============================
      1   baz 1.000
      2   bar 0.500
      =============================
    "})
    .run();
}

#[test]
fn reverse() {
  Test::new()
    .log(LOG)
    .arguments(&["--reverse"])
    .expected_stdout(indoc! {"
      Top 2 fastest (n)vim plugins.
      =============================
      1   bar 0.50
      2   baz 1.00
      =============================
    "})
    .run();
}

#[test]
fn summary() {
  Test::new()
    .log(LOG)
    .expected_stdout(indoc! {"
      Top 2 slowest (n)vim plugins.
      =============================
      1   baz 1.00
      2   bar 0.50
      =============================
    "})
    .run();
}

#[test]
fn system() {
  Test::new()
    .log(LOG)
    .arguments(&["--sys"])
    .expected_stdout(indoc! {"
      Top 3 slowest (n)vim plugins.
      =============================
      1   qux.vim 2.00
      2   baz     1.00
      3   bar     0.50
      =============================
    "})
    .run();
}

#[test]
fn version() {
  Test::new()
    .arguments(&["--version"])
    .expected_stdout(&format!("vim-profiler {}\n", env!("CARGO_PKG_VERSION")))
    .run();
}

#[test]
fn zero_iterations() {
  Test::new()
    .arguments(&["--iter", "0"])
    .expected_status(2)
    .expected_stderr(indoc! {"
      error: invalid value '0' for '--iter <ITER>': number would be zero for non-zero type

      For more information, try '--help'.
    "})
    .run();
}
