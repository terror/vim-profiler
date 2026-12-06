use super::*;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum Editor {
  #[value(alias = "neovim", name = "nvim")]
  Neovim,
  Vim,
}

impl Display for Editor {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Neovim => write!(f, "nvim"),
      Self::Vim => write!(f, "vim"),
    }
  }
}
