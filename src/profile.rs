use super::*;

#[derive(Debug)]
pub(crate) struct Profile {
  plugins: Vec<Plugin>,
}

impl Profile {
  pub(crate) fn export(&self, path: &Path) -> Result {
    let mut writer = Writer::from_path(path)?;

    writer.write_record([
      "Plugin",
      "Max",
      "Min",
      "Median",
      "Average",
      "Deviation",
    ])?;

    for plugin in &self.plugins {
      writer.write_record([
        plugin.name.clone(),
        format!("{:.5}", plugin.max()),
        format!("{:.5}", plugin.min()),
        format!("{:.5}", plugin.median()),
        format!("{:.5}", plugin.average()),
        format!("{:.5}", plugin.deviation()),
      ])?;
    }

    writer.flush()?;

    info!("Statistics written to `{}`", path.display());

    Ok(())
  }

  pub(crate) fn new(times: BTreeMap<String, Vec<f64>>) -> Self {
    Self {
      plugins: times
        .into_iter()
        .map(|(name, times)| Plugin::new(name, times))
        .collect(),
    }
  }

  pub(crate) fn plot(&self, path: &Path) -> Result {
    let (width, height, top, right, bottom, left) =
      (1200, 800, 90, 10, 50, 120);

    let averages = self.plugins.iter().map(Plugin::average);

    let min = averages.clone().fold(f64::INFINITY, f64::min);

    let max = averages.fold(f64::NEG_INFINITY, f64::max);

    let x = ScaleLinear::new()
      .set_domain(vec![
        (min - 0.05).to_f32().unwrap_or_default(),
        (max + 1.0).to_f32().unwrap_or_default(),
      ])
      .set_range(vec![0, width - left - right]);

    let y = ScaleBand::new()
      .set_domain(
        self
          .plugins
          .iter()
          .map(|plugin| plugin.name.clone())
          .collect(),
      )
      .set_range(vec![0, height - top - bottom]);

    let view = HorizontalBarView::new()
      .set_x_scale(&x)
      .set_y_scale(&y)
      .load_data(
        &self
          .plugins
          .iter()
          .map(|plugin| {
            (
              plugin.name.clone(),
              plugin.average().to_f32().unwrap_or_default(),
            )
          })
          .collect::<Vec<(String, f32)>>(),
      )
      .unwrap();

    Chart::new()
      .set_width(width)
      .set_height(height)
      .set_margins(top, right, bottom, left)
      .add_title(String::from("Vim Plugin Start Times"))
      .add_view(&view)
      .add_axis_bottom(&x)
      .add_axis_top(&x)
      .add_axis_left(&y)
      .add_bottom_axis_label("Time")
      .save(path)
      .unwrap();

    info!("Plot saved to `{}`", path.display());

    Ok(())
  }

  pub(crate) fn plugins(&self) -> &[Plugin] {
    &self.plugins
  }

  pub(crate) fn sort(&mut self, reverse: bool) {
    self.plugins.sort_by(|a, b| {
      let ordering = a.average().total_cmp(&b.average());

      if reverse {
        ordering
      } else {
        ordering.reverse()
      }
    });
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sort() {
    #[track_caller]
    fn case(reverse: bool, expected: &[&str]) {
      let mut profile = Profile::new(BTreeMap::from([
        ("bar".into(), vec![1.0]),
        ("baz".into(), vec![3.0]),
        ("foo".into(), vec![2.0]),
      ]));

      profile.sort(reverse);

      assert_eq!(
        profile
          .plugins()
          .iter()
          .map(|plugin| plugin.name.as_str())
          .collect::<Vec<&str>>(),
        expected,
      );
    }

    case(false, &["baz", "foo", "bar"]);
    case(true, &["bar", "foo", "baz"]);
  }
}
