# Security and trust

Skills can guide a client with access to a working directory, commands and network services. Review what the client can do before starting. Do not give a test run production credentials, private input or access to live services.

## Trusted inputs

A temporary directory is useful for cleanup. It does not isolate hostile programs. Inspect imports, build scripts, executables and their dependencies. For unfamiliar code, use a static review or an independently sandboxed environment. The benchmark runner executes the two paths you provide. The lab helper runs a Bazel target from the selected checkout.

## Reporting

For a sensitive report, use GitHub's **Security** tab and choose **Report a vulnerability** if available. Otherwise contact the maintainer privately using a contact channel listed on the [maintainer profile](https://github.com/Hqzdev). Do not include secrets or sensitive reproduction details in a public issue. Include the affected revision and a minimal sanitized explanation.
