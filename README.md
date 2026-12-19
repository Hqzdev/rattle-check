<p align="center">
  <img src="docs/assets/ada-mouse.png" width="168" alt="Ada, a mouse detective studying a bug on a sheet of paper">
</p>

<h1 align="center">Rattle Check</h1>

<p align="center">
  <a href="https://github.com/Hqzdev/rattle-check/actions/workflows/check.yml"><img src="https://img.shields.io/github/actions/workflow/status/Hqzdev/rattle-check/check.yml?branch=main&amp;label=checks&amp;style=flat&amp;labelColor=252525&amp;color=666666" alt="CI checks"></a>
  <a href="https://github.com/Hqzdev/rattle-check/stargazers"><img src="https://img.shields.io/github/stars/Hqzdev/rattle-check?style=flat&amp;labelColor=252525&amp;color=666666" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-666666?style=flat&amp;labelColor=252525" alt="MIT license"></a>
</p>

<p align="center">Catch the bug your contract allows.</p>
<p align="center"><i>“Your contract says I can keep all the cheese.”</i><br>Ada the Mouse</p>

<p align="center">
  <a href="docs/how-it-works.md">How it works</a> ·
  <a href="docs/guide.md">Commands</a> ·
  <a href="demo/README.md">Demos</a> ·
  <a href="docs/STATUS.md">Status</a> ·
  <a href="ROADMAP.md">Roadmap</a>
</p>

Rattle Check is a **Rust CLI** for finding counterexamples in Rust and TypeScript. It also ships nine on-demand skills for Codex and Claude Code, a read-only MCP server and an experimental [Rattle](https://github.com/anthropics/rattle) kernel.

## Quick start

### Agent skills

Run this in the project where you want the skills. The skills and the Rust CLI install separately.

```sh
npx skills add Hqzdev/rattle-check -a codex claude-code -s '*' -p -y
```

Open a fresh session. Ask **Codex** with `$` or **Claude Code** with `/`.

```text
$proof-reviewer I order 3 pieces of cheese. The shop has 5.
The rule says to give me the smaller of those quantities.
The contract only says "never give more than is in stock".
What incorrect result would still pass?
```

Ada could hand you **zero**. The shop has five pieces, so zero obeys the contract. The rule requires three. Even a perfect proof of that stock limit would miss the bug.

Try it again with `/proof-reviewer` in Claude Code. Then [repair the contract](demo/cheese/README.md) and see if you can still find a counterexample.

### Rust CLI

With stable Rust and a C compiler, try the contract exercise without a model account.

```sh
cargo install --git https://github.com/Hqzdev/rattle-check.git --locked rattle-check
rattle-check cheese
```

To try the scanner on the bundled fixtures, run these commands in a checkout.

```sh
rattle-check scan examples
rattle-check hunt examples/pages.ts --function pages --rule pages --bound 12
rattle-check verify examples/limit.rs
```

The scanner parses source without executing the project. In the examples, it finds the empty extra page and a cursor that fails to wrap. Add a rule above a function to include it in verification.

```rust
// rattle-check: min 10 5
pub fn supply(order: u32, stock: u32) -> u32 {
    if order < stock { order } else { stock }
}
```

This checks 66 input pairs. Unmarked functions receive no correctness verdict. See [supported expressions and limits](docs/cli.md), [MCP integration](docs/mcp.md) and [native build instructions](rattle/README.md).

## Install

Prefer to choose the skills and clients interactively?

```sh
npx skills add Hqzdev/rattle-check
```

Or install just Scout in Codex.

```sh
npx skills add Hqzdev/rattle-check -a codex -s rattle-scout -p -y
```

See [installation and removal](docs/install.md) for Claude Code, global installs, the Rust installer and upgrades from `rattle-skills`.

## How it works

**Start with a question.** Scout looks at the function, its callers and the cost of checking the rule. It finishes with a recommendation. Even a good candidate stays untouched.

**Choose the next step.** Ask for a port and the agent can draft the function, test its behavior and inspect the contract in one request. You can skip any step. Only the selected command loads, using its bundled procedures.

**Read the evidence.** A concrete input can disprove a rule. A passing run only covers the inputs you tested. A proof covers the stated property under its assumptions. The [evidence guide](docs/evidence.md) explains how to tell them apart.

## Commands

Use the name after `$` in Codex or `/` in Claude Code. Each link opens a practical exercise.

| Skill | Use it to |
| --- | --- |
| [rattle-scout](demo/scout/README.md) | Decide whether a function is worth porting |
| [invariant-hunter](demo/hunter/README.md) | Find a valid input that breaks a business rule |
| [contract-generator](demo/contract/README.md) | Write down what a caller can rely on |
| [proof-reviewer](demo/cheese/README.md) | Find a wrong answer that a contract admits |
| [proof-diff](demo/diff/README.md) | Show the guarantee lost in a change |
| [verification-map](demo/map/README.md) | Locate gaps in a module's evidence |
| [rattle-bridge](demo/bridge/README.md) | Draft a small Rust function in Rattle |
| [rattle-playground](demo/playground/README.md) | Check a host and try a trusted example |
| [rattle-benchmark](demo/benchmark/README.md) | Compare two programs on matching inputs |

## Rust to Rattle

The [native Rattle kernel](rattle/README.md) covers five small arithmetic rules. Its native build is pending. The portable smoke test checks 1,056 rows of arithmetic and wire format using rustc.

Start with the [Rust function](examples/limit.rs) from the cheese example. In a checkout with the skills installed, ask for advice first.

```text
$rattle-scout Is examples/limit.rs worth porting for a teaching exercise?
```

If you want to see a port, ask for it explicitly.

```text
$rattle-bridge Draft a Rattle version of take in examples/limit.rs.
Check zero, ties and maximum values. Review the contract. Leave the source alone.
```

Compare the [weak draft](examples/limit.rt) with the [stronger draft](examples/limit-strong.rt). Both implementations choose the same quantity. The difference is what each promises to a caller. Neither draft has been checked by the Rattle compiler.

## What the tests found

In our [pagination example](examples/pages.ts), the implementation adds an empty page whenever the record count divides evenly by the page size. It failed **79 of 186** inputs. The corrected control passed all 186. Both a plain Codex prompt and Invariant Hunter found the same smallest failure in a paired trial.

The [Rust test suite](examples/README.md) also checks a ring cursor, an interval merger and a queue. [Reproduce the results](docs/testing.md) or inspect the [measurements](docs/measurements.json) and [agent trials](docs/results.md).

## What works today

The installation tests cover both clients. Live Codex CLI trials predate the Rust migration. Claude Code authentication was unavailable. The Rattle compiler, proof checker and native performance comparison remain untested here. See [current coverage](docs/STATUS.md).

Rattle is a research preview. Use trusted examples and a disposable workspace. Read [the safety notes](SECURITY.md) and [upstream assumptions](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) before relying on a result.

## Contributing

Can you make a bad implementation pass a plausible contract? [Contribute a small example](CONTRIBUTING.md) with the rule, a witness and a corrected control. See the [roadmap](ROADMAP.md) for open experiments.

## License

[MIT](LICENSE). Independent community project. The README layout takes inspiration from [Go Anything](https://github.com/boracomet/go-anything).
