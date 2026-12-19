# Rattle Skills

Nine on-demand skills for **Codex** and **Claude Code**. Assess a possible [Rattle](https://github.com/anthropics/rattle) port, find an input that breaks a rule, or check whether a contract actually states what you need.

<img src="./assets/readme/workflow.svg" width="100%" alt="Scout ends with advice. A separate request to port and check can combine Bridge, Hunter and Reviewer.">

**Try a contract review.** A store should supply the smaller of the requested quantity and available stock. Someone replaces that requirement with `output ≤ available`. Would a proof of the new contract be enough?

| Request | Stock | Allowed by the new contract | Required result |
| ---: | ---: | ---: | ---: |
| 1 | 1 | **0** | **1** |

The weaker rule admits a function that always returns zero. Proof Reviewer found this witness in a [recorded Codex trial](docs/results.md). You can reproduce the reasoning with [three lines of input](examples/clauses.md) and no Rattle compiler.

## Quick start

Use Python 3.10 or later. The installer uses the standard library and writes only to the project you choose. Try it in a fresh directory.

```sh
git clone https://github.com/Hqzdev/rattle-skills.git
cd rattle-skills
mkdir demo
cp examples/clauses.md examples/limit.rs examples/pages.ts demo/
python3 install.py both demo
cd demo
```

Open `demo` as a project in a new client session. Enter one of these prompts **in the client**.

**Codex**

```text
$proof-reviewer Review the new guarantee in clauses.md. Give a counterexample if it is too weak.
```

**Claude Code**

```text
/proof-reviewer Review the new guarantee in clauses.md. Give a counterexample if it is too weak.
```

For one client, replace `both` with `codex` or `claude`. To install just one skill, append its name. The installer builds self-contained packages in `.agents/skills` or `.claude/skills`. Copying the raw source folders skips shared procedures and client settings.

To remove the demo packages from inside `demo`, run `python3 ../install.py both . --remove`. Use the same client and selection you installed. The installer refuses to overwrite existing directories or remove modified packages. Keep your original checkout for removal before upgrading.

## Choose a command

Use `$` in Codex or `/` in Claude Code. Each name links to the procedure. See [worked prompts and limitations](docs/guide.md) for all nine.

| Name | Question it answers | Codex CLI trial |
| --- | --- | --- |
| [rattle-scout](skills/rattle-scout/SKILL.md) | Is a port worth exploring? | Advice |
| [invariant-hunter](skills/invariant-hunter/SKILL.md) | Which valid input breaks this rule? | Static witness |
| [rattle-bridge](skills/rattle-bridge/SKILL.md) | How would this Rust function look in Rattle? | Draft only |
| [contract-generator](skills/contract-generator/SKILL.md) | What should callers and the function guarantee? | Draft |
| [proof-reviewer](skills/proof-reviewer/SKILL.md) | Could a wrong implementation satisfy the contract? | Counterexample |
| [proof-diff](skills/proof-diff/SKILL.md) | What did a caller lose between revisions? | Weaker guarantee |
| [verification-map](skills/verification-map/SKILL.md) | Which properties have supporting evidence? | Inventory |
| [rattle-playground](skills/rattle-playground/SKILL.md) | Can this host run the checked example? | Prerequisites only |
| [rattle-benchmark](skills/rattle-benchmark/SKILL.md) | How do two matched programs perform? | Prerequisites only |

**Activation.** The installed profiles disable implicit selection in [Codex](https://learn.chatgpt.com/docs/build-skills) and [Claude Code](https://code.claude.com/docs/en/skills). No hooks, servers or background jobs. A plain Scout request ends with a recommendation, even for a good candidate.

**Combining steps.** Ask for the work in one request or choose a next step after reading the advice. A combined request uses procedures bundled with the selected skill. It does not recursively call other commands. State any exclusions in plain language.

```text
$rattle-bridge Draft a port of take in limit.rs. Check the business rule statically.
Skip Proof Reviewer. Leave the original unchanged.
```

## A reproducible experiment

The [pagination example](examples/pages.ts) uses `floor(n / k) + 1`. It adds a page to every exact multiple of the page size, including an empty collection. For each size from 1 to 6, an independent loop counted pages for 0 through 30 records.

<img src="./assets/readme/pages.svg" width="100%" alt="Incorrect results for page sizes 1 to 6 were 31, 16, 11, 8, 7 and 6 out of 31 each. All controls had zero errors.">

The candidate missed **79 of 186** inputs. The control using `ceil(n / k)` missed **0 of 186**. The six error counts were 31, 16, 11, 8, 7 and 6. These counts measure the example programs. In one paired review, both the plain prompt and Invariant Hunter found the same minimal failure, `pages(0, 1) = 1`. That trial establishes no advantage for either approach.

[Raw counts](docs/measurements.json) · [Methods and trial results](docs/results.md) · [Figure source](tools/figure.py) · [CI checks](.github/workflows/check.yml)

## What has been checked

- **Packages** — installation, explicit-only metadata, local links and removal tested for both clients. Live trials ran in Codex CLI. Claude Code authentication was unavailable. Desktop interaction remains untested.
- **Programs** — four independent examples with seeded defects and corrected controls. The [test suite](tests/test_packages.py) also checks contract witnesses and rejects a mismatched benchmark pair.
- **Rattle** — experimental. The test host lacked a compatible runtime. The Rattle drafts have no compiler or proof result. No Rust versus Rattle timings are claimed.

For the local suite use Python 3.10+, Node 24, Rust 2021 edition support and Go 1.21+. Run from the repository root.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install PyYAML==6.0.3
.venv/bin/python -m unittest discover -s tests -v
python3 tests/corpus.py
```

## Trust and limits

Use trusted code only. Skills guide an agent and inherit the client’s permissions. A temporary directory cannot contain hostile code. Keep execution sandboxed. Treat proposed requirements as drafts until an owner confirms them. Only matching checker evidence can support a claim about a specific proof. Read the [Rattle threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) before interpreting results.

Independent community project. [MIT license](LICENSE).
