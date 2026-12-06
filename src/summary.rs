use super::*;

pub(crate) struct Summary<'a> {
  pub(crate) count: usize,
  pub(crate) plugins: &'a [Plugin],
  pub(crate) precision: usize,
  pub(crate) reverse: bool,
}

impl Display for Summary<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let plugins = &self.plugins[..self.count.min(self.plugins.len())];

    let header = format!(
      "Top {} {} (n)vim plugins.",
      plugins.len(),
      if self.reverse { "fastest" } else { "slowest" },
    );

    let rule = "=".repeat(header.len());

    let index_width = plugins.len().to_string().len() + 2;

    let name_width = plugins
      .iter()
      .map(|plugin| plugin.name.len())
      .max()
      .unwrap_or_default();

    writeln!(f, "{header}")?;
    writeln!(f, "{rule}")?;

    for (i, plugin) in plugins.iter().enumerate() {
      writeln!(
        f,
        "{:<index_width$} {:<name_width$} {:.precision$}",
        i + 1,
        plugin.name,
        plugin.average(),
        precision = self.precision,
      )?;
    }

    writeln!(f, "{rule}")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(count: usize, reverse: bool, expected: &str) {
      assert_eq!(
        Summary {
          count,
          plugins: &[
            Plugin::new("foo".into(), vec![2.0]),
            Plugin::new("barbaz".into(), vec![1.0]),
          ],
          precision: 2,
          reverse,
        }
        .to_string(),
        expected,
      );
    }

    case(
      10,
      false,
      indoc! {"
        Top 2 slowest (n)vim plugins.
        =============================
        1   foo    2.00
        2   barbaz 1.00
        =============================
      "},
    );

    case(
      1,
      true,
      indoc! {"
        Top 1 fastest (n)vim plugins.
        =============================
        1   foo 2.00
        =============================
      "},
    );
  }
}
