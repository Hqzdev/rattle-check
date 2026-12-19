# Troubleshooting

## The command is missing

Run `npx skills list` in the directory where you installed. Confirm the selected project, scope and client. Open a fresh session and use the client's command picker. Codex CLI uses a dollar sign and Claude Code uses a slash. A command listed in a directory may still need client authorization.

## A procedure cannot be found

Check that the whole package reached the client, including its references, scripts and policy. If the client cannot follow project links, reinstall with the skills CLI's `--copy` flag. Keep only one installation per scope.

## The Rust installer refuses removal

Inspect the differences in the named package. Preserve any local edits. Use the same version of the installer and the same client selection as the original install. Avoid deleting a shared skills directory.

## Playground says the host is unavailable

Run `rattle-check doctor --json` and inspect each field. On an unsupported machine you can still use [the review exercises](../demo/README.md). A proof claim must wait for a compatible build.

## A test rejects a modified result

Run the [reproduction steps](testing.md) and inspect the smallest changed case. Determine whether the oracle, example, compiler or input definition changed before updating measured data.
