[![Project Status: Concept – Minimal or no implementation has been done yet, or the repository is only intended to be a limited example, demo, or proof-of-concept.](https://www.repostatus.org/badges/latest/concept.svg)](https://www.repostatus.org/#concept)
[![CI Status](https://github.com/jwodder/calaround/actions/workflows/test.yml/badge.svg)](https://github.com/jwodder/calaround/actions/workflows/test.yml)
[![codecov.io](https://codecov.io/gh/jwodder/calaround/branch/main/graph/badge.svg)](https://codecov.io/gh/jwodder/calaround)
[![Minimum Supported Rust Version](https://img.shields.io/badge/MSRV-1.88-orange)](https://www.rust-lang.org)
[![MIT License](https://img.shields.io/github/license/jwodder/calaround.svg)](https://opensource.org/licenses/MIT)

[GitHub](https://github.com/jwodder/calaround) | [Issues](https://github.com/jwodder/calaround/issues)

`calaround` is a Rust program that outputs a calendar of the current week (or
the week containing a given date) plus preceding & following weeks.

Example output from 2026 December 30:

![Screenshot of the program](screenshot.png)

Usage
=====

    calaround [<options>] [<date>]

`calaround` takes an optional date in `YYYY-MM-DD` format as its argument; if
no date is given, the current local date is used.  The year portion uses
[astronomical year numbering][years], and any negative year values must be
written with six digits (so 2 BC is `-000001`).  Only dates from 10,000 BC
(-9999 in astronomical year numbering) through 9,999 AD are supported.

[years]: https://en.wikipedia.org/wiki/Astronomical_year_numbering

The date given on the command line is highlighted in reverse video.

The year (as of the start of the marked week) is shown on the left of the
calendar.  The month (as of the end of the marked week) is shown on the right.

Options
-------

- `-A INT`, `--after INT` — Show `INT` weeks after the given date

- `-B INT`, `--before INT` — Show `INT` weeks before the given date

- `-C INT`, `--context INT` — Show `INT` weeks before & after the given date
  [default: 2]
