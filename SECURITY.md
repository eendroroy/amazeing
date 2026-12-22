# Security policy

[Back to the README](README.md)

## Supported versions

Only the latest release, on crates.io and in the [browser app](https://eendroroy.github.io/amazeing/app/), gets
security fixes.

## What counts

amazeing runs on your own machine or in your browser and has no server or accounts. The places where it reads data
that someone else could have made are the most likely to matter:

- `.maze` files, presets and colour scheme (`.toml`) files,
- mask images,
- maze codes, typed or in a link to the browser app,
- command-line arguments, in scripts that pass untrusted input to `amazeing`.

A crash, hang or runaway memory use from such input, or a file written outside the place you chose, is worth
reporting.

## Reporting a vulnerability

Please do not open a public issue. Report it privately through
[GitHub's private vulnerability reporting](https://github.com/eendroroy/amazeing/security/advisories/new), with:

- the version (`amazeing --version`) and platform, or the browser,
- what the problem is and what it could allow,
- the file, maze code or command that shows it.

You should get a reply within a week. Once a fix is released, the advisory is published with credit to you, unless
you would rather stay anonymous.
