# Rust Anything contributors

Thank you to everyone who tried a port, found a difference and helped us understand it. Some of our most useful tests started with someone asking why the Rust version behaved differently.

## Founder & Maintainer

[erKam Yaman](https://github.com/erkamyaman)

## Core Contributors

- [luciertanner](https://github.com/luciertanner) — Thank you for helping Python ports handle dates, times and ranges, and for explaining your testing decisions in review.
- [leninworld](https://github.com/leninworld) — Thank you for making Linux builds work on Alpine and for tracking down the cases where we picked the wrong Go files to analyze.
- [AyhamJo7](https://github.com/AyhamJo7) — Thank you for following Python calls across files and turning the edge cases you reported into better test inputs.
- [rjaysolamo](https://github.com/rjaysolamo) — Thank you for tracing where sensitive values could slip into recordings and generated tests, and for helping keep them out.
- [brixtonpham](https://github.com/brixtonpham) — Thank you for making sense of the Ruby and PHP type annotations people actually write, including the spacing and parentheses that used to trip us up.
- [Fatih Uzuntaş](https://github.com/fatihuzuntas) — Thank you for catching subtle differences in how Python functions change their arguments and for making sure the docs’ copy buttons work when people click them.

## Top Contributors

- [XiaoBinGan](https://github.com/XiaoBinGan) — Thank you for improving checks across languages, from following Java calls into other files to spotting Python operations that change files on disk.
- [Bindles](https://github.com/Bindles) — Thank you for helping us analyze Go packages as a whole and keeping error messages readable when we need to shorten them.
- [x7](https://github.com/x7) — Thank you for catching the small parsing details that change what a program does, including quoted PHP paths and doubled quotes in PowerShell.

## Security Contributor

- [Aarish Bhesania](https://github.com/bhesaniaaarish) — Thank you for reporting issues that helped us make it safer to analyze unfamiliar repositories. Your reports led to fixes in [Rust Anything 6.4.0](https://github.com/erkamyaman/rust-anything/releases/tag/v6.4.0).

See [everyone in the commit history](https://github.com/erkamyaman/rust-anything/graphs/contributors).
