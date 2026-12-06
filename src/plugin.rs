#[derive(Debug)]
pub(crate) struct Plugin {
  pub(crate) name: String,
  pub(crate) times: Vec<f64>,
}

impl Plugin {
  pub(crate) fn average(&self) -> f64 {
    self.times.iter().sum::<f64>() / self.count()
  }

  #[allow(clippy::cast_precision_loss)]
  fn count(&self) -> f64 {
    self.times.len() as f64
  }

  pub(crate) fn deviation(&self) -> f64 {
    let average = self.average();

    (self
      .times
      .iter()
      .map(|time| (time - average).powi(2))
      .sum::<f64>()
      / self.count())
    .sqrt()
  }

  pub(crate) fn max(&self) -> f64 {
    self.times.iter().copied().fold(f64::NEG_INFINITY, f64::max)
  }

  pub(crate) fn median(&self) -> f64 {
    let mut times = self.times.clone();

    times.sort_by(f64::total_cmp);

    let middle = times.len() / 2;

    if times.len().is_multiple_of(2) {
      f64::midpoint(times[middle - 1], times[middle])
    } else {
      times[middle]
    }
  }

  pub(crate) fn min(&self) -> f64 {
    self.times.iter().copied().fold(f64::INFINITY, f64::min)
  }

  pub(crate) fn new(name: String, times: Vec<f64>) -> Self {
    Self { name, times }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn statistics() {
    #[track_caller]
    fn case(
      times: &[f64],
      average: f64,
      deviation: f64,
      max: f64,
      median: f64,
      min: f64,
    ) {
      let plugin = Plugin::new("foo".into(), times.into());

      assert_eq!(
        (
          plugin.average(),
          plugin.deviation(),
          plugin.max(),
          plugin.median(),
          plugin.min(),
        ),
        (average, deviation, max, median, min),
      );
    }

    case(&[2.0, 6.0, 1.0], 3.0, 2.160_246_899_469_287, 6.0, 2.0, 1.0);
    case(
      &[4.0, 1.0, 3.0, 2.0],
      2.5,
      1.118_033_988_749_895,
      4.0,
      2.5,
      1.0,
    );
  }
}
