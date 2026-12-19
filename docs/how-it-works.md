# How Rattle Check works

A skill is a directory with instructions for an agent. The nine directories each contain the files needed to use that command on its own. No daemon watches your project.

## Pick a question

A request to assess a function produces a recommendation. An explicit request to port it can include additional work. For instance, compare these two requests.

```text
$rattle-scout Should we port take in examples/limit.rs?
$rattle-scout Assess take in examples/limit.rs, then draft a port for teaching. Check the rule statically and skip Proof Reviewer.
```

The first ends with advice. The second asks for a draft even if keeping the Rust function would be cheaper in production. If you prefer a conditional port, say “only if the port is justified”.

## Inside the selected skill

The selected package reads its own procedures. For a port the agent first identifies the function, its input domain and observable behavior. It carries those constraints into the translation, optional contract design, checks and review. An excluded step stays excluded. A later step that lacks necessary evidence should explain the gap.

[Transfer](../references/transfer.md) · [Contract design](../references/contract.md) · [Isolated check](../references/check.md) · [Coverage review](../references/review.md)

## Where enforcement lives

Codex reads the invocation policy in each package's `agents/openai.yaml`. Claude Code reads `disable-model-invocation` in the skill header. These settings control discovery and selection. The procedures themselves are instructions. They do not enforce permissions or stop a model from reasoning about the same topic on its own.

Use client permissions to restrict file access. Check actual tool events when testing activation. A response that mentions a contract does not prove that a skill ran.

[Evidence guide](evidence.md) · [Run an exercise](../demo/README.md)
