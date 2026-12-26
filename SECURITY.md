# Security

## Report a problem in private

Open the **Security** tab of this repository and choose **Report a vulnerability**. Only the maintainers see the
report. Don't open a public issue for a security problem.

Say what you did, what happened, and which version or commit you used. The maintainer,
[@vromanov](https://github.com/vromanov), answers in the report. Only the newest release, and `main`, get fixes.

## What to know

This is a benchmark, not a library for your program. The plain Rattle build checks no index and no overflow while it
runs, and nothing in this repository is proved. Don't reuse that build on data that you don't trust. The disk map in
Rust reads the folder that you name and changes nothing in it.
