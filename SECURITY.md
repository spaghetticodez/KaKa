# Security policy

KaKa starts programs that you add yourself (trainers, Cheat Engine) inside a game's Proton prefix.
Wine is not a sandbox: those programs run with your user rights. See
[docs/cheat_engine.md](docs/cheat_engine.md#safety) for what KaKa does and does not protect against.

## Reporting a vulnerability

Please report security problems in KaKa itself **privately** through
[GitHub's private vulnerability reporting](https://github.com/spaghetticodez/KaKa/security/advisories/new),
not as a public issue. Examples: KaKa starting something the user did not add, running text from a
file as code, leaking data off the machine, or unsafe handling of paths or process ids.

Problems in a trainer, a Cheat Engine table or Cheat Engine itself belong to their authors.

Only the latest release gets security fixes.
