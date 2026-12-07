## vim-profiler 🕒

[![release](https://img.shields.io/github/release/terror/vim-profiler.svg?label=release&style=flat&labelColor=1d1d1d&color=424242&logo=github)](https://github.com/terror/vim-profiler/releases/latest)
[![crates.io](https://img.shields.io/crates/v/vim-profiler.svg?style=flat&labelColor=1d1d1d&color=424242&logo=rust)](https://crates.io/crates/vim-profiler)
[![build](https://img.shields.io/github/actions/workflow/status/terror/vim-profiler/ci.yaml?branch=master&style=flat&labelColor=1d1d1d&color=424242&logo=GitHub%20Actions&logoColor=white&label=build)](https://github.com/terror/vim-profiler/actions/workflows/ci.yaml)
[![codecov](https://img.shields.io/codecov/c/gh/terror/vim-profiler?style=flat&labelColor=1d1d1d&color=424242&logo=Codecov&logoColor=white)](https://codecov.io/gh/terror/vim-profiler)
[![downloads](https://img.shields.io/github/downloads/terror/vim-profiler/total.svg?style=flat&labelColor=1d1d1d&color=424242)](https://github.com/terror/vim-profiler/releases)

`vim-profiler` is a wrapper around the `(n)vim --startuptime` command, written in Rust. The binary is called
`vp` and has only been tested on a Unix based system.

<img width="1337" alt="demo" src="screenshot.png" />

## Installation

`vim-profiler` should run on any system with `vim` or `nvim` installed,
including Linux and MacOS.

The easiest way to install it is by using
[cargo](https://doc.rust-lang.org/cargo/index.html), the Rust package manager:

```bash
cargo install vim-profiler
```

Otherwise, see below for the complete package list:

#### Cross-platform

<table>
  <thead>
    <tr>
      <th>Package Manager</th>
      <th>Package</th>
      <th>Command</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><a href=https://www.rust-lang.org>Cargo</a></td>
      <td><a href=https://crates.io/crates/vim-profiler>vim-profiler</a></td>
      <td><code>cargo install vim-profiler</code></td>
    </tr>
    <tr>
      <td><a href=https://brew.sh>Homebrew</a></td>
      <td><a href=https://github.com/terror/homebrew-tap>terror/tap/vim-profiler</a></td>
      <td><code>brew install terror/tap/vim-profiler</code></td>
    </tr>
  </tbody>
</table>

### Pre-built binaries

Pre-built binaries for Linux, MacOS, and Windows can be found on
[the releases page](https://github.com/terror/vim-profiler/releases).

## Usage

Below is the output of `vp --help`:

```present cargo run -- --help
A vim profiling tool

Usage: vp [OPTIONS]

Options:
  -c, --command <COMMAND>      Command to run, e.g. vim or neovim [default: vim] [possible values: nvim, vim]
  -n, --count <COUNT>          Number of plugins to list [default: 10]
  -e, --export <EXPORT>        Export results to CSV file
  -f, --file <FILE>            File to open
  -i, --iter <ITER>            Number of iterations [default: 1]
  -p, --plot <PLOT>            Plot results to SVG file
  -x, --precision <PRECISION>  Number of decimal places to display [default: 2]
  -r, --reverse                Display fastest plugins first
  -s, --sys                    Include system plugins
  -v, --verbose                Print informational messages
  -h, --help                   Print help
  -V, --version                Print version
```

## Exporting results

This utility allows for exporting results to either in a `.svg` file in the form
of a plot or in a `.csv` file, where extra statistics are written.

### Plot

The plot visualizes the start times of each plugin in your plugin directory. If
you invoke `vp` with the `--plot` option, you will receive a plot in the form of
an SVG file in the specified path that looks something like:

![](./plugins.svg)

### CSV

The CSV file contains various other useful statistics such as:
- The average start time across all iterations
- The median start time across all iterations
- The standard deviation from the mean

If you invoke `vp` with the `--export` option you will receive a CSV file with
the additional statistics called in the specified path that looks something
like:

| Plugin        | Max      | Min     | Median   | Average  | Deviation |
|---------------|----------|---------|----------|----------|-----------|
| vim-airline   | 11.59700 | 9.37200 | 11.05550 | 10.83430 | 0.64257   |
| coc.nvim      | 9.26900  | 6.92700 | 8.26750  | 8.03870  | 0.74723   |
| vimwiki       | 7.74400  | 5.25200 | 6.83400  | 6.53550  | 0.81209   |
| vim-polyglot  | 7.01600  | 3.62900 | 4.22350  | 4.70690  | 1.09417   |
| tabular       | 4.18500  | 2.53700 | 3.21100  | 3.19110  | 0.50241   |
| vim-gitgutter | 3.35000  | 2.10800 | 2.63900  | 2.70540  | 0.45181   |
| emmet-vim     | 3.36700  | 2.16800 | 2.30200  | 2.45460  | 0.34839   |
| ale           | 3.21800  | 1.54900 | 1.85950  | 2.04930  | 0.52316   |
| vim-crypto    | 2.99100  | 1.61400 | 1.81100  | 2.03940  | 0.43480   |
| fzf.vim       | 1.83000  | 0.94600 | 1.13900  | 1.20210  | 0.26501   |

## Prior Art

The API is heavily inspired by the Python script that goes by the same name
[vim-profiler](https://github.com/bchretien/vim-profiler).

A few other notable vim profiling tools include:
- [`hyiltiz/vim-plugins-profile`](https://github.com/hyiltiz/vim-plugins-profile)
- [`dstein64/vim-startuptime`](https://github.com/dstein64/vim-startuptime)
