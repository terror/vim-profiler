use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to run `{editor}`"))]
  EditorInvoke { editor: Editor, source: io::Error },
  #[snafu(display("`{editor}` failed with {status}"))]
  EditorStatus { editor: Editor, status: ExitStatus },
  #[snafu(display("failed to export CSV to `{}`", path.display()))]
  Export { path: PathBuf, source: csv::Error },
  #[snafu(display("failed to plot SVG to `{}`: {message}", path.display()))]
  Plot { message: String, path: PathBuf },
  #[snafu(display("failed to find plugin directory in startuptime log"))]
  PluginDirectory,
  #[snafu(display("failed to create startuptime log"))]
  StartupLogCreate { source: io::Error },
  #[snafu(display("failed to read startuptime log `{}`", path.display()))]
  StartupLogRead { path: PathBuf, source: io::Error },
}
