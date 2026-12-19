# Design decisions

## Keep Scout advisory

A request for a feasibility opinion does not establish permission to port code. Scout ends with a decision and a next step. A user can ask for a combined task in the same message.

## Package shared procedures locally

Installing one skill should work without the other eight. Copies of the guides live inside packages that need them. A test checks the packaged text against [the shared sources](references). This trades a few duplicated files for a portable installation.

## Keep the evidence separate

A program can satisfy an incomplete specification. We record execution, contract review and machine checking separately. We use plain language for unknowns rather than giving a module a single trust score.

## Keep program tests reproducible

CI tests the installer and the finite examples without an account or inference API key. Live client trials have their own [method and limitations](docs/results.md).
